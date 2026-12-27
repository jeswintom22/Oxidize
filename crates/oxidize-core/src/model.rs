use rustpython_parser::text_size::TextRange;
use serde::Serialize;
use std::collections::HashSet;

#[derive(Serialize, Debug, Default)]
pub struct Translation {
    pub rust: String,
    pub diagnostics: Vec<Diagnostic>,
    pub mappings: Vec<Mapping>,
    pub memory: Vec<Memory>,
    pub prediction: Option<String>,
}

#[derive(Serialize, Debug, Clone, Copy)]
pub struct Position {
    pub line: usize,
    pub column: usize,
}

impl Position {
    pub fn at(source: &str, index: usize) -> Self {
        let mut end = index.min(source.len());
        while !source.is_char_boundary(end) {
            end -= 1
        }
        let before = &source[..end];
        Self {
            line: 1 + before.matches('\n').count(),
            column: 1 + before
                .rsplit('\n')
                .next()
                .unwrap_or("")
                .encode_utf16()
                .count(),
        }
    }
}

#[derive(Serialize, Debug, Clone, Copy)]
pub struct Span {
    pub start: Position,
    pub end: Position,
}
impl Span {
    pub fn of(source: &str, range: TextRange) -> Self {
        Self {
            start: Position::at(source, range.start().into()),
            end: Position::at(source, range.end().into()),
        }
    }
}

#[derive(Serialize, Debug)]
pub struct Diagnostic {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hint: Option<Box<Hint>>,
    pub kind: &'static str,
    pub message: String,
    pub span: Span,
}
impl Diagnostic {
    pub fn at(source: &str, index: usize, kind: &'static str, message: &str) -> Self {
        let start = Position::at(source, index);
        Self {
            hint: None,
            kind,
            message: message.into(),
            span: Span {
                start,
                end: Position {
                    column: start.column + 1,
                    ..start
                },
            },
        }
    }
}

#[derive(Serialize, Debug)]
pub struct Mapping {
    pub python: Span,
    pub rust: Span,
    pub title: String,
    pub explanation: String,
    pub event: &'static str,
}

#[derive(Serialize, Debug)]
pub struct Memory {
    pub kind: &'static str,
    pub owner: String,
    pub parameter: String,
    pub function: String,
    pub result: String,
    pub before: Vec<String>,
    pub after: Vec<String>,
    pub value: String,
    pub steps: [usize; 3],
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Type {
    Int,
    Float,
    Bool,
    List,
    Mixed,
    Dict,
    Item,
    Text,
}

#[derive(Debug)]
pub(crate) enum Expr {
    Input(String),
    ParseInt(Box<Expr>),
    Number(i64),
    Float(f64),
    Bool(bool),
    ToFloat(Box<Expr>),
    List(Vec<Expr>),
    Mixed(Vec<(Type, Expr)>),
    Index(Box<Expr>, Box<Expr>),
    Compare(Box<Expr>, &'static str, Box<Expr>),
    Logic(Vec<Expr>, bool),
    Not(Box<Expr>),
    Select(Box<Expr>, Box<Expr>, Box<Expr>),
    Mod(Box<Expr>, Box<Expr>),
    Format(Vec<(Type, Expr)>, bool),
    Text(String),
    Name(String),
    Sum(Box<Expr>),
    Len(Box<Expr>),
    Math(Box<Expr>, char, Box<Expr>),
    Call(usize, Vec<Expr>),
    Comprehension(String, Box<Iter>, Option<Box<Expr>>, Box<Expr>),
    Dict(Vec<(String, Type, Expr)>),
    Lookup(Box<Expr>, Box<Expr>),
    StrLen(Box<Expr>),
}

pub(crate) struct Function {
    pub locals: Program,
    pub name: String,
    pub params: Vec<(String, Type)>,
    pub result: Type,
    pub append: Option<(TextRange, i64)>,
    pub body: Expr,
    pub header: TextRange,
    pub tail: TextRange,
}

pub(crate) type Block = Vec<(TextRange, Action)>;
#[derive(Debug)]
pub(crate) enum Iter {
    Range(Expr, Expr),
    Values(Expr),
}
pub(crate) enum Action {
    Set(String, Expr),
    For(String, Iter, Block),
    While(Expr, Block),
    If(Expr, Block, Block),
    Break,
    Continue,
    Bind(String, Type, Expr),
    Print(Type, Expr),
    Append(String, Expr),
}

#[derive(Default)]
pub(crate) struct Program {
    pub functions: Vec<Function>,
    pub actions: Block,
    pub reads_input: bool,
    pub mixed: bool,
    pub dict: bool,
    pub index: bool,
    pub modulo: bool,
    pub mutable: HashSet<String>,
}
#[derive(Serialize, Debug)]
pub struct Hint {
    pub label: &'static str,
    pub title: &'static str,
    pub insert: String,
    pub at: Position,
}
