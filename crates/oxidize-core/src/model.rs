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
    pub code: &'static str,
    pub severity: Severity,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hint: Option<Box<Hint>>,
    pub kind: &'static str,
    pub message: String,
    pub span: Span,
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Error,
}
impl Diagnostic {
    pub(crate) fn classified(mut self, code: &'static str) -> Self {
        self.code = code;
        self
    }
    pub fn at(source: &str, index: usize, kind: &'static str, message: &str) -> Self {
        let start = Position::at(source, index);
        Self {
            code: if kind == "syntax" { "OX001" } else { "OX002" },
            severity: Severity::Error,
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
    Set,
    FrozenSet,
    Mixed,
    Dict,
    Map(usize),
    Item,
    Text,
}

#[derive(Debug)]
pub(crate) enum Expr {
    Set(Vec<Expr>),
    SetFrom(Box<Expr>),
    SetOp(Box<Expr>, char, Box<Expr>),
    Builtin(Builtin, Vec<Expr>),
    Input(String),
    ParseInt(Box<Expr>),
    Number(i64),
    Float(f64),
    Bool(bool),
    ToFloat(Box<Expr>),
    List(Vec<Expr>),
    Mixed(Vec<(Type, Expr)>),
    Slice(Type, Box<Expr>, Box<[Option<Expr>; 3]>),
    CharAt(Box<Expr>, Box<Expr>),
    Index(Box<Expr>, Box<Expr>),
    Contains(Type, Box<Expr>, Box<Expr>),
    Chain(Vec<(Type, Expr)>, Vec<&'static str>),
    Truth(Type, Box<Expr>),
    Choice(Type, Vec<Expr>, bool),
    AsInt(Box<Expr>),
    Floor(Box<Expr>, Box<Expr>),
    Pow(Box<Expr>, Box<Expr>),
    Repeat(Box<Expr>, Box<Expr>, bool),
    Concat(Box<Expr>, Box<Expr>),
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
    Invoke(usize, String, Vec<Expr>),
    Call(usize, Vec<Expr>),
    OrderedCall(usize, Vec<(usize, Expr)>),
    Comprehension(String, Box<Iter>, Option<Box<Expr>>, Box<Expr>),
    Map(Vec<(String, Type, Expr)>),
    MapRead(Box<Expr>, Box<Expr>),
    Dict(Vec<(String, Type, Expr)>),
    Lookup(Box<Expr>, Box<Expr>),
    StrLen(Box<Expr>),
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum Builtin {
    AbsInt,
    AbsFloat,
    Min,
    Max,
    MinFloat,
    MaxFloat,
    MinList,
    MaxList,
    Sorted,
    SortedSet,
    Reversed,
    All,
    Any,
}

pub(crate) struct Function {
    pub locals: Program,
    pub name: String,
    pub params: Vec<(String, Type)>,
    pub parameters: Vec<Parameter>,
    pub result: Type,
    pub append: Option<(TextRange, i64)>,
    pub guard: Option<(TextRange, Expr, Expr)>,
    pub body: Expr,
    pub header: TextRange,
    pub tail: TextRange,
}

#[derive(Clone)]
pub(crate) enum DefaultValue {
    Int(i64),
    Float(f64),
    Bool(bool),
    Text(String),
}
impl DefaultValue {
    pub fn expression(&self) -> (Type, Expr) {
        match self {
            Self::Int(n) => (Type::Int, Expr::Number(*n)),
            Self::Float(n) => (Type::Float, Expr::Float(*n)),
            Self::Bool(b) => (Type::Bool, Expr::Bool(*b)),
            Self::Text(s) => (Type::Text, Expr::Text(s.clone())),
        }
    }
}
pub(crate) struct Parameter {
    pub positional_only: bool,
    pub keyword_only: bool,
    pub default: Option<DefaultValue>,
}

pub(crate) type Block = Vec<(TextRange, Action)>;
#[derive(Debug)]
pub(crate) enum Iter {
    Range(Expr, Expr),
    Step(Expr, Expr, Expr),
    Values(Expr),
}
pub(crate) enum LoopTarget {
    Local,
    Existing,
    Initialized(i64),
}
pub(crate) enum Action {
    Match(Expr, Vec<MatchArm>),
    Unpack(Vec<String>, Vec<Expr>, bool),
    Store(String, Expr, Expr),
    Set(String, Expr),
    For(String, Box<Iter>, Block, Block, LoopTarget),
    While(Expr, Block, Block),
    If(Expr, Block, Block),
    Break,
    Continue,
    Bind(String, Type, Expr),
    Print(Type, Expr),
    Append(String, Expr),
}

pub(crate) struct MatchArm {
    pub range: TextRange,
    pub patterns: Option<Vec<Expr>>,
    pub guard: Option<Expr>,
    pub body: Block,
}

#[derive(Default)]
pub(crate) struct Program {
    pub functions: Vec<Function>,
    pub actions: Block,
    pub reads_input: bool,
    pub mixed: bool,
    pub dict: bool,
    pub maps: Vec<(Type, Vec<String>)>,
    pub index: bool,
    pub slice: bool,
    pub store: bool,
    pub modulo: bool,
    pub stepped: bool,
    pub floor: bool,
    pub compare_numeric: bool,
    pub outside_loop: HashSet<String>,
    pub mutable: HashSet<String>,
}
#[derive(Serialize, Debug)]
pub struct Hint {
    pub label: &'static str,
    pub title: &'static str,
    pub insert: String,
    pub at: Position,
}
