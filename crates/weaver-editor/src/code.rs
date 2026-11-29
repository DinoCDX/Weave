use crate::fuzzy::rank;

pub const RUST_KEYWORDS: &[&str] = &[
    "as", "async", "await", "break", "const", "continue", "crate", "else", "enum", "extern",
    "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub",
    "ref", "return", "self", "Self", "static", "struct", "super", "trait", "true", "type",
    "unsafe", "use", "where", "while", "dyn",
];

pub const ENGINE_API: &[&str] = &[
    "Script",
    "Runtime",
    "ObjectWorld",
    "ObjectHandle",
    "ObjectId",
    "Transform",
    "Value",
    "Component",
    "Service",
    "register_script",
    "attach_modular",
    "attach",
    "detach_last_named",
    "spawn",
    "spawn_with_id",
    "despawn",
    "rename",
    "reparent",
    "set_transform",
    "insert_component",
    "remove_component",
    "with_component",
    "lookup",
    "children",
    "parent_of",
    "roots",
    "name",
    "transform",
    "on_load",
    "on_update",
    "on_unload",
    "on_enable",
    "on_disable",
    "Context",
    "Time",
    "Input",
    "Scene",
    "Random",
];

pub fn word_before(text: &str, cursor: usize) -> (usize, String) {
    let chars: Vec<char> = text.chars().collect();
    let end = cursor.min(chars.len());
    let mut start = end;
    while start > 0 && is_ident(chars[start - 1]) {
        start -= 1;
    }
    (start, chars[start..end].iter().collect())
}

fn is_ident(ch: char) -> bool {
    ch.is_alphanumeric() || ch == '_'
}

pub fn completions(prefix: &str, project_names: &[String]) -> Vec<String> {
    if prefix.is_empty() {
        return Vec::new();
    }
    let mut candidates: Vec<String> = RUST_KEYWORDS.iter().map(|s| (*s).to_owned()).collect();
    candidates.extend(ENGINE_API.iter().map(|s| (*s).to_owned()));
    candidates.extend(project_names.iter().cloned());
    candidates.sort();
    candidates.dedup();
    rank(prefix, &candidates)
        .into_iter()
        .filter(|(i, _)| candidates[*i] != prefix)
        .take(12)
        .map(|(i, _)| candidates[i].clone())
        .collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenKind {
    Keyword,
    Type,
    Str,
    Comment,
    Number,
    Ident,
    Punct,
    Space,
}

pub fn tokenize_line(
    line: &str,
    mut in_block_comment: bool,
) -> (Vec<(usize, usize, TokenKind)>, bool) {
    let chars: Vec<char> = line.chars().collect();
    let mut tokens = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let start = i;
        if in_block_comment {
            while i < chars.len() {
                if chars[i] == '*' && chars.get(i + 1) == Some(&'/') {
                    i += 2;
                    in_block_comment = false;
                    break;
                }
                i += 1;
            }
            tokens.push((start, i, TokenKind::Comment));
            continue;
        }
        let ch = chars[i];
        if ch.is_whitespace() {
            while i < chars.len() && chars[i].is_whitespace() {
                i += 1;
            }
            tokens.push((start, i, TokenKind::Space));
        } else if ch == '/' && chars.get(i + 1) == Some(&'/') {
            i = chars.len();
            tokens.push((start, i, TokenKind::Comment));
        } else if ch == '/' && chars.get(i + 1) == Some(&'*') {
            i += 2;
            in_block_comment = true;
            tokens.push((start, i, TokenKind::Comment));
        } else if ch == '"' {
            i += 1;
            while i < chars.len() {
                if chars[i] == '\\' {
                    i += 2;
                    continue;
                }
                if chars[i] == '"' {
                    i += 1;
                    break;
                }
                i += 1;
            }
            i = i.min(chars.len());
            tokens.push((start, i, TokenKind::Str));
        } else if ch.is_ascii_digit() {
            while i < chars.len()
                && (chars[i].is_alphanumeric() || chars[i] == '_' || chars[i] == '.')
            {
                i += 1;
            }
            tokens.push((start, i, TokenKind::Number));
        } else if is_ident(ch) {
            while i < chars.len() && is_ident(chars[i]) {
                i += 1;
            }
            let word: String = chars[start..i].iter().collect();
            let kind = if RUST_KEYWORDS.contains(&word.as_str()) {
                TokenKind::Keyword
            } else if word.chars().next().is_some_and(|c| c.is_uppercase()) {
                TokenKind::Type
            } else {
                TokenKind::Ident
            };
            tokens.push((start, i, kind));
        } else {
            i += 1;
            tokens.push((start, i, TokenKind::Punct));
        }
    }
    (tokens, in_block_comment)
}

pub fn script_template(name: &str) -> String {
    format!(
        "use weave_heart::{{Script, Context}};\n\npub struct {name};\n\nimpl Script for {name} {{\n    fn on_update(&mut self, _ctx: &mut Context) {{\n    }}\n}}\n"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_word_before_the_cursor_is_found_at_any_position() {
        assert_eq!(word_before("let door", 8), (4, "door".to_owned()));
        assert_eq!(word_before("let door", 5), (4, "d".to_owned()));
        assert_eq!(word_before("a + b", 5), (4, "b".to_owned()));
        assert_eq!(word_before("(", 1), (1, String::new()));
        assert_eq!(word_before("x", 99), (0, "x".to_owned()));
    }

    #[test]
    fn completions_offer_keywords_api_and_project_names_fuzzily() {
        let project = vec!["DoorController".to_owned(), "Spin".to_owned()];
        let found = completions("doo", &project);
        assert!(found.contains(&"DoorController".to_owned()));
        assert!(!found.contains(&"Spin".to_owned()));
        assert!(completions("", &project).is_empty());
        assert!(completions("ret", &project).contains(&"return".to_owned()));
        assert!(completions("set_tr", &project).contains(&"set_transform".to_owned()));
    }

    #[test]
    fn an_exact_match_is_not_offered_back_as_a_completion() {
        assert!(!completions("fn", &[]).contains(&"fn".to_owned()));
    }

    #[test]
    fn keywords_strings_comments_and_types_are_classified() {
        let (tokens, _) = tokenize_line("let name = \"door\"; // note", false);
        let kinds: Vec<TokenKind> = tokens
            .iter()
            .filter(|t| t.2 != TokenKind::Space)
            .map(|t| t.2)
            .collect();
        assert_eq!(kinds[0], TokenKind::Keyword);
        assert!(kinds.contains(&TokenKind::Str));
        assert!(kinds.last() == Some(&TokenKind::Comment));
        let (types, _) = tokenize_line("Transform", false);
        assert_eq!(types[0].2, TokenKind::Type);
    }

    #[test]
    fn a_block_comment_carries_over_to_the_next_line() {
        let (first, open) = tokenize_line("x /* start", false);
        assert!(open);
        assert_eq!(first.last().map(|t| t.2), Some(TokenKind::Comment));
        let (second, still_open) = tokenize_line("middle", open);
        assert!(still_open);
        assert_eq!(second[0].2, TokenKind::Comment);
        let (third, closed) = tokenize_line("end */ let", still_open);
        assert!(!closed);
        assert!(third.iter().any(|t| t.2 == TokenKind::Keyword));
    }

    #[test]
    fn the_script_template_names_the_type_and_implements_the_trait() {
        let text = script_template("Door");
        assert!(text.contains("pub struct Door;"));
        assert!(text.contains("impl Script for Door"));
    }
}
