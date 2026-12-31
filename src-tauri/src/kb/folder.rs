//! Connected folders: the documents inside are indexed and kept up to date.
//!
//! The app only reads. It never writes to, moves or deletes anything in the folder.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use serde::{Deserialize, Serialize};

use crate::documents::{ExtractLimits, max_bytes, parse_document_bytes_with};
use crate::onenote;

use super::ingest::add_parsed;
use super::store::{FileStamp, KnowledgeBase};

/// Documents only. Source code, logs and settings files can hold passwords, and nobody
/// expects them to be read because a folder was connected.
const FOLDER_EXTENSIONS: &[&str] = &["pdf", "docx", "doc", "txt", "md", "markdown", "csv", "one"];
const SKIPPED_DIRS: &[&str] = &[
    "node_modules",
    "target",
    "dist",
    "build",
    "__pycache__",
    "onenote_recyclebin",
];
pub const MAX_FOLDER_FILES: usize = 500;
/// Search time grows with the number of chunks; see `bm25` for timings.
pub const MAX_TOTAL_CHUNKS: usize = 10_000;
const MAX_DEPTH: usize = 12;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct KbFolder {
    pub path: String,
    /// Files that could not be read, so they are not tried again until they change.
    #[serde(default)]
    pub unreadable: Vec<FileStamp>,
}

#[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SyncReport {
    pub added: usize,
    pub updated: usize,
    pub removed: usize,
    /// Same content as a document that is already indexed.
    pub duplicates: usize,
    pub unreadable: Vec<String>,
    /// Kept in the cloud only: reading them would download them.
    pub cloud_only: usize,
    /// Left out by the file or size limits.
    pub over_limit: usize,
    /// Folders that could not be opened. Their documents are kept.
    pub unavailable: Vec<String>,
}

#[derive(Debug, Default)]
pub struct Scan {
    pub files: Vec<FileStamp>,
    pub cloud_only: usize,
    pub over_limit: usize,
    /// False when part of the tree could not be listed, so a missing file proves nothing.
    pub complete: bool,
}

#[cfg(windows)]
fn is_cloud_only(meta: &std::fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    const OFFLINE: u32 = 0x1000;
    const RECALL_ON_OPEN: u32 = 0x4_0000;
    const RECALL_ON_DATA_ACCESS: u32 = 0x40_0000;
    meta.file_attributes() & (OFFLINE | RECALL_ON_OPEN | RECALL_ON_DATA_ACCESS) != 0
}

#[cfg(not(windows))]
fn is_cloud_only(_meta: &std::fs::Metadata) -> bool {
    false
}

fn wanted_extension(path: &Path) -> Option<String> {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase())
        .filter(|e| FOLDER_EXTENSIONS.contains(&e.as_str()))
}

/// OneNote keeps several dated backups of each section: only the newest is worth reading.
fn keep_newest_backups(files: &mut Vec<FileStamp>) {
    let key = |f: &FileStamp| {
        let path = Path::new(&f.path);
        let name = path.file_name()?.to_str()?;
        let section = onenote::section_name(name);
        (section != name).then(|| (path.with_file_name(section), f.modified_ms))
    };
    let mut newest: HashMap<PathBuf, (u64, String)> = HashMap::new();
    for file in files.iter() {
        if let Some((section, modified)) = key(file) {
            let best = newest.entry(section).or_default();
            if (modified, &file.path) > (best.0, &best.1) {
                *best = (modified, file.path.clone());
            }
        }
    }
    files.retain(|f| key(f).is_none_or(|(section, _)| newest[&section].1 == f.path));
}

/// Lists the documents of a folder and its subfolders. Links are not followed.
pub fn scan(root: &Path) -> Result<Scan, String> {
    let mut out = Scan {
        complete: true,
        ..Scan::default()
    };
    let mut pending = vec![(root.to_path_buf(), 0usize)];
    while let Some((dir, depth)) = pending.pop() {
        let entries = match std::fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(e) if depth == 0 => {
                return Err(format!("Não foi possível abrir {}: {e}", root.display()));
            }
            Err(_) => {
                out.complete = false;
                continue;
            }
        };
        for entry in entries {
            let Ok(entry) = entry else {
                out.complete = false;
                continue;
            };
            let name = entry.file_name().to_string_lossy().to_string();
            // `~$` marks the lock file of an open Office document.
            if name.starts_with('.') || name.starts_with("~$") {
                continue;
            }
            let Ok(kind) = entry.file_type() else {
                out.complete = false;
                continue;
            };
            if kind.is_symlink() {
                continue;
            }
            let path = entry.path();
            if kind.is_dir() {
                if SKIPPED_DIRS.contains(&name.to_ascii_lowercase().as_str()) {
                    continue;
                }
                if depth >= MAX_DEPTH {
                    out.complete = false;
                } else {
                    pending.push((path, depth + 1));
                }
                continue;
            }
            let Some(ext) = wanted_extension(&path) else {
                continue;
            };
            let Ok(meta) = entry.metadata() else {
                out.complete = false;
                continue;
            };
            if is_cloud_only(&meta) {
                out.cloud_only += 1;
                // It may have been indexed while it was on this computer.
                out.complete = false;
                continue;
            }
            if meta.len() > max_bytes(&ext) as u64 {
                out.over_limit += 1;
                continue;
            }
            out.files.push(FileStamp {
                path: path.to_string_lossy().to_string(),
                size: meta.len(),
                modified_ms: meta
                    .modified()
                    .ok()
                    .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                    .map(|d| d.as_millis() as u64)
                    .unwrap_or(0),
            });
        }
    }
    keep_newest_backups(&mut out.files);
    out.files.sort_by(|a, b| a.path.cmp(&b.path));
    if out.files.len() > MAX_FOLDER_FILES {
        out.over_limit += out.files.len() - MAX_FOLDER_FILES;
        out.files.truncate(MAX_FOLDER_FILES);
    }
    Ok(out)
}

/// Path inside the folder, with `/`, so an answer can name the file clearly.
fn display_name(root: &Path, file: &Path) -> String {
    file.strip_prefix(root)
        .unwrap_or(file)
        .components()
        .map(|c| c.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/")
}

/// Brings `kb` up to date with one connected folder. Works on a copy that the caller owns.
pub fn sync_folder(
    kb: &mut KnowledgeBase,
    folder: &str,
    report: &mut SyncReport,
    mut progress: impl FnMut(usize, usize),
) {
    let root = PathBuf::from(folder);
    let scan = match scan(&root) {
        Ok(scan) => scan,
        // An unplugged drive must not wipe what was indexed from it.
        Err(_) => {
            report.unavailable.push(folder.to_string());
            return;
        }
    };
    report.cloud_only += scan.cloud_only;
    report.over_limit += scan.over_limit;

    let known_unreadable = kb
        .folders
        .iter()
        .find(|f| f.path == folder)
        .map(|f| f.unreadable.clone())
        .unwrap_or_default();
    let mut unreadable = Vec::new();

    if scan.complete {
        let gone: Vec<String> = kb
            .documents
            .iter()
            .filter(|d| d.folder.as_deref() == Some(folder))
            .filter(|d| {
                d.source
                    .as_ref()
                    .is_none_or(|s| !scan.files.iter().any(|f| f.path == s.path))
            })
            .map(|d| d.id.clone())
            .collect();
        for id in gone {
            kb.remove_document(&id);
            report.removed += 1;
        }
    }

    let total = scan.files.len();
    for (i, file) in scan.files.into_iter().enumerate() {
        progress(i + 1, total);
        if known_unreadable.contains(&file) {
            unreadable.push(file);
            continue;
        }
        let previous = kb
            .documents
            .iter()
            .find(|d| {
                d.folder.as_deref() == Some(folder)
                    && d.source.as_ref().is_some_and(|s| s.path == file.path)
            })
            .cloned();
        if previous.as_ref().and_then(|d| d.source.as_ref()) == Some(&file) {
            continue;
        }
        if kb.chunk_count() >= MAX_TOTAL_CHUNKS {
            report.over_limit += 1;
            continue;
        }
        let path = Path::new(&file.path);
        let name = display_name(&root, path);
        let parsed = std::fs::read(path)
            .map_err(|e| e.to_string())
            .and_then(|bytes| {
                parse_document_bytes_with(&name, &bytes, ExtractLimits::KNOWLEDGE_BASE)
            });
        let mut parsed = match parsed {
            Ok(parsed) => parsed,
            Err(_) => {
                // A file being saved right now can fail once: keep the last good version.
                report.unreadable.push(name);
                if previous.is_none() {
                    unreadable.push(file);
                }
                continue;
            }
        };
        parsed.file_name = name;
        if let Some(old) = &previous {
            kb.remove_document(&old.id);
        }
        match add_parsed(kb, &parsed) {
            Ok(doc) => {
                if let Some(stored) = kb.documents.iter_mut().find(|d| d.id == doc.id) {
                    stored.folder = Some(folder.to_string());
                    stored.source = Some(file);
                }
                if previous.is_some() {
                    report.updated += 1;
                } else {
                    report.added += 1;
                }
            }
            Err(_) => report.duplicates += 1,
        }
    }
    if let Some(entry) = kb.folders.iter_mut().find(|f| f.path == folder) {
        entry.unreadable = unreadable;
    }
}

/// Rejects places that are too wide to be "the documentation folder".
pub fn check_folder(path: &Path, home: Option<&Path>, existing: &[KbFolder]) -> Result<(), String> {
    if !path.is_dir() {
        return Err("Essa pasta não existe.".to_string());
    }
    if path.parent().is_none() {
        return Err("Escolhe uma pasta, não o disco inteiro.".to_string());
    }
    if home.is_some_and(|h| h.starts_with(path)) {
        return Err(
            "Escolhe uma pasta mais específica do que a tua pasta de utilizador.".to_string(),
        );
    }
    for folder in existing {
        let other = Path::new(&folder.path);
        if path.starts_with(other) {
            return Err(format!("Essa pasta já está incluída em {}.", folder.path));
        }
        if other.starts_with(path) {
            return Err(format!(
                "Essa pasta contém {}, que já está ligada. Remove essa primeiro.",
                folder.path
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kb::retrieve::hybrid_rank;

    struct TempFolder(PathBuf);

    impl TempFolder {
        fn new(name: &str) -> Self {
            let dir = std::env::temp_dir().join(format!("oc-folder-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }
        fn write(&self, name: &str, text: &str) {
            let path = self.0.join(name);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        }
        fn path(&self) -> String {
            self.0.to_string_lossy().to_string()
        }
    }

    impl Drop for TempFolder {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn connected(folder: &TempFolder) -> KnowledgeBase {
        let mut kb = KnowledgeBase::default();
        kb.folders.push(KbFolder {
            path: folder.path(),
            unreadable: Vec::new(),
        });
        kb
    }

    fn sync(kb: &mut KnowledgeBase, folder: &TempFolder) -> SyncReport {
        let mut report = SyncReport::default();
        sync_folder(kb, &folder.path(), &mut report, |_, _| {});
        report
    }

    #[test]
    fn follows_new_changed_and_deleted_files() {
        let dir = TempFolder::new("follow");
        dir.write("precos.md", "O plano Pro custa 29 euros.");
        dir.write("sub/suporte.txt", "O suporte responde em 24 horas.");
        let mut kb = connected(&dir);
        assert_eq!(sync(&mut kb, &dir).added, 2);
        assert_eq!(
            hybrid_rank(&kb, "suporte", None, 1)[0].doc_name,
            "sub/suporte.txt"
        );
        assert_eq!(sync(&mut kb, &dir), SyncReport::default());

        dir.write("precos.md", "O plano Pro passou a custar 35 euros por mês.");
        std::fs::remove_file(dir.0.join("sub/suporte.txt")).unwrap();
        let report = sync(&mut kb, &dir);
        assert_eq!((report.added, report.updated, report.removed), (0, 1, 1));
        assert_eq!(kb.documents.len(), 1);
        assert!(hybrid_rank(&kb, "plano", None, 1)[0].text.contains("35"));
    }

    #[test]
    fn leaves_code_secrets_and_hidden_files_alone() {
        let dir = TempFolder::new("private");
        dir.write("guia.md", "Guia de instalação.");
        for name in [
            ".env",
            ".git/notas.md",
            "node_modules/x/readme.md",
            "config.json",
            "script.py",
            "server.log",
            "~$guia.docx",
        ] {
            dir.write(name, "password=segredo");
        }
        let mut kb = connected(&dir);
        assert_eq!(sync(&mut kb, &dir).added, 1);
        assert!(kb.chunks.iter().all(|c| !c.text.contains("segredo")));
    }

    #[test]
    fn reads_the_newest_onenote_backup_and_skips_deleted_pages() {
        let section = include_bytes!("../../tests/fixtures/onenote/desktop.one");
        let dir = TempFolder::new("onenote");
        for name in ["SAP/OneNote_RecycleBin", "SAP"] {
            std::fs::create_dir_all(dir.0.join(name)).unwrap();
        }
        std::fs::write(dir.0.join("SAP/OneNote_RecycleBin/Apagadas.one"), section).unwrap();
        let old = dir.0.join("SAP/Notas.one (On 12-29-2026).one");
        std::fs::write(&old, b"copia antiga").unwrap();
        std::fs::File::options()
            .write(true)
            .open(&old)
            .unwrap()
            .set_modified(UNIX_EPOCH + std::time::Duration::from_secs(1_000))
            .unwrap();
        std::fs::write(dir.0.join("SAP/Notas.one (On 12-30-2026).one"), section).unwrap();
        let mut kb = connected(&dir);
        let report = sync(&mut kb, &dir);
        assert_eq!((report.added, report.unreadable.len()), (1, 0));
        assert_eq!(
            kb.documents[0].file_name,
            "SAP/Notas.one (On 12-30-2026).one"
        );
        assert!(
            hybrid_rank(&kb, "three pages", None, 1)[0]
                .text
                .contains("three pages")
        );
    }

    #[test]
    fn a_missing_folder_keeps_its_documents() {
        let dir = TempFolder::new("unplugged");
        dir.write("a.md", "Conteúdo importante.");
        let mut kb = connected(&dir);
        sync(&mut kb, &dir);
        std::fs::remove_dir_all(&dir.0).unwrap();
        assert_eq!(sync(&mut kb, &dir).unavailable, vec![dir.path()]);
        assert_eq!(kb.documents.len(), 1);
    }

    #[test]
    fn manual_documents_are_never_touched_by_a_sync() {
        let dir = TempFolder::new("manual");
        dir.write("a.md", "Texto da pasta.");
        let mut kb = connected(&dir);
        crate::kb::ingest::add_text(&mut kb, "nota.md", "Nota colada à mão.").unwrap();
        sync(&mut kb, &dir);
        std::fs::remove_file(dir.0.join("a.md")).unwrap();
        sync(&mut kb, &dir);
        assert_eq!(kb.documents.len(), 1);
        assert_eq!(kb.documents[0].file_name, "nota.md");
    }

    #[test]
    fn unreadable_files_are_reported_once_until_they_change() {
        let dir = TempFolder::new("broken");
        dir.write("mau.pdf", "isto não é um PDF");
        let mut kb = connected(&dir);
        assert_eq!(sync(&mut kb, &dir).unreadable, vec!["mau.pdf".to_string()]);
        assert!(sync(&mut kb, &dir).unreadable.is_empty());
    }

    #[test]
    fn refuses_places_that_are_too_wide_or_already_covered() {
        let dir = TempFolder::new("check");
        dir.write("sub/a.md", "a");
        let sub = dir.0.join("sub");
        assert!(check_folder(&dir.0, None, &[]).is_ok());
        assert!(check_folder(Path::new("/"), None, &[]).is_err());
        assert!(check_folder(&dir.0, Some(&sub), &[]).is_err());
        let existing = [KbFolder {
            path: dir.path(),
            unreadable: Vec::new(),
        }];
        assert!(check_folder(&sub, None, &existing).is_err());
        assert!(check_folder(&dir.0.join("nada"), None, &[]).is_err());
    }
}
