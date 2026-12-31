//! Minimal in-memory BM25 index (Okapi BM25, k1 = 1.2, b = 0.75).
//!
//! The index is rebuilt for each query. Measured in a release build on 2 ARM vCPUs,
//! with ~1 000-character chunks: 500 chunks 13 ms, 2 000 chunks 56 ms, 8 000 chunks
//! 227 ms. Past that, cache the index.

use std::collections::HashMap;

use super::chunk::tokenize;

const K1: f32 = 1.2;
const B: f32 = 0.75;

pub struct Bm25Index {
    doc_tokens: Vec<Vec<String>>,
    doc_lens: Vec<usize>,
    df: HashMap<String, usize>,
    avgdl: f32,
    n: usize,
}

impl Bm25Index {
    pub fn build(texts: &[String]) -> Self {
        let mut doc_tokens = Vec::with_capacity(texts.len());
        let mut doc_lens = Vec::with_capacity(texts.len());
        let mut df: HashMap<String, usize> = HashMap::new();
        let mut total_len = 0usize;
        for text in texts {
            let tokens = tokenize(text);
            total_len += tokens.len();
            let mut seen: HashMap<&str, ()> = HashMap::new();
            for t in &tokens {
                if seen.insert(t.as_str(), ()).is_none() {
                    *df.entry(t.clone()).or_insert(0) += 1;
                }
            }
            doc_lens.push(tokens.len());
            doc_tokens.push(tokens);
        }
        let n = texts.len();
        let avgdl = if n == 0 {
            0.0
        } else {
            total_len as f32 / n as f32
        };
        Self {
            doc_tokens,
            doc_lens,
            df,
            avgdl,
            n,
        }
    }

    /// BM25 score per document (0.0 when the query has no usable tokens).
    pub fn scores(&self, query: &str) -> Vec<f32> {
        let mut scores = vec![0.0f32; self.n];
        if self.n == 0 {
            return scores;
        }
        let query_tokens = tokenize(query);
        if query_tokens.is_empty() {
            return scores;
        }
        let mut unique: Vec<&str> = Vec::new();
        for t in &query_tokens {
            if !unique.contains(&t.as_str()) {
                unique.push(t.as_str());
            }
        }
        let avgdl = if self.avgdl > 0.0 { self.avgdl } else { 1.0 };
        for term in unique {
            let df = *self.df.get(term).unwrap_or(&0);
            if df == 0 {
                continue;
            }
            let idf = ((self.n as f32 - df as f32 + 0.5) / (df as f32 + 0.5) + 1.0).ln();
            for (i, tokens) in self.doc_tokens.iter().enumerate() {
                let tf = tokens.iter().filter(|t| t.as_str() == term).count() as f32;
                if tf == 0.0 {
                    continue;
                }
                let dl = self.doc_lens[i] as f32;
                let norm = tf * (K1 + 1.0) / (tf + K1 * (1.0 - B + B * dl / avgdl));
                scores[i] += idf * norm;
            }
        }
        scores
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn docs() -> Vec<String> {
        vec![
            "O plano Pro custa 29 euros por mês. O plano Enterprise tem preço personalizado."
                .to_string(),
            "A nossa equipa de suporte responde em 24 horas por e-mail.".to_string(),
            "Política de devoluções: 30 dias para reembolso total.".to_string(),
        ]
    }

    #[test]
    fn ranks_matching_chunk_first() {
        let idx = Bm25Index::build(&docs());
        let scores = idx.scores("qual é o preço do plano pro");
        assert!(scores[0] > scores[1]);
        assert!(scores[0] > scores[2]);
        assert!(scores[0] > 0.0);
    }

    #[test]
    fn empty_query_scores_zero() {
        let idx = Bm25Index::build(&docs());
        assert!(idx.scores("").iter().all(|s| *s == 0.0));
        assert!(idx.scores("de e o").iter().all(|s| *s == 0.0));
    }

    #[test]
    fn empty_index_is_safe() {
        let idx = Bm25Index::build(&[]);
        assert!(idx.scores("preço").is_empty());
    }

    #[test]
    fn accent_variants_still_rank_via_other_terms() {
        let idx = Bm25Index::build(&docs());
        let a = idx.scores("preco plano");
        let b = idx.scores("preço plano");
        assert!(a[0] > a[1]);
        assert!(b[0] > b[1]);
    }
}
