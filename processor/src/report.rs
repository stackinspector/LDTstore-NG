//! Source-aware diagnostics.
//!
//! Every problem carries the file it came from and, when the handlist parser
//! recorded a span for the offending value, the line/column plus the source
//! line so the author can see it in place.

use std::fmt;
use std::path::{Path, PathBuf};

use handlist::{Span, SpanMap};

/// A handlist file with the span map produced by the parser.
pub struct Source {
    pub path: PathBuf,
    pub text: String,
    spans: SpanMap,
}

impl Source {
    pub fn load(path: &Path) -> Result<Self, Problem> {
        let text = std::fs::read_to_string(path).map_err(|e| Problem::new(path, e.to_string()))?;
        let (_, spans) = handlist::parse_with_spans(&text)
            .map_err(|error| Problem::from_error(path, &text, &error))?;
        Ok(Self {
            path: path.to_path_buf(),
            text,
            spans,
        })
    }

    /// The span of the value at `pointer`, or of the key that owns it.
    pub fn span(&self, pointer: &str) -> Option<Span> {
        self.spans
            .get(pointer)
            .or_else(|| self.spans.key_span(pointer))
    }

    /// A problem at `pointer`; falls back to a file-only problem.
    pub fn at(&self, pointer: &str, message: impl Into<String>) -> Problem {
        self.problem(self.span(pointer), message)
    }

    /// A problem at the key that owns `pointer` (for unknown fields).
    pub fn at_key(&self, pointer: &str, message: impl Into<String>) -> Problem {
        self.problem(self.spans.key_span(pointer), message)
    }

    pub fn problem(&self, span: Option<Span>, message: impl Into<String>) -> Problem {
        let mut problem = Problem::new(&self.path, message);
        if let Some(span) = span {
            problem.line = Some(span.line);
            problem.column = Some(span.column);
            problem.snippet = self.text.lines().nth(span.line - 1).map(str::to_owned);
        }
        problem
    }
}

/// One diagnostic, rendered as `file:line:column: message` plus a source excerpt.
pub struct Problem {
    pub path: PathBuf,
    pub line: Option<usize>,
    pub column: Option<usize>,
    pub message: String,
    snippet: Option<String>,
}

impl Problem {
    pub fn new(path: &Path, message: impl Into<String>) -> Self {
        Self {
            path: path.to_path_buf(),
            line: None,
            column: None,
            message: message.into(),
            snippet: None,
        }
    }

    pub fn from_error(path: &Path, text: &str, error: &handlist::Error) -> Self {
        let mut problem = Self::new(path, error.message().to_owned());
        if let (Some(line), Some(column)) = (error.line(), error.column()) {
            problem.line = Some(line);
            problem.column = Some(column);
            problem.snippet = text.lines().nth(line - 1).map(str::to_owned);
        }
        problem
    }
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.path.display())?;
        if let Some(line) = self.line {
            write!(f, ":{line}")?;
            if let Some(column) = self.column {
                write!(f, ":{column}")?;
            }
        }
        write!(f, ": {}", self.message)?;

        if let (Some(line), Some(column), Some(snippet)) =
            (self.line, self.column, self.snippet.as_deref())
        {
            let number = line.to_string();
            let gutter = " ".repeat(number.len());
            let carets = format!("{}^", " ".repeat(column.saturating_sub(1)));
            write!(f, "\n {number} | {snippet}\n {gutter} | {carets}")?;
        }
        Ok(())
    }
}
