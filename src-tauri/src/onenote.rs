//! Text of OneNote section files (`.one`), page by page.

use onenote_parser::Parser;
use onenote_parser::contents::{Content, OutlineItem};
use onenote_parser::page::{Page, PageContent};
use onenote_parser::section::Section;
use typed_path::TypedPath;

/// Sections hold screenshots and attachments, so they are far larger than their text.
pub const MAX_ONENOTE_BYTES: usize = 200 * 1024 * 1024;

/// Extracts the text of every page. Returns it with the number of pages.
///
/// The parser runs on its own thread: a damaged file can make it panic or recurse deeply, and
/// that must not take the app down.
pub fn extract_text(file_name: &str, bytes: &[u8]) -> Result<(String, usize), String> {
    std::thread::scope(|scope| {
        std::thread::Builder::new()
            .name("onenote-parser".to_string())
            .stack_size(16 * 1024 * 1024)
            .spawn_scoped(scope, || {
                let section = Parser::new()
                    .parse_section_buffer(bytes, TypedPath::derive("section.one"))
                    .map_err(|e| format!("Não foi possível ler `{file_name}`: {e}"))?;
                Ok(section_text(&section))
            })
            .map_err(|e| format!("Não foi possível ler `{file_name}`: {e}"))?
            .join()
            .unwrap_or_else(|_| Err(format!("`{file_name}` está danificado ou protegido")))
    })
}

fn section_text(section: &Section) -> (String, usize) {
    let mut out = String::new();
    let mut pages = 0;
    for page in section.page_series().iter().flat_map(|s| s.pages()) {
        pages += 1;
        push_page(&mut out, page);
    }
    (out, pages)
}

fn push_page(out: &mut String, page: &Page) {
    let title = page.title_text().map(clean).unwrap_or_default();
    if !title.is_empty() {
        out.push_str("\n\n# ");
        out.push_str(&title);
        out.push_str("\n\n");
    } else {
        out.push_str("\n\n");
    }
    for content in page.contents() {
        match content {
            PageContent::Outline(outline) => push_items(out, outline.items(), 0),
            PageContent::Image(image) => push_line(out, 0, image.text().unwrap_or_default()),
            PageContent::EmbeddedFile(file) => {
                push_line(out, 0, &format!("[Anexo: {}]", file.filename()));
            }
            _ => {}
        }
    }
}

fn push_items(out: &mut String, items: &[OutlineItem], depth: usize) {
    for item in items {
        match item {
            OutlineItem::Group(group) => push_items(out, group.outlines(), depth),
            OutlineItem::Element(element) => {
                let list = !element.list_contents().is_empty();
                for content in element.contents() {
                    push_content(out, content, depth, list);
                }
                push_items(out, element.children(), depth + 1);
            }
        }
    }
}

fn push_content(out: &mut String, content: &Content, depth: usize, list: bool) {
    match content {
        Content::RichText(text) => {
            let line = clean(text.text());
            if !line.is_empty() {
                push_line(out, depth, &if list { format!("- {line}") } else { line });
            }
        }
        Content::Table(table) => {
            for row in table.contents() {
                let cells: Vec<String> = row
                    .contents()
                    .iter()
                    .map(|cell| {
                        let mut inner = String::new();
                        for element in cell.contents() {
                            for content in element.contents() {
                                push_content(&mut inner, content, 0, false);
                            }
                            push_items(&mut inner, element.children(), 0);
                        }
                        inner.split_whitespace().collect::<Vec<_>>().join(" ")
                    })
                    .collect();
                if cells.iter().any(|c| !c.is_empty()) {
                    push_line(out, depth, &cells.join(" | "));
                }
            }
        }
        // OneNote stores the text it recognized in pictures, such as screenshots.
        Content::Image(image) => push_line(out, depth, &clean(image.text().unwrap_or_default())),
        Content::EmbeddedFile(file) => {
            push_line(out, depth, &format!("[Anexo: {}]", file.filename()));
        }
        _ => {}
    }
}

fn push_line(out: &mut String, depth: usize, line: &str) {
    if line.trim().is_empty() {
        return;
    }
    out.push_str(&"  ".repeat(depth.min(6)));
    out.push_str(line.trim_end());
    out.push('\n');
}

/// Links are stored inside the text as `\u{fddf}HYPERLINK "address"label`: keeps the label.
fn clean(raw: &str) -> String {
    const MARK: &str = "\u{fddf}HYPERLINK \"";
    let mut out = String::with_capacity(raw.len());
    let mut rest = raw;
    while let Some(start) = rest.find(MARK) {
        out.push_str(&rest[..start]);
        let after = &rest[start + MARK.len()..];
        match after.find('"') {
            Some(end) => rest = &after[end + 1..],
            None => rest = "",
        }
    }
    out.push_str(rest);
    out.replace('\u{b}', "\n")
        .chars()
        // Equations use U+FDD0..U+FDEF to mark their structure.
        .map(|c| {
            if ('\u{fdd0}'..='\u{fdef}').contains(&c) {
                ' '
            } else {
                c
            }
        })
        .filter(|c| *c == '\n' || *c == '\t' || !c.is_control())
        .collect::<String>()
        .trim()
        .to_string()
}

/// `Reuniões.one (On 12-30-2026).one` is a dated backup of `Reuniões.one`.
/// Returns the name of the section, whatever the language of the date.
pub fn section_name(file_name: &str) -> &str {
    let lower = file_name.to_ascii_lowercase();
    match lower.rfind(".one (") {
        Some(at) if lower.ends_with(").one") => &file_name[..at + 4],
        _ => file_name,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DESKTOP: &[u8] = include_bytes!("../tests/fixtures/onenote/desktop.one");
    const ONEDRIVE: &[u8] = include_bytes!("../tests/fixtures/onenote/onedrive.one");
    const LISTS: &[u8] = include_bytes!("../tests/fixtures/onenote/lists.one");
    const DAMAGED: &[u8] = include_bytes!("../tests/fixtures/onenote/damaged.one");

    #[test]
    fn reads_pages_and_tables_of_a_desktop_section() {
        let (text, pages) = extract_text("a.one", DESKTOP).unwrap();
        assert_eq!(pages, 3);
        assert!(text.contains("# Another page"));
        assert!(text.contains("TEST | D"));
    }

    #[test]
    fn reads_lists_and_accents() {
        let (text, pages) = extract_text("a.one", LISTS).unwrap();
        assert_eq!(pages, 4);
        assert!(text.contains("Voici ma section de test sans difficulté particulière"));
        assert!(text.contains("  - Entrée 1\n    - Entrée 1.1"));
        assert!(!text.contains("HYPERLINK"));
    }

    #[test]
    fn reads_a_section_downloaded_from_onedrive() {
        // OneDrive wraps the section in another container, with its own identifier.
        assert_ne!(ONEDRIVE[48..64], DESKTOP[48..64]);
        let (text, pages) = extract_text("a.one", ONEDRIVE).unwrap();
        println!("{pages}\n{text}");
        assert!(pages > 0 && !text.trim().is_empty());
    }

    #[test]
    fn damaged_files_are_errors() {
        assert!(extract_text("a.one", DAMAGED).is_err());
        assert!(extract_text("a.one", b"nada").is_err());
        for cut in [100, 1_000, 10_000, 30_000] {
            let _ = extract_text("a.one", &DESKTOP[..cut]);
        }
    }

    #[test]
    fn keeps_only_the_label_of_links() {
        assert_eq!(
            clean("Ver \u{fddf}HYPERLINK \"https://x.pt\"o guia\u{b}já"),
            "Ver o guia\njá"
        );
    }

    #[test]
    fn recognizes_dated_backups_in_any_language() {
        assert_eq!(section_name("SAP.one (On 12-30-2026).one"), "SAP.one");
        assert_eq!(
            section_name("Reuniões.one (Em 30-12-2026).one"),
            "Reuniões.one"
        );
        assert_eq!(section_name("SAP.one"), "SAP.one");
        assert_eq!(section_name("Plano (novo).one"), "Plano (novo).one");
    }
}
