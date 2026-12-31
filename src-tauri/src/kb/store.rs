//! Knowledge base data model — pure data structures, no Tauri dependencies.
//!
//! Persisted as JSON under the app's local data dir (see `kb::commands`).
//! Embeddings are optional and keyed by chunk id; when absent, retrieval
//! falls back to BM25 only, so the KB works fully offline with zero setup.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use super::folder::KbFolder;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct KbDocument {
    pub id: String,
    pub file_name: String,
    pub extension: String,
    /// Unix seconds when the document was indexed.
    pub added_at: u64,
    pub char_count: usize,
    pub chunk_count: usize,
    pub content_hash: String,
    /// The source was longer than the knowledge-base limit, so its end is missing.
    #[serde(default)]
    pub truncated: bool,
    /// Connected folder this document came from. `None` for files added by hand.
    #[serde(default)]
    pub folder: Option<String>,
    #[serde(default)]
    pub source: Option<FileStamp>,
}

/// Identifies one version of a file on disk.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct FileStamp {
    pub path: String,
    pub size: u64,
    pub modified_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct KbChunk {
    pub id: String,
    pub doc_id: String,
    pub doc_name: String,
    /// 1-based position inside the source document.
    pub ordinal: usize,
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct KnowledgeBase {
    #[serde(default)]
    pub documents: Vec<KbDocument>,
    #[serde(default)]
    pub chunks: Vec<KbChunk>,
    /// Optional embedding vectors keyed by chunk id (Ollama-indexed).
    #[serde(default)]
    pub embeddings: HashMap<String, Vec<f32>>,
    /// Model that produced `embeddings`. Vectors of two models cannot be compared.
    #[serde(default)]
    pub embedding_model: String,
    #[serde(default)]
    pub folders: Vec<KbFolder>,
}

impl KnowledgeBase {
    pub fn is_empty(&self) -> bool {
        self.chunks.is_empty()
    }

    pub fn chunk_count(&self) -> usize {
        self.chunks.len()
    }

    pub fn embeddings_indexed(&self) -> usize {
        self.chunks
            .iter()
            .filter(|c| self.embeddings.contains_key(&c.id))
            .count()
    }

    pub fn has_hash(&self, hash: &str) -> bool {
        self.documents.iter().any(|d| d.content_hash == hash)
    }

    /// Remove a document and cascade to its chunks + embeddings.
    pub fn remove_document(&mut self, doc_id: &str) -> bool {
        let before = self.documents.len();
        self.documents.retain(|d| d.id != doc_id);
        let removed = self.documents.len() != before;
        if removed {
            let chunk_ids: Vec<String> = self
                .chunks
                .iter()
                .filter(|c| c.doc_id == doc_id)
                .map(|c| c.id.clone())
                .collect();
            self.chunks.retain(|c| c.doc_id != doc_id);
            for id in chunk_ids {
                self.embeddings.remove(&id);
            }
        }
        removed
    }
}

pub fn content_hash(text: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(text.as_bytes());
    let digest = hasher.finalize();
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

/// Stable-ish unique id: prefix + first 16 hex chars of sha256(seed + nanos).
pub fn new_id(prefix: &str, seed: &str) -> String {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let mut hasher = Sha256::new();
    hasher.update(seed.as_bytes());
    hasher.update(nanos.to_le_bytes());
    let digest = hasher.finalize();
    let hex: String = digest.iter().take(8).map(|b| format!("{b:02x}")).collect();
    format!("{prefix}_{hex}")
}

pub fn unix_now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> KnowledgeBase {
        let mut kb = KnowledgeBase::default();
        kb.documents.push(KbDocument {
            id: "doc_a".into(),
            file_name: "precos.md".into(),
            extension: "md".into(),
            added_at: 1,
            char_count: 10,
            chunk_count: 2,
            content_hash: "h1".into(),
            truncated: false,
            folder: None,
            source: None,
        });
        for i in 0..2 {
            kb.chunks.push(KbChunk {
                id: format!("doc_a:{i}"),
                doc_id: "doc_a".into(),
                doc_name: "precos.md".into(),
                ordinal: i + 1,
                text: "chunk".into(),
            });
            kb.embeddings.insert(format!("doc_a:{i}"), vec![0.1, 0.2]);
        }
        kb
    }

    #[test]
    fn remove_cascades_chunks_and_embeddings() {
        let mut kb = sample();
        assert!(kb.remove_document("doc_a"));
        assert!(kb.documents.is_empty());
        assert!(kb.chunks.is_empty());
        assert!(kb.embeddings.is_empty());
        assert!(!kb.remove_document("doc_a"));
    }

    #[test]
    fn serde_roundtrip_camel_case() {
        let kb = sample();
        let json = serde_json::to_string(&kb).expect("serialize");
        assert!(json.contains("fileName"));
        assert!(json.contains("contentHash"));
        let back: KnowledgeBase = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(back.documents, kb.documents);
        assert_eq!(back.chunks.len(), 2);
        assert_eq!(back.embeddings_indexed(), 2);
    }

    #[test]
    fn hash_dedupe_detection() {
        let kb = sample();
        assert!(kb.has_hash("h1"));
        assert!(!kb.has_hash("h2"));
        assert_eq!(content_hash("abc"), content_hash("abc"));
        assert_ne!(content_hash("abc"), content_hash("abd"));
    }
}
