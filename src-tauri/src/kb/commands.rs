//! Tauri commands + JSON persistence for the MeetingKB knowledge base.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_dialog::DialogExt;

use crate::AppState;
use crate::config::settings::AppSettings;
use crate::config::vault;
use crate::documents;

use super::embed;
use super::folder::{self, KbFolder, SyncReport};
use super::ingest;
use super::retrieve;
use super::store::{KbDocument, KnowledgeBase};

fn kb_file(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app
        .path()
        .app_local_data_dir()
        .map_err(|e| format!("app data dir: {e}"))?;
    Ok(dir.join("kb").join("kb.json"))
}

pub fn load_kb(app: &AppHandle) -> KnowledgeBase {
    let path = match kb_file(app) {
        Ok(p) => p,
        Err(_) => return KnowledgeBase::default(),
    };
    vault::load(&path).unwrap_or_default()
}

pub fn save_kb(app: &AppHandle, kb: &KnowledgeBase) -> Result<(), String> {
    let path = kb_file(app)?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("create kb dir: {e}"))?;
    }
    let json = serde_json::to_vec(kb).map_err(|e| e.to_string())?;
    vault::save(&path, &json)
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KbStatePayload {
    pub enabled: bool,
    pub top_k: usize,
    pub embed_backend: String,
    pub ollama_url: String,
    pub ollama_model: String,
    pub documents: Vec<KbDocument>,
    pub chunk_count: usize,
    pub embeddings_indexed: usize,
    pub folders: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KbSearchHit {
    pub doc_name: String,
    pub ordinal: usize,
    pub score: f32,
    pub text: String,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct IndexProgress {
    done: usize,
    total: usize,
}

fn snapshot_kb(state: &State<AppState>) -> Result<KnowledgeBase, String> {
    state
        .kb
        .lock()
        .map(|k| k.clone())
        .map_err(|_| "A base de documentos ficou bloqueada. Reinicia a aplicação".to_string())
}

fn settings_snapshot(state: &State<AppState>) -> AppSettings {
    state.settings.lock().map(|s| s.clone()).unwrap_or_default()
}

#[tauri::command]
pub fn kb_get_state(state: State<AppState>) -> Result<KbStatePayload, String> {
    let kb = snapshot_kb(&state)?;
    let s = settings_snapshot(&state);
    Ok(KbStatePayload {
        enabled: s.kb_enabled,
        top_k: s.kb_top_k,
        embed_backend: s.kb_embed_backend.clone(),
        ollama_url: s.kb_ollama_url.clone(),
        ollama_model: s.kb_ollama_model.clone(),
        documents: kb.documents.clone(),
        chunk_count: kb.chunk_count(),
        embeddings_indexed: kb.embeddings_indexed(),
        folders: kb.folders.iter().map(|f| f.path.clone()).collect(),
    })
}

// `async` keeps the parsing of a large PDF off the UI thread.
#[tauri::command(async)]
pub fn kb_add_bytes(
    app: AppHandle,
    state: State<AppState>,
    file_name: String,
    bytes: Vec<u8>,
) -> Result<KbDocument, String> {
    let parsed = documents::parse_document_bytes_with(
        &file_name,
        &bytes,
        documents::ExtractLimits::KNOWLEDGE_BASE,
    )?;
    let mut kb = state
        .kb
        .lock()
        .map_err(|_| "A base de documentos ficou bloqueada. Reinicia a aplicação".to_string())?;
    // Change memory only once the disk write succeeded.
    let mut next = kb.clone();
    let doc = ingest::add_parsed(&mut next, &parsed)?;
    save_kb(&app, &next)?;
    *kb = next;
    index_new_documents(&app);
    Ok(doc)
}

#[tauri::command]
pub fn kb_add_text(
    app: AppHandle,
    state: State<AppState>,
    name: String,
    text: String,
) -> Result<KbDocument, String> {
    let mut kb = state
        .kb
        .lock()
        .map_err(|_| "A base de documentos ficou bloqueada. Reinicia a aplicação".to_string())?;
    // Change memory only once the disk write succeeded.
    let mut next = kb.clone();
    let doc = ingest::add_text(&mut next, &name, &text)?;
    save_kb(&app, &next)?;
    *kb = next;
    index_new_documents(&app);
    Ok(doc)
}

#[tauri::command]
pub fn kb_remove_document(
    app: AppHandle,
    state: State<AppState>,
    doc_id: String,
) -> Result<(), String> {
    let mut kb = state
        .kb
        .lock()
        .map_err(|_| "A base de documentos ficou bloqueada. Reinicia a aplicação".to_string())?;
    let mut next = kb.clone();
    if !next.remove_document(&doc_id) {
        return Err("Esse documento já não existe".to_string());
    }
    save_kb(&app, &next)?;
    *kb = next;
    Ok(())
}

#[tauri::command]
pub async fn kb_search(app: AppHandle, query: String) -> Result<Vec<KbSearchHit>, String> {
    let (kb, s) = {
        let state = app.state::<AppState>();
        (snapshot_kb(&state)?, settings_snapshot(&state))
    };
    let qe = if s.kb_embed_backend == "ollama"
        && !kb.embeddings.is_empty()
        && kb.embedding_model == s.kb_ollama_model
    {
        embed::embed_query(&s.kb_ollama_url, &s.kb_ollama_model, &query)
            .await
            .ok()
    } else {
        None
    };
    let hits = retrieve::hybrid_rank(&kb, &query, qe.as_deref(), 6);
    Ok(hits
        .into_iter()
        .map(|h| KbSearchHit {
            doc_name: h.doc_name,
            ordinal: h.ordinal,
            score: h.score,
            text: h.text,
        })
        .collect())
}

/// Once the user has indexed by meaning, new documents follow without another click.
fn index_new_documents(app: &AppHandle) {
    static INDEXING: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let _one_at_a_time = INDEXING.lock().await;
        let wanted = {
            let state = app.state::<AppState>();
            let s = settings_snapshot(&state);
            snapshot_kb(&state).is_ok_and(|kb| needs_indexing(&kb, &s))
        };
        if !wanted {
            return;
        }
        match kb_index_embeddings(app.clone()).await {
            Ok(_) => {
                let _ = app.emit("kb:changed", ());
            }
            // Word search still finds the new documents.
            Err(e) => tracing::warn!(error = %e, "new documents not indexed by meaning"),
        }
    });
}

fn needs_indexing(kb: &KnowledgeBase, s: &AppSettings) -> bool {
    s.kb_embed_backend == "ollama"
        && kb.embedding_model == s.kb_ollama_model
        && !kb.embeddings.is_empty()
        && kb.chunks.iter().any(|c| !kb.embeddings.contains_key(&c.id))
}

#[tauri::command]
pub async fn kb_index_embeddings(app: AppHandle) -> Result<usize, String> {
    let (s, kb) = {
        let state = app.state::<AppState>();
        (settings_snapshot(&state), snapshot_kb(&state)?)
    };
    if s.kb_embed_backend != "ollama" {
        return Err("Escolhe primeiro «Palavras e significado (Ollama)» e guarda".to_string());
    }
    let same_model = kb.embedding_model == s.kb_ollama_model;
    let pending: Vec<(String, String)> = kb
        .chunks
        .iter()
        .filter(|c| !same_model || !kb.embeddings.contains_key(&c.id))
        .map(|c| (c.id.clone(), c.text.clone()))
        .collect();
    let total = pending.len();
    if total == 0 {
        return Ok(0);
    }
    let mut computed: Vec<(String, Vec<f32>)> = Vec::new();
    let mut done = 0usize;
    for batch in pending.chunks(32) {
        let ids: Vec<String> = batch.iter().map(|(id, _)| id.clone()).collect();
        let texts: Vec<String> = batch.iter().map(|(_, t)| t.clone()).collect();
        let vecs = embed::ollama_embed(&s.kb_ollama_url, &s.kb_ollama_model, &texts).await?;
        if vecs.len() != ids.len() {
            return Err("O Ollama devolveu resultados incompletos".to_string());
        }
        for (id, v) in ids.into_iter().zip(vecs) {
            computed.push((id, v));
        }
        done += batch.len();
        let _ = app.emit("kb:index-progress", IndexProgress { done, total });
    }
    {
        let state = app.state::<AppState>();
        let mut guard = state.kb.lock().map_err(|_| {
            "A base de documentos ficou bloqueada. Reinicia a aplicação".to_string()
        })?;
        if guard.embedding_model != s.kb_ollama_model {
            guard.embeddings.clear();
            guard.embedding_model = s.kb_ollama_model.clone();
        }
        for (id, v) in computed {
            // A document can be removed while it is being embedded.
            if guard.chunks.iter().any(|c| c.id == id) {
                guard.embeddings.insert(id, v);
            }
        }
        save_kb(&app, &guard)?;
    }
    Ok(done)
}

/// One sync at a time: two would index the same new files twice.
static SYNCING: Mutex<()> = Mutex::new(());

/// Brings every connected folder up to date. Blocking: call it off the UI thread.
pub fn sync_folders(app: &AppHandle) -> Result<SyncReport, String> {
    let _running = SYNCING.lock().unwrap_or_else(|e| e.into_inner());
    let state = app.state::<AppState>();
    let before = snapshot_kb(&state)?;
    let mut report = SyncReport::default();
    for entry in &before.folders {
        // Parsing can take a while, so it runs on a copy and the live answers keep going.
        let mut work = snapshot_kb(&state)?;
        folder::sync_folder(&mut work, &entry.path, &mut report, |done, total| {
            if done % 10 == 0 || done == total {
                let _ = app.emit("kb:folder-progress", IndexProgress { done, total });
            }
        });
        let mut kb = state.kb.lock().map_err(|_| {
            "A base de documentos ficou bloqueada. Reinicia a aplicação".to_string()
        })?;
        let Some(next) = merge_folder(&kb, work, &entry.path) else {
            continue; // The folder was disconnected meanwhile.
        };
        if next.documents != kb.documents || next.folders != kb.folders {
            save_kb(app, &next)?;
            *kb = next;
        }
    }
    let _ = app.emit("kb:changed", ());
    index_new_documents(app);
    Ok(report)
}

/// Takes only what belongs to `folder` from `synced`, so a document added or removed by hand
/// during the sync is not lost.
fn merge_folder(
    current: &KnowledgeBase,
    synced: KnowledgeBase,
    folder: &str,
) -> Option<KnowledgeBase> {
    let mut next = current.clone();
    let slot = next.folders.iter_mut().find(|f| f.path == folder)?;
    if let Some(updated) = synced.folders.iter().find(|f| f.path == folder) {
        *slot = updated.clone();
    }
    let belongs = |d: &KbDocument| d.folder.as_deref() == Some(folder);
    let stale: Vec<String> = next
        .documents
        .iter()
        .filter(|d| belongs(d) && !synced.documents.iter().any(|s| s.id == d.id))
        .map(|d| d.id.clone())
        .collect();
    for id in stale {
        next.remove_document(&id);
    }
    let new_docs: Vec<KbDocument> = synced
        .documents
        .into_iter()
        .filter(|d| belongs(d) && !next.documents.iter().any(|n| n.id == d.id))
        .filter(|d| !next.has_hash(&d.content_hash))
        .collect();
    next.chunks.extend(
        synced
            .chunks
            .into_iter()
            .filter(|c| new_docs.iter().any(|d| d.id == c.doc_id)),
    );
    next.documents.extend(new_docs);
    Some(next)
}

/// Opens the system folder picker, connects the chosen folder and indexes it.
/// Returns `None` when the user cancels.
#[tauri::command(async)]
pub fn kb_connect_folder(
    app: AppHandle,
    state: State<AppState>,
) -> Result<Option<SyncReport>, String> {
    let Some(picked) = app.dialog().file().blocking_pick_folder() else {
        return Ok(None);
    };
    let path = picked
        .into_path()
        .map_err(|e| format!("Pasta inválida: {e}"))?;
    connect(&app, &state, &path).map(Some)
}

fn connect(app: &AppHandle, state: &State<AppState>, path: &Path) -> Result<SyncReport, String> {
    {
        let mut kb = state.kb.lock().map_err(|_| {
            "A base de documentos ficou bloqueada. Reinicia a aplicação".to_string()
        })?;
        folder::check_folder(path, app.path().home_dir().ok().as_deref(), &kb.folders)?;
        let mut next = kb.clone();
        next.folders.push(KbFolder {
            path: path.to_string_lossy().to_string(),
            unreadable: Vec::new(),
        });
        save_kb(app, &next)?;
        *kb = next;
    }
    sync_folders(app)
}

#[tauri::command(async)]
pub fn kb_sync_folders(app: AppHandle) -> Result<SyncReport, String> {
    sync_folders(&app)
}

/// Forgets a folder and what was indexed from it. The files on disk are not touched.
#[tauri::command(async)]
pub fn kb_disconnect_folder(
    app: AppHandle,
    state: State<AppState>,
    path: String,
) -> Result<(), String> {
    let mut kb = state
        .kb
        .lock()
        .map_err(|_| "A base de documentos ficou bloqueada. Reinicia a aplicação".to_string())?;
    let mut next = kb.clone();
    next.folders.retain(|f| f.path != path);
    let ids: Vec<String> = next
        .documents
        .iter()
        .filter(|d| d.folder.as_deref() == Some(path.as_str()))
        .map(|d| d.id.clone())
        .collect();
    for id in ids {
        next.remove_document(&id);
    }
    save_kb(&app, &next)?;
    *kb = next;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_documents_are_indexed_only_after_the_user_indexed_once() {
        let settings = AppSettings {
            kb_embed_backend: "ollama".into(),
            ..Default::default()
        };
        let mut kb = KnowledgeBase::default();
        ingest::add_text(&mut kb, "a.md", "Primeiro documento.").unwrap();
        assert!(!needs_indexing(&kb, &settings));

        kb.embedding_model = settings.kb_ollama_model.clone();
        kb.embeddings.insert(kb.chunks[0].id.clone(), vec![1.0]);
        assert!(!needs_indexing(&kb, &settings));

        ingest::add_text(&mut kb, "b.md", "Segundo documento.").unwrap();
        assert!(needs_indexing(&kb, &settings));
        assert!(!needs_indexing(&kb, &AppSettings::default()));
    }

    #[test]
    fn merging_a_sync_keeps_changes_made_by_hand_meanwhile() {
        let mut before = KnowledgeBase::default();
        before.folders.push(KbFolder {
            path: "/docs".into(),
            unreadable: Vec::new(),
        });
        let old = ingest::add_text(&mut before, "velho.md", "Versão antiga.").unwrap();
        let manual = ingest::add_text(&mut before, "manual.md", "Apagado à mão.").unwrap();
        before.documents[0].folder = Some("/docs".into());

        let mut synced = before.clone();
        synced.remove_document(&old.id);
        ingest::add_text(&mut synced, "novo.md", "Versão nova.").unwrap();
        synced.documents.last_mut().unwrap().folder = Some("/docs".into());

        let mut current = before.clone();
        current.remove_document(&manual.id);
        ingest::add_text(&mut current, "nota.md", "Nota nova.").unwrap();

        let merged = merge_folder(&current, synced.clone(), "/docs").unwrap();
        let mut names: Vec<_> = merged.documents.iter().map(|d| &d.file_name[..]).collect();
        names.sort();
        assert_eq!(names, ["nota.md", "novo.md"]);
        assert_eq!(merged.chunk_count(), 2);

        current.folders.clear();
        assert!(merge_folder(&current, synced, "/docs").is_none());
    }
}
