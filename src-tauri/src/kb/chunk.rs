//! Deterministic text chunking + tokenization for the MeetingKB knowledge base.
//!
//! Chunks are packed on paragraph/sentence boundaries up to a target character
//! budget, with a small overlap carried from the previous chunk so facts that
//! straddle a boundary are still retrievable. Tokenization is Unicode-aware
//! and accent-insensitive with a small PT+EN stopword list.

pub const DEFAULT_TARGET_CHARS: usize = 1200;
pub const DEFAULT_OVERLAP_CHARS: usize = 160;

/// Split `text` into retrieval-sized chunks using the default budget.
pub fn chunk_text(text: &str) -> Vec<String> {
    chunk_text_with(text, DEFAULT_TARGET_CHARS, DEFAULT_OVERLAP_CHARS)
}

pub fn chunk_text_with(text: &str, target: usize, overlap: usize) -> Vec<String> {
    let text = text.trim();
    if text.is_empty() {
        return Vec::new();
    }
    let target = target.max(200);
    if text.chars().count() <= target {
        return vec![text.to_string()];
    }

    // 1) Break into paragraph-sized pieces; oversized paragraphs become sentences.
    let mut pieces: Vec<String> = Vec::new();
    for para in text.split("\n\n") {
        let para = para.trim();
        if para.is_empty() {
            continue;
        }
        if para.chars().count() <= target {
            pieces.push(para.to_string());
        } else {
            pieces.extend(split_sentences(para, target));
        }
    }

    // 2) Greedily pack pieces, carrying an overlap tail between chunks.
    let mut chunks: Vec<String> = Vec::new();
    let mut current = String::new();
    let mut current_chars = 0usize;
    for piece in pieces {
        let piece_chars = piece.chars().count();
        if current_chars > 0 && current_chars + 2 + piece_chars > target {
            chunks.push(current.trim().to_string());
            let tail = overlap_tail(&current, overlap);
            current_chars = tail.chars().count();
            current = tail;
        }
        if !current.is_empty() {
            current.push_str("\n\n");
            current_chars += 2;
        }
        current.push_str(&piece);
        current_chars += piece_chars;
    }
    if !current.trim().is_empty() {
        chunks.push(current.trim().to_string());
    }
    chunks.retain(|c| !c.trim().is_empty());
    chunks
}

/// Split an oversized paragraph on sentence boundaries; hard-split anything
/// still larger than `target` so a single runaway sentence cannot blow the budget.
fn split_sentences(para: &str, target: usize) -> Vec<String> {
    let mut sentences: Vec<String> = Vec::new();
    let mut buf = String::new();
    let chars: Vec<char> = para.chars().collect();
    let mut i = 0usize;
    while i < chars.len() {
        buf.push(chars[i]);
        let boundary = matches!(chars[i], '.' | '?' | '!' | '\n')
            && (i + 1 == chars.len() || chars[i + 1].is_whitespace());
        if boundary {
            let s = buf.trim().to_string();
            if !s.is_empty() {
                sentences.push(s);
            }
            buf.clear();
        }
        i += 1;
    }
    if !buf.trim().is_empty() {
        sentences.push(buf.trim().to_string());
    }

    let mut out = Vec::new();
    for s in sentences {
        if s.chars().count() <= target {
            out.push(s);
        } else {
            let cs: Vec<char> = s.chars().collect();
            for piece in cs.chunks(target) {
                let p: String = piece.iter().collect();
                if !p.trim().is_empty() {
                    out.push(p);
                }
            }
        }
    }
    out
}

/// Last `overlap` chars of a chunk, trimmed forward to a word boundary.
fn overlap_tail(chunk: &str, overlap: usize) -> String {
    if overlap == 0 {
        return String::new();
    }
    let cs: Vec<char> = chunk.chars().collect();
    if cs.len() <= overlap {
        return chunk.to_string();
    }
    let tail: String = cs[cs.len() - overlap..].iter().collect();
    match tail.find(char::is_whitespace) {
        Some(pos) => tail[pos..].trim_start().to_string(),
        None => tail,
    }
}

// Written without accents: tokens are compared after folding.
const STOPWORDS: &[&str] = &[
    // English
    "the", "and", "for", "are", "but", "not", "you", "your", "with", "this", "that", "from", "have",
    "has", "was", "were", "will", "would", "can", "could", "should", "what", "when", "where",
    "which", "who", "how", "why", "does", "do", "is", "it", "its", "of", "on", "in", "to", "an",
    "as", "at", "be", "by", "or", "if", "we", "our", "they", "their", // Portuguese
    "de", "da", "do", "das", "dos", "ou", "que", "qual", "quais", "como", "para", "por", "com",
    "sem", "em", "no", "na", "nos", "nas", "um", "uma", "uns", "umas", "ao", "aos", "ser", "estar",
    "tem", "foi", "sao", "estao", "isso", "isto", "este", "esta", "esse", "essa", "ele", "ela",
    "eles", "elas", "eu", "voce", "voces", "seu", "sua", "seus", "suas", "meu", "minha", "mais",
    "menos", "muito", "pouco", "ja", "nao", "sim", "ate", "entre", "sobre", "depois", "antes",
    "quando", "onde", "porque",
];

fn is_stopword(token: &str) -> bool {
    STOPWORDS.contains(&token)
}

/// Strip Latin accents, so "preco" finds "preço". Some PDFs store the accent as a
/// separate combining character; those are dropped.
fn fold_accents(text: &str) -> String {
    text.chars()
        .filter(|c| !matches!(c, '\u{300}'..='\u{36f}'))
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' | 'å' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            _ => c,
        })
        .collect()
}

/// Lowercase, accent-free, Unicode-alphanumeric tokens, stopwords removed.
pub fn tokenize(text: &str) -> Vec<String> {
    fold_accents(&text.to_lowercase())
        .split(|c: char| !c.is_alphanumeric())
        .filter(|t| t.chars().count() >= 2 && !is_stopword(t))
        .map(|t| t.to_string())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_text_is_one_chunk() {
        let chunks = chunk_text("O plano Pro custa 29 euros por mês.");
        assert_eq!(chunks.len(), 1);
        assert!(chunks[0].contains("29 euros"));
    }

    #[test]
    fn empty_text_yields_no_chunks() {
        assert!(chunk_text("   \n  ").is_empty());
    }

    #[test]
    fn long_text_splits_within_budget_and_overlaps() {
        let para = "O preço do plano Pro é 29 euros por mês com faturação anual. ".repeat(60);
        let text = format!("{para}\n\n{para}\n\n{para}");
        let chunks = chunk_text_with(&text, 600, 100);
        assert!(chunks.len() >= 3);
        for c in &chunks {
            assert!(
                c.chars().count() <= 600 + 100 + 4,
                "chunk too big: {}",
                c.chars().count()
            );
        }
    }

    #[test]
    fn runaway_sentence_is_hard_split() {
        let text = "x".repeat(5000);
        let chunks = chunk_text_with(&text, 500, 50);
        assert!(chunks.len() >= 10);
        assert!(chunks.iter().all(|c| c.chars().count() <= 550 + 4));
    }

    #[test]
    fn tokenize_folds_accents_and_drops_stopwords() {
        let tokens = tokenize("Qual é o preço do plano Pro? Os descontos são anuais.");
        assert!(tokens.contains(&"preco".to_string()));
        assert_eq!(tokenize("prec\u{327}o"), vec!["preco"]);
        assert!(tokenize("não já são até").is_empty());
        assert!(tokens.contains(&"pro".to_string()));
        assert!(tokens.contains(&"descontos".to_string()));
        assert!(!tokens.contains(&"qual".to_string()));
        assert!(!tokens.contains(&"do".to_string()));
    }
}
