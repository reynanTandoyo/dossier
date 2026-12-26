//! The simple commands of a shell command text (docs/design.md section 14, R-AGENT-5): what the
//! shell runs, without the text that only looks like a command. The body of a heredoc and a comment
//! are left out; a quoted text and a here-string are one word of the command they belong to. This
//! is a reader for finding a program and its arguments, not a shell: variables, aliases and command
//! names made by the text itself are not worked out.

/// The shell a command text is written for.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Shell {
    /// Bash and the shells like it.
    Posix,
    /// PowerShell, with the backtick as its escape character and here-strings.
    PowerShell,
}

/// The simple commands that the shell runs for this command text, each as its words without quotes.
/// Never fails: an open quote or heredoc ends with the text.
pub fn commands(text: &str, shell: Shell) -> Vec<Vec<String>> {
    let mut reader = Reader {
        chars: text.chars().collect(),
        at: 0,
        shell,
        word: None,
        words: Vec::new(),
        commands: Vec::new(),
        heredocs: Vec::new(),
    };
    reader.read();
    reader.commands
}

/// A heredoc whose body begins after the current line.
struct Heredoc {
    /// The line that ends the body.
    end: String,
    /// `<<-`: the ending line may have tabs in front.
    tabs: bool,
    /// It was opened inside double quotes, where `<<` may also be plain text: then a body without
    /// its ending line is no body.
    quoted: bool,
}

struct Reader {
    chars: Vec<char>,
    at: usize,
    shell: Shell,
    /// The word being read; None between two words. An empty quoted text is a word too.
    word: Option<String>,
    words: Vec<String>,
    commands: Vec<Vec<String>>,
    heredocs: Vec<Heredoc>,
}

impl Reader {
    fn peek(&self, ahead: usize) -> Option<char> {
        self.chars.get(self.at + ahead).copied()
    }

    fn push(&mut self, c: char) {
        self.word.get_or_insert_default().push(c);
    }

    fn end_word(&mut self) {
        if let Some(word) = self.word.take() {
            self.words.push(word);
        }
    }

    fn end_command(&mut self) {
        self.end_word();
        if !self.words.is_empty() {
            self.commands.push(std::mem::take(&mut self.words));
        }
    }

    /// The character that takes the special meaning from the next one.
    fn escape(&self) -> char {
        match self.shell {
            Shell::Posix => '\\',
            Shell::PowerShell => '`',
        }
    }

    /// Reads an escape at the current place: before a quote, another escape character or, outside
    /// quotes, a space the character itself, before a line break nothing (the line goes on). False
    /// when the character here is no such escape; a backslash of a Windows path stays as it is.
    fn escaped(&mut self, in_quotes: bool) -> bool {
        if self.peek(0) != Some(self.escape()) {
            return false;
        }
        match self.peek(1) {
            Some(c)
                if matches!(c, '"' | '\'') || c == self.escape() || (c == ' ' && !in_quotes) =>
            {
                self.push(c);
                self.at += 2;
                true
            }
            Some('\n') => {
                self.at += 2;
                true
            }
            Some('\r') if self.peek(2) == Some('\n') => {
                self.at += 3;
                true
            }
            _ => false,
        }
    }

    fn read(&mut self) {
        while let Some(c) = self.peek(0) {
            if self.escaped(false) {
                continue;
            }
            match c {
                '\n' => {
                    self.end_command();
                    self.at += 1;
                    self.skip_bodies();
                }
                '@' if self.shell == Shell::PowerShell && self.here_string() => {}
                '\'' => self.single_quoted(),
                '"' => self.double_quoted(),
                '#' if self.word.is_none() => self.comment(),
                '<' if self.heredoc(false) => {}
                '&' if self.peek(1) == Some('>') || self.after_redirect() => {
                    self.push(c);
                    self.at += 1;
                }
                ';' | '|' | '&' | '(' | ')' => {
                    self.end_command();
                    self.at += 1;
                }
                '{' | '}' if self.stands_alone() => {
                    self.end_command();
                    self.at += 1;
                }
                c if c.is_whitespace() => {
                    self.end_word();
                    self.at += 1;
                }
                c => {
                    self.push(c);
                    self.at += 1;
                }
            }
        }
        self.end_command();
    }

    /// Whether the character here follows a `>`, as the `&` of `2>&1` does.
    fn after_redirect(&self) -> bool {
        self.word.as_ref().is_some_and(|word| word.ends_with('>'))
    }

    /// Whether the brace here is a word of its own, as in `{ todo claim T-001; }`.
    fn stands_alone(&self) -> bool {
        self.word.is_none()
            && self
                .peek(1)
                .is_none_or(|c| c.is_whitespace() || matches!(c, ';' | '|' | '&' | ')'))
    }

    fn comment(&mut self) {
        while self.peek(0).is_some_and(|c| c != '\n') {
            self.at += 1;
        }
    }

    fn single_quoted(&mut self) {
        self.at += 1;
        self.word.get_or_insert_default();
        while let Some(c) = self.peek(0) {
            self.at += 1;
            if c == '\'' {
                return;
            }
            self.push(c);
        }
    }

    /// A double-quoted text. A heredoc inside it, as in `-m "$(cat <<'EOF' …)"`, is left out, as
    /// its body may hold quotes.
    fn double_quoted(&mut self) {
        self.at += 1;
        self.word.get_or_insert_default();
        while let Some(c) = self.peek(0) {
            if self.escaped(true) || (c == '<' && self.heredoc(true)) {
                continue;
            }
            self.at += 1;
            if c == '"' {
                return;
            }
            self.push(c);
            if c == '\n' {
                self.skip_bodies();
            }
        }
    }

    /// Reads `<<WORD`, `<<-WORD`, `<<'WORD'` or `<<"WORD"` at the current place and keeps it until
    /// the end of the line. `<<<` opens none and is read as part of a word. False when there is
    /// nothing to read here: a shift such as `1<<2`, PowerShell.
    fn heredoc(&mut self, quoted: bool) -> bool {
        if self.shell != Shell::Posix || self.peek(0) != Some('<') || self.peek(1) != Some('<') {
            return false;
        }
        if self.peek(2) == Some('<') {
            "<<<".chars().for_each(|c| self.push(c));
            self.at += 3;
            return true;
        }
        let mut next = 2;
        let tabs = self.peek(next) == Some('-');
        if tabs {
            next += 1;
        }
        while matches!(self.peek(next), Some(' ' | '\t')) {
            next += 1;
        }
        let quote = self.peek(next).filter(|c| matches!(c, '\'' | '"'));
        if quote.is_some() {
            next += 1;
        }
        let mut end = String::new();
        while let Some(c) = self.peek(next) {
            let part = match quote {
                Some(quote) => c != quote && c != '\n',
                None => c.is_alphanumeric() || matches!(c, '_' | '-' | '.'),
            };
            if !part {
                break;
            }
            end.push(c);
            next += 1;
        }
        if quote.is_some() {
            if self.peek(next) != quote {
                return false;
            }
            next += 1;
        } else if end.starts_with(|c: char| !c.is_alphabetic() && c != '_') {
            return false;
        }
        if end.is_empty() {
            return false;
        }
        self.heredocs.push(Heredoc { end, tabs, quoted });
        self.at += next;
        true
    }

    /// Goes past the bodies of the heredocs of the line that has just ended.
    fn skip_bodies(&mut self) {
        for heredoc in std::mem::take(&mut self.heredocs) {
            let start = self.at;
            let mut closed = false;
            while !closed && self.at < self.chars.len() {
                let line = self.line();
                let line = if heredoc.tabs {
                    line.trim_start_matches('\t')
                } else {
                    line.as_str()
                };
                closed = line == heredoc.end;
            }
            if !closed && heredoc.quoted {
                self.at = start;
            }
        }
    }

    /// The text up to the end of the line, without its line break; the reader goes past it.
    fn line(&mut self) -> String {
        let mut line = String::new();
        while let Some(c) = self.peek(0) {
            self.at += 1;
            if c == '\n' {
                break;
            }
            line.push(c);
        }
        if line.ends_with('\r') {
            line.pop();
        }
        line
    }

    /// Reads a PowerShell here-string, `@'` or `@"` at the end of a line up to a line that starts
    /// with `'@` or `"@`, as one word. False when there is none here.
    fn here_string(&mut self) -> bool {
        let Some(quote) = self.peek(1).filter(|c| matches!(c, '\'' | '"')) else {
            return false;
        };
        let body = match (self.peek(2), self.peek(3)) {
            (Some('\n'), _) => 3,
            (Some('\r'), Some('\n')) => 4,
            _ => return false,
        };
        self.at += body;
        self.word.get_or_insert_default();
        while self.at < self.chars.len() {
            if self.peek(0) == Some(quote) && self.peek(1) == Some('@') {
                self.at += 2;
                return true;
            }
            for c in self.line().chars() {
                self.push(c);
            }
            self.push('\n');
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn posix(text: &str) -> Vec<Vec<String>> {
        commands(text, Shell::Posix)
    }

    fn powershell(text: &str) -> Vec<Vec<String>> {
        commands(text, Shell::PowerShell)
    }

    /// The first word of each command.
    fn programs(found: &[Vec<String>]) -> Vec<&str> {
        found.iter().map(|words| words[0].as_str()).collect()
    }

    #[test]
    fn commands_are_cut_at_each_separator() {
        assert_eq!(
            posix("a 1 && b || c; d | e & f\ng"),
            [
                vec!["a", "1"],
                vec!["b"],
                vec!["c"],
                vec!["d"],
                vec!["e"],
                vec!["f"],
                vec!["g"]
            ]
        );
        assert_eq!(programs(&posix("(cd x && todo claim T-1)")), ["cd", "todo"]);
        assert_eq!(programs(&posix("{ cd x; todo y; }")), ["cd", "todo"]);
        assert_eq!(
            posix("id=$(todo next --claim)"),
            [vec!["id=$"], vec!["todo", "next", "--claim"]]
        );
    }

    #[test]
    fn a_redirect_with_an_ampersand_is_no_separator() {
        assert_eq!(posix("a 2>&1 b"), [["a", "2>&1", "b"]]);
        assert_eq!(posix("a &>log"), [["a", "&>log"]]);
    }

    #[test]
    fn quotes_group_a_word_and_hide_separators_and_line_breaks() {
        assert_eq!(
            posix("echo \"x\ntodo claim T-1; y\" 'a && b'"),
            [["echo", "x\ntodo claim T-1; y", "a && b"]]
        );
        assert_eq!(posix("a \"\" b"), [["a", "", "b"]]);
        assert_eq!(posix("a --x=\"1 2\"3"), [["a", "--x=1 23"]]);
        assert_eq!(posix("a \"one \\\" two\""), [["a", "one \" two"]]);
        assert_eq!(posix("a \"C:\\\\\" b"), [["a", "C:\\", "b"]]);
        assert_eq!(posix("a don\\'t; b"), [vec!["a", "don't"], vec!["b"]]);
        assert_eq!(powershell("a \"C:\\\" b"), [["a", "C:\\", "b"]]);
        assert_eq!(powershell("a \"one `\" two\""), [["a", "one \" two"]]);
    }

    #[test]
    fn a_windows_path_keeps_its_backslashes() {
        for shell in [Shell::Posix, Shell::PowerShell] {
            assert_eq!(
                commands("C:\\bin\\todo.exe done T-1", shell),
                [["C:\\bin\\todo.exe", "done", "T-1"]]
            );
        }
    }

    #[test]
    fn a_line_goes_on_after_an_escaped_line_break() {
        assert_eq!(posix("todo claim \\\n T-1"), [["todo", "claim", "T-1"]]);
        assert_eq!(posix("todo claim \\\r\n T-1"), [["todo", "claim", "T-1"]]);
        assert_eq!(
            powershell("todo claim `\r\n T-1"),
            [["todo", "claim", "T-1"]]
        );
    }

    #[test]
    fn a_comment_goes_to_the_end_of_its_line() {
        assert_eq!(
            posix("a # todo claim T-1; x\nb c#d"),
            [vec!["a"], vec!["b", "c#d"]]
        );
    }

    #[test]
    fn the_body_of_a_heredoc_is_no_command() {
        for start in ["<<EOF", "<< EOF", "<<'EOF'", "<<\"EOF\""] {
            let text = format!("cat > a.md {start}\nit's\ntodo claim T-1\nEOF\ngh issue");
            assert_eq!(programs(&posix(&text)), ["cat", "gh"], "{start}");
            let text = text.replace('\n', "\r\n");
            assert_eq!(programs(&posix(&text)), ["cat", "gh"], "{start} CRLF");
        }
        assert_eq!(
            programs(&posix("a <<-END | b\n\ttodo x\n\tEND\nc")),
            ["a", "b", "c"]
        );
        assert_eq!(
            programs(&posix("a <<X <<Y\ntodo x\nX\ntodo y\nY\nb")),
            ["a", "b"]
        );
        assert_eq!(programs(&posix("a <<EOF\ntodo x\n EOF\ntodo y")), ["a"]);
    }

    #[test]
    fn a_heredoc_inside_double_quotes_may_hold_quotes() {
        let text =
            "git commit -m \"$(cat <<'EOF'\nsay \"x\ntodo claim T-1\nEOF\n)\" && todo done T-2";
        let found = posix(text);
        assert_eq!(programs(&found), ["git", "todo"]);
        assert_eq!(found[1], ["todo", "done", "T-2"]);
        assert_eq!(
            programs(&posix("echo \"write <<EOF\nhere\"\nb")),
            ["echo", "b"]
        );
    }

    #[test]
    fn a_here_word_and_a_shift_open_no_heredoc() {
        assert_eq!(programs(&posix("a <<<EOF\nb")), ["a", "b"]);
        assert_eq!(programs(&posix("echo $((1<<2))\nb")).last(), Some(&"b"));
        assert_eq!(programs(&powershell("a <<EOF\nb")), ["a", "b"]);
    }

    #[test]
    fn a_here_string_is_one_word() {
        for quote in ['\'', '"'] {
            let text = format!(
                "git commit -m @{quote}\nit's \"x\ntodo claim T-1\n{quote}@\ntodo done T-2"
            );
            let found = powershell(&text);
            assert_eq!(programs(&found), ["git", "todo"], "{quote}");
            assert_eq!(found[0].len(), 4, "{quote}");
            let found = powershell(&text.replace('\n', "\r\n"));
            assert_eq!(programs(&found), ["git", "todo"], "{quote} CRLF");
        }
    }

    #[test]
    fn open_quotes_non_ascii_text_and_an_empty_text_are_read() {
        assert!(posix("").is_empty());
        assert!(posix(" \n ; ").is_empty());
        assert_eq!(posix("a \"offen ä\nb"), [["a", "offen ä\nb"]]);
        assert_eq!(posix("a 'offen"), [["a", "offen"]]);
        assert_eq!(powershell("a @'\noffen"), [["a", "offen\n"]]);
        assert_eq!(posix("cd Projekt\\ Ä"), [["cd", "Projekt Ä"]]);
        assert_eq!(posix("größe \"Ä b\""), [["größe", "Ä b"]]);
    }
}
