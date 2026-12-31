//! Ingestion: parsed documents -> chunks in the knowledge base.
//! Reuses the upstream `documents` extractor (PDF/DOCX/DOC/TXT/MD/code).

use crate::documents::{ExtractLimits, ParsedDocument, normalize_text_up_to};

use super::chunk::chunk_text;
use super::store::{KbChunk, KbDocument, KnowledgeBase, content_hash, new_id, unix_now};

/// Index an already-parsed document. Rejects identical content (dedupe by hash).
pub fn add_parsed(kb: &mut KnowledgeBase, parsed: &ParsedDocument) -> Result<KbDocument, String> {
    let hash = content_hash(&parsed.text);
    if kb.has_hash(&hash) {
        return Err(format!(
            "`{}` já está nos documentos (conteúdo igual)",
            parsed.file_name
        ));
    }
    let chunks = chunk_text(&parsed.text);
    if chunks.is_empty() {
        return Err(format!(
            "`{}` não tem texto para pesquisar",
            parsed.file_name
        ));
    }
    let doc_id = new_id("doc", &format!("{}{hash}", parsed.file_name));
    let doc = KbDocument {
        id: doc_id.clone(),
        file_name: parsed.file_name.clone(),
        extension: parsed.extension.clone(),
        added_at: unix_now(),
        char_count: parsed.text.chars().count(),
        chunk_count: chunks.len(),
        content_hash: hash,
        truncated: parsed.truncated,
        folder: None,
        source: None,
    };
    for (i, text) in chunks.into_iter().enumerate() {
        kb.chunks.push(KbChunk {
            id: format!("{doc_id}:{i}"),
            doc_id: doc_id.clone(),
            doc_name: parsed.file_name.clone(),
            ordinal: i + 1,
            text,
        });
    }
    kb.documents.push(doc.clone());
    Ok(doc)
}

/// Index raw pasted text (notes, snippets) as a Markdown document.
pub fn add_text(kb: &mut KnowledgeBase, name: &str, text: &str) -> Result<KbDocument, String> {
    let (normalized, word_count, truncated) =
        normalize_text_up_to(text, ExtractLimits::KNOWLEDGE_BASE.max_chars);
    if normalized.is_empty() {
        return Err("A nota não tem texto".to_string());
    }
    let file_name = if name.trim().is_empty() {
        "pasted-note.md".to_string()
    } else {
        name.trim().to_string()
    };
    let extension = std::path::Path::new(&file_name)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("md")
        .to_string();
    let parsed = ParsedDocument {
        file_name,
        extension,
        text: normalized,
        page_count: None,
        word_count,
        truncated,
    };
    add_parsed(kb, &parsed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_text_creates_chunks_and_dedupe_rejects_repeat() {
        let mut kb = KnowledgeBase::default();
        let doc =
            add_text(&mut kb, "precos.md", "O plano Pro custa 29 euros por mês.").expect("add");
        assert_eq!(doc.chunk_count, 1);
        assert_eq!(kb.chunk_count(), 1);
        assert!(add_text(&mut kb, "copia.md", "O plano Pro custa 29 euros por mês.").is_err());
    }

    #[test]
    fn long_documents_are_not_cut_at_the_prompt_limit() {
        let mut kb = KnowledgeBase::default();
        let mut text = "Linha sobre o suporte.\n".repeat(5_000);
        text.push_str("A palavra final e ornitorrinco.\n");
        let doc = add_text(&mut kb, "longo.md", &text).expect("add");
        assert!(doc.char_count > crate::documents::MAX_EXTRACTED_CHARS);
        assert!(!doc.truncated);
        assert!(
            kb.chunks
                .last()
                .is_some_and(|c| c.text.contains("ornitorrinco"))
        );
    }

    #[test]
    fn empty_text_rejected() {
        let mut kb = KnowledgeBase::default();
        assert!(add_text(&mut kb, "vazio.md", "   \n ").is_err());
    }

    #[test]
    fn remove_document_cascades() {
        let mut kb = KnowledgeBase::default();
        let doc = add_text(&mut kb, "a.md", "conteúdo A").expect("add");
        add_text(&mut kb, "b.md", "conteúdo B diferente").expect("add");
        assert_eq!(kb.documents.len(), 2);
        assert!(kb.remove_document(&doc.id));
        assert_eq!(kb.documents.len(), 1);
        assert!(kb.chunks.iter().all(|c| c.doc_id != doc.id));
    }
}
