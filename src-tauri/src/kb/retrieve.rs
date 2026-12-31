//! Retrieval: BM25 (always, offline) + optional cosine over embeddings (hybrid).
//! Pure logic — no Tauri/network dependencies, so it is unit-testable anywhere.

use super::bm25::Bm25Index;
use super::chunk::{DEFAULT_OVERLAP_CHARS, DEFAULT_TARGET_CHARS};
use super::store::KnowledgeBase;

pub const DEFAULT_TOP_K: usize = 4;

/// Room for the instructions plus `top_k` whole chunks, each with its overlap and header.
pub fn context_budget(top_k: usize) -> usize {
    800 + top_k * (DEFAULT_TARGET_CHARS + DEFAULT_OVERLAP_CHARS + 120)
}

#[derive(Debug, Clone)]
pub struct ScoredChunk {
    pub chunk_id: String,
    pub doc_name: String,
    pub ordinal: usize,
    pub text: String,
    pub score: f32,
}

pub fn cosine(a: &[f32], b: &[f32]) -> f32 {
    if a.len() != b.len() || a.is_empty() {
        return 0.0;
    }
    let mut dot = 0.0f32;
    let mut na = 0.0f32;
    let mut nb = 0.0f32;
    for i in 0..a.len() {
        dot += a[i] * b[i];
        na += a[i] * a[i];
        nb += b[i] * b[i];
    }
    if na == 0.0 || nb == 0.0 {
        return 0.0;
    }
    dot / (na.sqrt() * nb.sqrt())
}

fn normalize(scores: &mut [f32]) {
    let max = scores.iter().cloned().fold(0.0f32, f32::max);
    if max > 0.0 {
        for s in scores.iter_mut() {
            *s /= max;
        }
    }
}

/// Rank chunks for `query`. When a query embedding is supplied and chunk
/// embeddings exist, blend normalized BM25 + cosine (50/50); otherwise BM25 only.
pub fn hybrid_rank(
    kb: &KnowledgeBase,
    query: &str,
    query_embedding: Option<&[f32]>,
    top_k: usize,
) -> Vec<ScoredChunk> {
    if kb.chunks.is_empty() || query.trim().is_empty() {
        return Vec::new();
    }
    let texts: Vec<String> = kb.chunks.iter().map(|c| c.text.clone()).collect();
    let idx = Bm25Index::build(&texts);
    let mut bm = idx.scores(query);
    normalize(&mut bm);

    let combined: Vec<f32> = match query_embedding {
        Some(qe) => {
            let mut cos: Vec<f32> = kb
                .chunks
                .iter()
                .map(|c| {
                    kb.embeddings
                        .get(&c.id)
                        .map(|e| cosine(qe, e).max(0.0))
                        .unwrap_or(0.0)
                })
                .collect();
            normalize(&mut cos);
            bm.iter()
                .zip(cos.iter())
                .map(|(b, c)| 0.5 * b + 0.5 * c)
                .collect()
        }
        None => bm.clone(),
    };

    let mut order: Vec<usize> = (0..kb.chunks.len()).collect();
    order.sort_by(|&a, &b| {
        combined[b]
            .partial_cmp(&combined[a])
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    let mut out = Vec::new();
    for i in order.into_iter().take(top_k.max(1)) {
        if combined[i] <= 0.0 {
            break;
        }
        let c = &kb.chunks[i];
        out.push(ScoredChunk {
            chunk_id: c.id.clone(),
            doc_name: c.doc_name.clone(),
            ordinal: c.ordinal,
            text: c.text.clone(),
            score: combined[i],
        });
    }
    out
}

/// Format retrieved excerpts into a system-prompt block with grounding rules.
pub fn format_context_block(hits: &[ScoredChunk], max_chars: usize) -> String {
    if hits.is_empty() {
        return String::new();
    }
    let mut block = String::from(
        "## Knowledge base (relevant excerpts from the user's own documents)\n\
         Ground your answer in these excerpts. Cite the source file when you use a fact. \
         Use exact numbers, prices and terms from the documents; never invent prices, commitments or capabilities. \
         If the excerpts do not cover the question, say so in one short clause, then give a best-effort answer. \
         Match the language being spoken in the conversation.\n",
    );
    let mut budget = max_chars.saturating_sub(block.chars().count());
    for h in hits {
        let header = format!("\n[source: {} · excerpt {}]\n", h.doc_name, h.ordinal);
        let header_chars = header.chars().count();
        if budget <= header_chars + 40 {
            break;
        }
        block.push_str(&header);
        budget -= header_chars;
        let text_chars = h.text.chars().count();
        if text_chars <= budget {
            block.push_str(&h.text);
            budget -= text_chars;
        } else {
            let take = budget.saturating_sub(20);
            let truncated: String = h.text.chars().take(take).collect();
            block.push_str(&truncated);
            block.push_str("\n...[truncated]");
            budget = 0;
        }
        block.push_str("\n---\n");
        budget = budget.saturating_sub(5);
        if budget == 0 {
            break;
        }
    }
    block
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kb::ingest::add_text;

    fn kb() -> KnowledgeBase {
        let mut kb = KnowledgeBase::default();
        add_text(
            &mut kb,
            "precos.md",
            "O plano Pro custa 29 euros por mês. Enterprise é personalizado.",
        )
        .unwrap();
        add_text(
            &mut kb,
            "suporte.md",
            "O suporte responde em 24 horas por e-mail.",
        )
        .unwrap();
        add_text(
            &mut kb,
            "devolucoes.md",
            "Devoluções aceites até 30 dias com reembolso total.",
        )
        .unwrap();
        kb
    }

    #[test]
    fn ranks_relevant_doc_first() {
        let hits = hybrid_rank(&kb(), "qual é o preço do plano pro", None, 3);
        assert!(!hits.is_empty());
        assert_eq!(hits[0].doc_name, "precos.md");
    }

    #[test]
    fn empty_query_or_kb_returns_none() {
        assert!(hybrid_rank(&kb(), "", None, 3).is_empty());
        assert!(hybrid_rank(&KnowledgeBase::default(), "preço", None, 3).is_empty());
    }

    #[test]
    fn cosine_basics() {
        assert!((cosine(&[1.0, 0.0], &[1.0, 0.0]) - 1.0).abs() < 1e-6);
        assert!(cosine(&[1.0, 0.0], &[0.0, 1.0]).abs() < 1e-6);
        assert_eq!(cosine(&[], &[]), 0.0);
    }

    #[test]
    fn format_block_cites_source_and_respects_budget() {
        let hits = hybrid_rank(&kb(), "preço plano pro", None, 2);
        let block = format_context_block(&hits, 3500);
        assert!(block.contains("Knowledge base"));
        assert!(block.contains("precos.md"));
        assert!(block.chars().count() <= 3500 + 60);
        assert!(format_context_block(&[], 3500).is_empty());
    }

    #[test]
    fn every_requested_excerpt_fits_the_context_block() {
        let mut kb = KnowledgeBase::default();
        for i in 0..8 {
            let text = format!("Contrato {i}. {}", "Cláusula de suporte. ".repeat(56));
            add_text(&mut kb, &format!("contrato-{i}.md"), &text).unwrap();
        }
        for top_k in [1, 4, 8] {
            let hits = hybrid_rank(&kb, "suporte", None, top_k);
            assert_eq!(hits.len(), top_k);
            let block = format_context_block(&hits, context_budget(top_k));
            assert_eq!(block.matches("[source: ").count(), top_k);
            assert!(!block.contains("...[truncated]"));
        }
    }

    #[test]
    fn matches_with_or_without_accents() {
        let hits = hybrid_rank(&kb(), "devolucoes", None, 1);
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].doc_name, "devolucoes.md");
    }

    #[test]
    fn hybrid_uses_embeddings_when_present() {
        let mut kb = kb();
        // give the suporte chunk a strong embedding aligned with the query vector
        for c in kb.chunks.clone() {
            let v = if c.doc_name == "suporte.md" {
                vec![1.0, 0.0]
            } else {
                vec![0.0, 1.0]
            };
            kb.embeddings.insert(c.id, v);
        }
        let hits = hybrid_rank(&kb, "algo irrelevante xyz", Some(&[1.0, 0.0]), 1);
        assert_eq!(hits[0].doc_name, "suporte.md");
    }
}
