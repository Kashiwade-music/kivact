//! Role: Small tokenizers for the languages of the catalog's code samples.
//!
//! They read just enough of TypeScript with JSX, shell, JSON, CSS and Python to
//! color a sample. An application would bring its own highlighter.

use kivact::ui::SyntaxKind;
use std::ops::Range;

type Tokens = Vec<(Range<usize>, SyntaxKind)>;

/// A position in a source and the tokens read so far.
struct Reader<'a> {
    source: &'a str,
    at: usize,
    tokens: Tokens,
}

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_' || c == '$'
}

impl<'a> Reader<'a> {
    fn new(source: &'a str) -> Self {
        Self {
            source,
            at: 0,
            tokens: Vec::new(),
        }
    }

    fn rest(&self) -> &'a str {
        &self.source[self.at..]
    }

    fn peek(&self) -> Option<char> {
        self.rest().chars().next()
    }

    /// The first character after the white space ahead.
    fn next_visible(&self) -> Option<char> {
        self.rest().trim_start().chars().next()
    }

    /// Take `length` bytes as a token of `kind`.
    fn take(&mut self, length: usize, kind: SyntaxKind) {
        self.tokens.push((self.at..self.at + length, kind));
        self.at += length;
    }

    /// The length of the run ahead that `accepts`.
    fn run(&self, accepts: impl Fn(char) -> bool) -> usize {
        self.rest()
            .find(|c| !accepts(c))
            .unwrap_or(self.rest().len())
    }

    fn skip_space(&mut self) {
        self.at += self.run(char::is_whitespace);
    }

    /// The length of the quoted string ahead.
    fn quoted(&self, quote: char) -> usize {
        self.rest()[1..]
            .find(quote)
            .map_or(self.rest().len(), |end| end + 2)
    }
}

const SCRIPT_KEYWORDS: &[&str] = &[
    "import",
    "from",
    "as",
    "export",
    "default",
    "async",
    "await",
    "function",
    "const",
    "let",
    "return",
    "new",
    "if",
    "else",
    "for",
    "of",
    "in",
    "typeof",
    "type",
    "interface",
];
const SCRIPT_CONSTANTS: &[&str] = &["null", "undefined", "true", "false"];

/// What the names ahead declare.
#[derive(Clone, Copy, PartialEq)]
enum Names {
    /// Nothing: they are used.
    Used,
    /// Variables, after `const`.
    Declared,
    /// Parameters.
    Parameters,
}

/// Tokens of TypeScript with JSX.
pub(crate) fn script(source: &str) -> Tokens {
    let mut reader = Reader::new(source);
    while reader.at < source.len() {
        reader.script(Names::Used, None);
        // A closing bracket without its opening one: read on after it.
        if reader.at < source.len() {
            reader.take(1, SyntaxKind::Punctuation);
        }
    }
    reader.tokens
}

impl<'a> Reader<'a> {
    /// Read script up to `end` (a closing bracket, not taken) or any stray one.
    fn script(&mut self, mut names: Names, end: Option<char>) {
        let mut conditional = false;
        let mut after_function = false;
        loop {
            self.skip_space();
            let Some(c) = self.peek() else { return };
            if Some(c) == end || matches!(c, ')' | ']' | '}') {
                return;
            }
            match c {
                '"' | '\'' | '`' => self.take(self.quoted(c), SyntaxKind::String),
                '0'..='9' => self.take(self.run(|c| c.is_ascii_digit()), SyntaxKind::Number),
                '(' | '[' | '{' => self.brackets(c, names, &mut after_function),
                '<' => self.angle(),
                _ if is_word(c) => {
                    let word = self.word(names);
                    names = match word {
                        "const" | "let" => Names::Declared,
                        _ => names,
                    };
                    after_function = word == "function" || (after_function && word != "(");
                }
                ',' | ';' | '.' => self.take(1, SyntaxKind::Punctuation),
                ':' if conditional || names != Names::Used => {
                    conditional = false;
                    self.take(1, SyntaxKind::Keyword);
                    if names == Names::Parameters {
                        self.type_name();
                    }
                }
                ':' => self.take(1, SyntaxKind::Punctuation),
                _ if self.rest().starts_with("?.") => self.take(2, SyntaxKind::Punctuation),
                '*' => self.take(1, SyntaxKind::Constant),
                _ => {
                    let length = self.run(|c| "=!?&|+-/>%".contains(c)).max(c.len_utf8());
                    conditional |= self.rest()[..length] == *"?";
                    if names == Names::Declared {
                        names = Names::Used;
                    }
                    self.take(length, SyntaxKind::Operator);
                }
            }
        }
    }

    /// A type after the colon of a parameter.
    fn type_name(&mut self) {
        self.skip_space();
        self.take(self.run(is_word), SyntaxKind::Type);
    }

    /// The bracketed group ahead; parentheses after `function name` or before
    /// `=>` hold parameters.
    fn brackets(&mut self, open: char, names: Names, after_function: &mut bool) {
        let close = match open {
            '(' => ')',
            '[' => ']',
            _ => '}',
        };
        let inner = if open == '(' && (*after_function || self.opens_arrow()) {
            Names::Parameters
        } else if open == '(' || (open == '{' && names == Names::Used) {
            Names::Used
        } else {
            names
        };
        *after_function = false;
        self.take(1, SyntaxKind::Punctuation);
        self.script(inner, Some(close));
        if self.peek() == Some(close) {
            self.take(1, SyntaxKind::Punctuation);
        }
    }

    /// Whether the parentheses ahead are the parameters of an arrow function.
    fn opens_arrow(&self) -> bool {
        self.rest().find(')').is_some_and(|end| {
            !self.rest()[1..end].contains('(')
                && self.rest()[end + 1..].trim_start().starts_with("=>")
        })
    }

    /// The word ahead, colored by what it is.
    fn word(&mut self, names: Names) -> &'a str {
        let length = self.run(is_word);
        let word = &self.source[self.at..self.at + length];
        let after = self.rest()[length..].trim_start();
        let is_member = self.source[..self.at].ends_with('.');
        let is_shouted = word.len() > 1
            && word
                .chars()
                .all(|c| c.is_ascii_uppercase() || c == '_' || c.is_ascii_digit());
        let kind = if !is_member && SCRIPT_KEYWORDS.contains(&word) {
            SyntaxKind::Keyword
        } else if SCRIPT_CONSTANTS.contains(&word) || names == Names::Declared {
            SyntaxKind::Constant
        } else if names == Names::Parameters {
            SyntaxKind::Variable
        } else if after.starts_with('(') || self.source[..self.at].ends_with("function ") {
            SyntaxKind::Function
        } else if is_shouted {
            SyntaxKind::Constant
        } else {
            SyntaxKind::Property
        };
        self.take(length, kind);
        word
    }

    /// A type argument (`name<T>`), an element (`<p>`) or a comparison.
    fn angle(&mut self) {
        let follows_name = self.source[..self.at].ends_with(is_word);
        if follows_name {
            self.take(1, SyntaxKind::Punctuation);
            self.take(self.run(is_word), SyntaxKind::Type);
            self.take(self.run(|c| c == '>'), SyntaxKind::Punctuation);
        } else if self.rest()[1..].starts_with(|c: char| c.is_alphabetic()) {
            self.element();
        } else {
            self.take(1, SyntaxKind::Operator);
        }
    }

    /// The name of a tag; a capitalized one is a component.
    fn tag_name(&mut self) {
        let kind = if self.peek().is_some_and(char::is_uppercase) {
            SyntaxKind::Constant
        } else {
            SyntaxKind::Tag
        };
        self.take(self.run(is_word), kind);
    }

    /// An element with its attributes, children and closing tag.
    fn element(&mut self) {
        self.take(1, SyntaxKind::Punctuation);
        self.tag_name();
        loop {
            self.skip_space();
            match self.peek() {
                None => return,
                Some('/') => return self.take(2, SyntaxKind::Punctuation),
                Some('>') => break self.take(1, SyntaxKind::Punctuation),
                Some('=') => self.take(1, SyntaxKind::Keyword),
                Some('"') => self.take(self.quoted('"'), SyntaxKind::String),
                Some('{') => self.brackets('{', Names::Used, &mut false),
                Some(_) => self.take(self.run(is_word).max(1), SyntaxKind::Attribute),
            }
        }
        loop {
            self.skip_space();
            match self.peek() {
                None => return,
                Some('{') => self.brackets('{', Names::Used, &mut false),
                Some('<') if self.rest().starts_with("</") => {
                    self.take(2, SyntaxKind::Punctuation);
                    self.tag_name();
                    return self.take(1, SyntaxKind::Punctuation);
                }
                Some('<') => self.element(),
                Some(_) => self.take(self.run(|c| c != '<' && c != '{'), SyntaxKind::Property),
            }
        }
    }
}

/// Tokens of a shell command: the program and its arguments.
pub(crate) fn shell(source: &str) -> Tokens {
    let mut reader = Reader::new(source);
    let mut is_first = true;
    while reader.next_visible().is_some() {
        reader.skip_space();
        let length = reader.run(|c| !c.is_whitespace());
        let word = &reader.rest()[..length];
        if let (true, Some(equals)) = (is_first, word.find('=')) {
            reader.take(equals, SyntaxKind::Property);
            reader.take(1, SyntaxKind::Keyword);
            reader.take(length - equals - 1, SyntaxKind::String);
        } else if is_first {
            reader.take(length, SyntaxKind::Function);
        } else {
            reader.take(length, SyntaxKind::String);
        }
        is_first = false;
    }
    reader.tokens
}

/// Tokens of JSON: its keys, strings and numbers.
pub(crate) fn json(source: &str) -> Tokens {
    let mut reader = Reader::new(source);
    while let Some(c) = reader.peek() {
        if c == '"' {
            let length = reader.quoted('"');
            let is_key = reader.rest()[length..].starts_with(':');
            let kind = if is_key {
                SyntaxKind::Constant
            } else {
                SyntaxKind::String
            };
            reader.take(length, kind);
        } else if c.is_ascii_digit() {
            reader.take(reader.run(|c| c.is_ascii_digit()), SyntaxKind::Number);
        } else if c.is_whitespace() {
            reader.skip_space();
        } else {
            reader.take(c.len_utf8(), SyntaxKind::Punctuation);
        }
    }
    reader.tokens
}

/// Tokens of CSS: at-rules, selectors, custom properties and values.
pub(crate) fn css(source: &str) -> Tokens {
    let mut reader = Reader::new(source);
    let name = |c: char| c.is_alphanumeric() || c == '-';
    while let Some(c) = reader.peek() {
        match c {
            '@' => reader.take(
                1 + reader.rest()[1..].find(' ').unwrap_or(0),
                SyntaxKind::Keyword,
            ),
            '"' => reader.take(reader.quoted('"'), SyntaxKind::String),
            ':' if reader.rest()[1..].starts_with(char::is_alphabetic) => {
                let length = 1 + reader.rest()[1..].find(|c| !name(c)).unwrap_or(0);
                reader.take(length, SyntaxKind::Function);
            }
            '-' => reader.take(reader.run(name), SyntaxKind::Variable),
            '0'..='9' => {
                reader.take(
                    reader.run(|c| c.is_ascii_digit() || c == '.'),
                    SyntaxKind::Number,
                );
                reader.take(reader.run(char::is_alphabetic), SyntaxKind::Keyword);
            }
            _ if c.is_whitespace() => reader.skip_space(),
            _ => reader.take(c.len_utf8(), SyntaxKind::Punctuation),
        }
    }
    reader.tokens
}

/// Tokens of Python: definitions, built-in types and formatted strings.
pub(crate) fn python(source: &str) -> Tokens {
    let mut reader = Reader::new(source);
    while let Some(c) = reader.peek() {
        if reader.rest().starts_with("f\"") {
            reader.take(1, SyntaxKind::Keyword);
            reader.format_string();
        } else if c == '"' {
            reader.take(reader.quoted('"'), SyntaxKind::String);
        } else if is_word(c) {
            let length = reader.run(is_word);
            let kind = match &reader.rest()[..length] {
                "def" | "return" => SyntaxKind::Keyword,
                "str" | "int" | "bool" => SyntaxKind::Constant,
                _ if reader.source[..reader.at].ends_with("def ") => SyntaxKind::Function,
                _ => SyntaxKind::Property,
            };
            reader.take(length, kind);
        } else if c.is_whitespace() {
            reader.skip_space();
        } else {
            reader.take(c.len_utf8(), SyntaxKind::Punctuation);
        }
    }
    reader.tokens
}

impl Reader<'_> {
    /// The string ahead, its `{..}` read as values.
    fn format_string(&mut self) {
        let end = self.at + self.quoted('"');
        while self.at < end {
            match self.peek() {
                Some('{') => {
                    self.take(1, SyntaxKind::Constant);
                    self.take(self.run(|c| c != '}'), SyntaxKind::Property);
                    self.take(1, SyntaxKind::Constant);
                }
                _ => {
                    let text = self.source[self.at..end].find('{');
                    self.take(text.unwrap_or(end - self.at), SyntaxKind::String);
                }
            }
        }
    }
}
