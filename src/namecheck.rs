//! The private list of confidential terms and the search for them as whole words (R-NAMES-1,
//! R-NAMES-2, D69; design.md §27).
//!
//! The list is one file outside every repository. A term is found on a line when words of the
//! line, taken one after the other and joined without separators, give the term without
//! separators; a longer word that only starts with the term is not a find.

use crate::error::{Code, Error, Result};
use std::path::{Path, PathBuf};

/// The environment variable that names the list of terms.
pub const ENV_FILE: &str = "DOSSIER_NAMES_FILE";

/// A term of the list and the places it is allowed in.
pub struct Term {
    /// The term as the list writes it.
    pub text: String,
    /// The globs of the paths the term is allowed in.
    pub allow: Vec<String>,
}

/// The value of an environment variable when it is set and not empty.
fn env_path(name: &str) -> Option<PathBuf> {
    std::env::var_os(name)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
}

/// Where the list is (R-NAMES-1): ENV_FILE when set and not empty, else the `dossier/names.txt`
/// of the configuration folder; None when no folder is known.
pub fn list_path() -> Option<PathBuf> {
    if let Some(path) = env_path(ENV_FILE) {
        return Some(path);
    }
    let folder = if cfg!(windows) {
        env_path("APPDATA")?
    } else if let Some(config) = env_path("XDG_CONFIG_HOME") {
        config
    } else {
        env_path("HOME")?.join(".config")
    };
    Some(folder.join("dossier").join("names.txt"))
}

/// The terms of the file; Ok(None) when the file does not exist.
///
/// Lines are trimmed; empty lines and lines that start with `#` are skipped. A line may be
/// `term | allow: <glob>, <glob>`; a line with an empty term is skipped.
pub fn load(path: &Path) -> Result<Option<Vec<Term>>> {
    let bytes = match std::fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => {
            return Err(Error::new(Code::Io, format!("{}: {error}", path.display())));
        }
    };
    let text = String::from_utf8_lossy(&bytes);
    let mut terms = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        // The trimmed line has no space before a leading `|`: its term is empty.
        if line.starts_with("| ") {
            continue;
        }
        let (term, allow) = match line.split_once(" | ") {
            Some((term, rest)) => (term.trim(), allowed(rest)),
            None => (line, Vec::new()),
        };
        if term.is_empty() {
            continue;
        }
        terms.push(Term {
            text: term.to_string(),
            allow,
        });
    }
    Ok(Some(terms))
}

/// The globs of the part after ` | `: the text after `allow:` split at commas.
fn allowed(rest: &str) -> Vec<String> {
    let Some(globs) = rest.trim().strip_prefix("allow:") else {
        return Vec::new();
    };
    globs
        .split(',')
        .map(str::trim)
        .filter(|glob| !glob.is_empty())
        .map(str::to_string)
        .collect()
}

/// The words of a text: its runs of letters and digits, in lower case.
fn words(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_lowercase)
        .collect()
}

/// Whether the words of `line` give `joined` when taken one after the other from some word.
fn line_has(line: &[String], joined: &str) -> bool {
    (0..line.len()).any(|start| {
        let mut so_far = String::new();
        for word in &line[start..] {
            so_far.push_str(word);
            if so_far == joined {
                return true;
            }
            if so_far.len() > joined.len() || !joined.starts_with(&so_far) {
                return false;
            }
        }
        false
    })
}

/// Each term found in `text`, the text of file `path` (written with `/`), with its 1-based line:
/// whole words as R-NAMES-2 says, not for a path the term is allowed for.
pub fn find(terms: &[Term], path: &str, text: &str) -> Vec<(String, usize)> {
    let searched: Vec<(&Term, String)> = terms
        .iter()
        .filter(|term| !term.allow.iter().any(|glob| glob_matches(glob, path)))
        .map(|term| (term, words(&term.text).concat()))
        .filter(|(_, joined)| !joined.is_empty())
        .collect();
    let mut found = Vec::new();
    if searched.is_empty() {
        return found;
    }
    for (index, line) in text.lines().enumerate() {
        let line_words = words(line);
        for (term, joined) in &searched {
            if line_has(&line_words, joined) {
                found.push((term.text.clone(), index + 1));
            }
        }
    }
    found
}

/// Whether the whole `path` matches `glob`: `*` is any run of characters except `/`, `**` is
/// any run of characters, `?` is one character except `/`, everything else is literal.
fn glob_matches(glob: &str, path: &str) -> bool {
    let glob: Vec<char> = glob.chars().collect();
    let path: Vec<char> = path.chars().collect();
    matches_from(&glob, &path)
}

/// `glob_matches` on characters: the rest of the glob against the rest of the path.
fn matches_from(glob: &[char], path: &[char]) -> bool {
    match glob.split_first() {
        None => path.is_empty(),
        Some(('*', rest)) => {
            let (any, rest) = match rest.split_first() {
                Some(('*', after)) => (true, after),
                _ => (false, rest),
            };
            (0..=path.len()).any(|taken| {
                (any || !path[..taken].contains(&'/')) && matches_from(rest, &path[taken..])
            })
        }
        Some(('?', rest)) => match path.split_first() {
            Some((c, tail)) => *c != '/' && matches_from(rest, tail),
            None => false,
        },
        Some((c, rest)) => match path.split_first() {
            Some((p, tail)) => p == c && matches_from(rest, tail),
            None => false,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn term(text: &str, allow: &[&str]) -> Term {
        Term {
            text: text.to_string(),
            allow: allow.iter().map(|g| g.to_string()).collect(),
        }
    }

    fn hits(terms: &[Term], text: &str) -> Vec<(String, usize)> {
        find(terms, "src/a.rs", text)
    }

    #[test]
    fn every_spelling_of_a_term_is_found() {
        let terms = [term("Zebracorp", &[])];
        for text in [
            "zebra-corp",
            "Zebra Corp",
            "ZEBRA_CORP",
            "zebracorp",
            "see Zebra Corp, please",
        ] {
            assert_eq!(
                hits(&terms, text),
                vec![("Zebracorp".to_string(), 1)],
                "{text}"
            );
        }
        assert!(hits(&terms, "zebracorporation").is_empty());
        assert!(hits(&terms, "zebra corporation").is_empty());
        assert!(hits(&terms, "azebracorp").is_empty());
    }

    #[test]
    fn a_term_of_two_words_is_found_with_or_without_separator() {
        let terms = [term("Blue River", &[])];
        assert_eq!(hits(&terms, "blue-river").len(), 1);
        assert_eq!(hits(&terms, "BlueRiver").len(), 1);
        assert!(hits(&terms, "blue rivers").is_empty());
    }

    #[test]
    fn a_term_found_twice_on_a_line_counts_once_and_lines_are_numbered() {
        let terms = [term("Zebracorp", &[])];
        assert_eq!(
            hits(&terms, "zebracorp and Zebra Corp"),
            vec![("Zebracorp".to_string(), 1)]
        );
        assert_eq!(
            hits(&terms, "zebracorp\nnothing\nZebra-Corp"),
            vec![("Zebracorp".to_string(), 1), ("Zebracorp".to_string(), 3)]
        );
    }

    #[test]
    fn terms_on_one_line_come_in_the_order_of_the_list() {
        let terms = [term("Blue River", &[]), term("Zebracorp", &[])];
        let found = hits(&terms, "zebracorp met blue river");
        assert_eq!(
            found,
            vec![("Blue River".to_string(), 1), ("Zebracorp".to_string(), 1)]
        );
    }

    #[test]
    fn an_allowed_path_suppresses_the_find() {
        let terms = [term(
            "Zebracorp",
            &["docs/**", "LICENSE", "*.md", "src/?.rs"],
        )];
        for path in ["docs/a/b.txt", "LICENSE", "README.md", "src/a.rs"] {
            assert!(find(&terms, path, "zebracorp").is_empty(), "{path}");
        }
        for path in ["src/ab.rs", "docs", "a/README.md", "license", "src/lib.rs"] {
            assert_eq!(find(&terms, path, "zebracorp").len(), 1, "{path}");
        }
    }

    #[test]
    fn a_term_without_a_word_is_skipped() {
        let terms = [term("--", &[])];
        assert!(hits(&terms, "-- and --").is_empty());
    }

    #[test]
    fn load_reads_terms_and_skips_comments_and_empty_lines() {
        let dir = tempfile::tempdir().expect("temp dir");
        let file = dir.path().join("names.txt");
        std::fs::write(
            &file,
            "# the list\n\n  Zebracorp | allow: LICENSE, docs/**  \nBlue River\n | allow: x\n",
        )
        .expect("write");
        let terms = load(&file).expect("load").expect("some");
        assert_eq!(terms.len(), 2);
        assert_eq!(terms[0].text, "Zebracorp");
        assert_eq!(terms[0].allow, vec!["LICENSE", "docs/**"]);
        assert_eq!(terms[1].text, "Blue River");
        assert!(terms[1].allow.is_empty());
        assert!(
            load(&dir.path().join("missing.txt"))
                .expect("load")
                .is_none()
        );
    }

    #[test]
    fn list_path_follows_the_environment_variable_first() {
        let _guard = crate::ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let before = std::env::var_os(ENV_FILE);
        // SAFETY: ENV_LOCK is held, so no other test reads or changes the environment meanwhile.
        unsafe { std::env::set_var(ENV_FILE, "somewhere/else.txt") };
        let set = list_path();
        // SAFETY: ENV_LOCK is still held.
        unsafe { std::env::set_var(ENV_FILE, "") };
        let empty = list_path();
        // SAFETY: ENV_LOCK is still held.
        unsafe {
            match before {
                Some(value) => std::env::set_var(ENV_FILE, value),
                None => std::env::remove_var(ENV_FILE),
            }
        }
        assert_eq!(set, Some(PathBuf::from("somewhere/else.txt")));
        if let Some(path) = empty {
            assert!(path.ends_with("dossier/names.txt"));
        }
    }
}
