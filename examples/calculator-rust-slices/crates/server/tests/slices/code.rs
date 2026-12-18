//! Rust source as tokens, for the item checks in `db_items.rs`. Comments, string and char
//! literals, and lifetimes are blanked first, so `// pub use db::X;` and `&'db str` name no
//! path. Blanking keeps every byte offset, so an item's text can be cut from the blanked code.

pub struct Token<'a> {
    pub text: &'a str,
    pub start: usize,
    pub end: usize,
}

/// `source` with comments, literals, and lifetimes replaced by spaces; newlines are kept.
pub fn blanked(source: &str) -> String {
    let mut out = source.as_bytes().to_vec();
    let mut at = 0;
    while at < source.len() {
        match blank_end(source, at) {
            Some(end) => {
                let span = &mut out[at..end];
                span.iter_mut()
                    .filter(|b| **b != b'\n')
                    .for_each(|b| *b = b' ');
                at = end;
            }
            None => at += source[at..].chars().next().map_or(1, char::len_utf8),
        }
    }
    String::from_utf8(out).expect("only whole characters are blanked")
}

fn blank_end(source: &str, at: usize) -> Option<usize> {
    let rest = &source[at..];
    if rest.starts_with("//") {
        return Some(rest.find('\n').map_or(source.len(), |n| at + n));
    }
    if rest.starts_with("/*") {
        return Some(block_comment_end(source, at));
    }
    match rest.as_bytes()[0] {
        b'"' => Some(string_end(source, at + 1)),
        b'\'' => Some(quote_end(source, at)),
        b'r' if !follows_identifier(source, at) => raw_string_end(source, at),
        _ => None,
    }
}

fn block_comment_end(source: &str, at: usize) -> usize {
    let (mut depth, mut i) = (0usize, at);
    while i < source.len() {
        let rest = &source.as_bytes()[i..];
        depth = match rest {
            [b'/', b'*', ..] => depth + 1,
            [b'*', b'/', ..] => depth - 1,
            _ => {
                i += 1;
                continue;
            }
        };
        i += 2;
        if depth == 0 {
            return i;
        }
    }
    source.len()
}

fn string_end(source: &str, from: usize) -> usize {
    let bytes = source.as_bytes();
    let mut i = from;
    while i < bytes.len() {
        match bytes[i] {
            b'\\' => i += 2,
            b'"' => return i + 1,
            _ => i += 1,
        }
    }
    source.len()
}

/// A char literal (`'a'`, `'\n'`) or a lifetime or label (`'db`), whichever starts at `at`.
fn quote_end(source: &str, at: usize) -> usize {
    let mut chars = source[at + 1..].char_indices();
    match chars.next() {
        Some((_, '\\')) => source[at + 3..]
            .find('\'')
            .map_or(source.len(), |n| at + 4 + n),
        Some((_, c)) if source[at + 1 + c.len_utf8()..].starts_with('\'') => at + 2 + c.len_utf8(),
        _ => at + 1 + identifier_len(&source[at + 1..]),
    }
}

/// `r"…"` or `r#"…"#`; `None` when the `r` starts an identifier such as `r#db` or `run`.
fn raw_string_end(source: &str, at: usize) -> Option<usize> {
    let hashes = source[at + 1..].bytes().take_while(|b| *b == b'#').count();
    let open = at + 1 + hashes;
    if !source[open..].starts_with('"') {
        return None;
    }
    let close = format!("\"{}", "#".repeat(hashes));
    let found = source[open + 1..].find(&close);
    Some(found.map_or(source.len(), |n| open + 1 + n + close.len()))
}

fn follows_identifier(source: &str, at: usize) -> bool {
    let before = source[..at].chars().next_back();
    before.is_some_and(|c| c.is_alphanumeric() || c == '_')
}

/// The tokens of blanked code: identifiers (with any `r#`), `::`, and single other characters.
pub fn tokens(code: &str) -> Vec<Token<'_>> {
    let mut out = Vec::new();
    let mut at = 0;
    while let Some(skip) = code[at..].find(|c: char| !c.is_whitespace()) {
        let start = at + skip;
        let end = token_end(code, start);
        out.push(Token {
            text: &code[start..end],
            start,
            end,
        });
        at = end;
    }
    out
}

fn token_end(code: &str, start: usize) -> usize {
    let rest = &code[start..];
    let raw = usize::from(rest.starts_with("r#")) * 2;
    let word = identifier_len(&rest[raw..]);
    if word > 0 {
        return start + raw + word;
    }
    if rest.starts_with("::") {
        return start + 2;
    }
    start + rest.chars().next().map_or(1, char::len_utf8)
}

fn identifier_len(text: &str) -> usize {
    let word = text.find(|c: char| !(c.is_alphanumeric() || c == '_'));
    word.unwrap_or(text.len())
}
