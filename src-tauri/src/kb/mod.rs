//! MeetingKB knowledge base: ingest -> chunk -> BM25 (+ optional Ollama
//! embeddings) -> retrieve -> inject into the live-answer system prompt.
//!
//! Design goals: offline-first (BM25 needs zero setup), fast (retrieval is
//! in-memory; see `bm25` for timings), and private (documents
//! and embeddings stay on disk; only the chosen LLM provider sees the prompt).

pub mod bm25;
pub mod chunk;
pub mod commands;
pub mod embed;
pub mod folder;
pub mod ingest;
pub mod retrieve;
pub mod store;

use std::time::Duration;

use tauri::{AppHandle, Manager};

use crate::config::settings::AppSettings;

/// Augment the resolved system prompt with relevant KB excerpts for `query`.
/// Fast path: returns the prompt unchanged when the KB is disabled or empty.
pub async fn augment_system_prompt(
    app: &AppHandle,
    settings: &AppSettings,
    sys_prompt: String,
    query: &str,
) -> String {
    if !settings.kb_enabled {
        return sys_prompt;
    }
    let kb = {
        let state = app.state::<crate::AppState>();
        let guard = match state.kb.lock() {
            Ok(g) => g,
            Err(_) => return sys_prompt,
        };
        if guard.chunks.is_empty() {
            return sys_prompt;
        }
        guard.clone()
    };

    let top_k = settings.kb_top_k.clamp(1, 8);
    let mut query_emb: Option<Vec<f32>> = None;
    if settings.kb_embed_backend == "ollama"
        && !kb.embeddings.is_empty()
        && kb.embedding_model == settings.kb_ollama_model
    {
        // Short budget: never let a slow/unreachable Ollama stall the live answer.
        query_emb = tokio::time::timeout(
            Duration::from_millis(900),
            embed::embed_query(&settings.kb_ollama_url, &settings.kb_ollama_model, query),
        )
        .await
        .ok()
        .and_then(|r| r.ok());
    }

    let hits = retrieve::hybrid_rank(&kb, query, query_emb.as_deref(), top_k);
    let block = retrieve::format_context_block(&hits, retrieve::context_budget(top_k));
    if block.is_empty() {
        return sys_prompt;
    }
    format!("{sys_prompt}\n\n{block}")
}
