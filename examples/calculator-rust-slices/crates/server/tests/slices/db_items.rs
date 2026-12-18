//! The items of one source file that make a feature's private `app::db` visible outside
//! `app`: a `use` or `type` whose path reaches `app::db`, or a `mod db`, with a visibility
//! that reaches past `app`. Inline `mod` blocks are followed, so `mod inner { pub use
//! super::db::X; }` in the app root counts like a separate file would.

use super::code::{Token, blanked, tokens};

enum Visibility {
    Private,
    Public,
    Restricted(Vec<String>),
}

/// `module` is where the file sits: `[]` for `lib.rs`, `["app"]` for the app root,
/// `["app", "service"]` for `app/service.rs`.
pub fn db_items(source: &str, module: &[&str]) -> Vec<String> {
    let code = blanked(source);
    let tokens = tokens(&code);
    let mut walk = Walk {
        code: &code,
        tokens: &tokens,
        base: module.iter().map(|part| (*part).to_owned()).collect(),
        frames: Vec::new(),
        found: Vec::new(),
    };
    let mut at = 0;
    while at < tokens.len() {
        at = walk.step(at);
    }
    walk.found
}

struct Walk<'a> {
    code: &'a str,
    tokens: &'a [Token<'a>],
    base: Vec<String>,
    /// One per open brace: the inline module it opens, or `None` for any other block.
    frames: Vec<Option<String>>,
    found: Vec<String>,
}

impl Walk<'_> {
    fn step(&mut self, at: usize) -> usize {
        match self.text(at) {
            "{" => self.frames.push(None),
            "}" => {
                self.frames.pop();
            }
            _ if self.starts_item(at) => return self.item(at),
            _ => {}
        }
        at + 1
    }

    fn text(&self, at: usize) -> &str {
        self.tokens.get(at).map_or("", |token| token.text)
    }

    /// Module level only: an item inside a `fn` or `impl` block is not reachable by path.
    fn starts_item(&self, at: usize) -> bool {
        let boundary = at == 0 || matches!(self.text(at - 1), ";" | "{" | "}" | "]");
        boundary && self.frames.iter().all(Option::is_some)
    }

    fn module(&self) -> Vec<String> {
        let inline = self.frames.iter().flatten().cloned();
        self.base.iter().cloned().chain(inline).collect()
    }

    fn item(&mut self, at: usize) -> usize {
        let (visibility, keyword) = visibility(self.tokens, at);
        match self.text(keyword) {
            "use" | "type" => self.path_item(at, keyword, &visibility),
            "mod" => self.module_item(at, keyword, &visibility),
            _ => at + 1,
        }
    }

    /// `use` reaches `app::db` itself; `type` must name something inside it, since a lone
    /// `db` in a type is a parameter name such as `fn(db: u8)`.
    fn path_item(&mut self, at: usize, keyword: usize, visibility: &Visibility) -> usize {
        let end = (keyword..self.tokens.len()).find(|&i| self.text(i) == ";");
        let end = end.unwrap_or(self.tokens.len() - 1);
        let words: Vec<&str> = (keyword + 1..end).map(|i| self.text(i)).collect();
        let (paths, shortest) = match self.text(keyword) {
            "use" => (use_paths(&words), 2),
            _ => (type_paths(&words), 3),
        };
        let module = self.module();
        let resolved = paths.iter().filter_map(|path| item_path(path, &module));
        let reaches_db = resolved
            .filter(|path| path.len() >= shortest)
            .any(|path| path[..2] == ["app", "db"]);
        if reaches_db && outside_app(visibility, &module) {
            self.report(at, end);
        }
        end + 1
    }

    /// In the app root any `pub` on `mod db` reports; below it, a visibility past `app`.
    fn module_item(&mut self, at: usize, keyword: usize, visibility: &Visibility) -> usize {
        let name = self.text(keyword + 1).trim_start_matches("r#").to_owned();
        let module = self.module();
        let shown = match visibility {
            Visibility::Private => false,
            _ if module == ["app"] => true,
            _ => outside_app(visibility, &module),
        };
        if name == "db" && shown {
            let semicolon = self.text(keyword + 2) == ";";
            self.report(at, keyword + 1 + usize::from(semicolon));
        }
        if self.text(keyword + 2) == "{" {
            self.frames.push(Some(name));
        }
        keyword + 3
    }

    fn report(&mut self, first: usize, last: usize) {
        let text = &self.code[self.tokens[first].start..self.tokens[last].end];
        let words: Vec<&str> = text.split_whitespace().collect();
        self.found.push(words.join(" "));
    }
}

fn visibility(tokens: &[Token<'_>], at: usize) -> (Visibility, usize) {
    let text = |i: usize| tokens.get(i).map_or("", |token| token.text);
    if text(at) != "pub" {
        return (Visibility::Private, at);
    }
    if text(at + 1) != "(" {
        return (Visibility::Public, at + 1);
    }
    let close = (at + 2..tokens.len()).find(|&i| text(i) == ")");
    let close = close.unwrap_or(tokens.len());
    let inside = (at + 2..close)
        .map(text)
        .filter(|word| *word != "::" && *word != "in");
    (
        Visibility::Restricted(inside.map(str::to_owned).collect()),
        close + 1,
    )
}

/// True when the item can be named from outside `app`, the only place `db` may be seen.
fn outside_app(visibility: &Visibility, module: &[String]) -> bool {
    let scope = match visibility {
        Visibility::Private => Some(module.to_vec()),
        Visibility::Public => None,
        Visibility::Restricted(path) => resolve(path, module),
    };
    scope.is_none_or(|scope| scope.first().is_none_or(|first| first != "app"))
}

/// The crate-absolute path that `path` names from `module`; `None` for `::name`, another
/// crate's root.
pub fn resolve(path: &[String], module: &[String]) -> Option<Vec<String>> {
    let (first, rest) = path.split_first()?;
    let (mut scope, rest) = match first.as_str() {
        "" => return None,
        "crate" => (Vec::new(), rest),
        "self" => (module.to_vec(), rest),
        _ => (module.to_vec(), path),
    };
    for segment in rest {
        match segment.as_str() {
            "super" => {
                scope.pop();
            }
            "self" => {}
            _ => scope.push(segment.clone()),
        }
    }
    Some(scope)
}

/// [`resolve`] for a path an item names. In a module under `app` a first segment `db` is
/// `app::db`, as `use super::db;` makes it, so a child `mod db` of an `app` file counts too.
fn item_path(path: &[String], module: &[String]) -> Option<Vec<String>> {
    let under_app = module.first().is_some_and(|top| top == "app");
    match path.split_first() {
        Some((first, rest)) if under_app && first == "db" => {
            let db = ["app", "db"].map(String::from);
            Some(db.into_iter().chain(rest.iter().cloned()).collect())
        }
        _ => resolve(path, module),
    }
}

/// Each full path of a use tree: `db::{self, Store as S}` gives `db::self` and `db::Store`.
pub fn use_paths(words: &[&str]) -> Vec<Vec<String>> {
    let mut paths = Vec::new();
    use_tree(words, 0, Vec::new(), &mut paths);
    paths
}

fn use_tree(
    words: &[&str],
    mut at: usize,
    mut path: Vec<String>,
    out: &mut Vec<Vec<String>>,
) -> usize {
    while let Some(&word) = words.get(at) {
        match word {
            "{" => return use_list(words, at + 1, &path, out),
            "," | "}" => break,
            "as" => at += 1,
            "::" if path.is_empty() => path.push(String::new()),
            "::" => {}
            _ => path.push(word.trim_start_matches("r#").to_owned()),
        }
        at += 1;
    }
    out.push(path);
    at
}

fn use_list(words: &[&str], mut at: usize, prefix: &[String], out: &mut Vec<Vec<String>>) -> usize {
    while let Some(&word) = words.get(at) {
        match word {
            "}" => return at + 1,
            "," => at += 1,
            _ => at = use_tree(words, at, prefix.to_vec(), out),
        }
    }
    at
}

/// The paths in a `type` alias's right-hand side: `Vec<db::Row>` gives `Vec` and `db::Row`.
pub fn type_paths(words: &[&str]) -> Vec<Vec<String>> {
    let after_eq = words.iter().skip_while(|word| **word != "=").skip(1);
    let mut paths: Vec<Vec<String>> = Vec::new();
    let mut previous = "";
    for &word in after_eq {
        let joined = previous == "::";
        match (word, paths.last_mut()) {
            ("::", _) if !is_identifier(previous) => paths.push(vec![String::new()]),
            (name, Some(last)) if joined && is_identifier(name) => {
                last.push(name.trim_start_matches("r#").to_owned());
            }
            (name, _) if is_identifier(name) => {
                paths.push(vec![name.trim_start_matches("r#").to_owned()])
            }
            _ => {}
        }
        previous = word;
    }
    paths
}

fn is_identifier(word: &str) -> bool {
    let name = word.trim_start_matches("r#");
    name.starts_with(|c: char| c.is_alphabetic() || c == '_')
}
