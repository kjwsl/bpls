use std::collections::HashMap;
use std::default::Default;
use std::fmt::Display;

#[derive(Debug, Clone, Default)]
pub enum TokenType {
    AndroidBp(AndroidBp),
    Module(Module),
    Property(Property),
    Variable(Variable),
    Value(ValueType),
    Ident(Ident),
    #[default]
    Unknown,
}

impl TokenType {
    pub fn bp(&self) -> Option<&AndroidBp> {
        match self {
            TokenType::AndroidBp(bp) => Some(bp),
            _ => None,
        }
    }

    pub fn module(&self) -> Option<&Module> {
        match self {
            TokenType::Module(module) => Some(module),
            _ => None,
        }
    }

    pub fn property(&self) -> Option<&Property> {
        match self {
            TokenType::Property(property) => Some(property),
            _ => None,
        }
    }

    pub fn variable(&self) -> Option<&Variable> {
        match self {
            TokenType::Variable(variable) => Some(variable),
            _ => None,
        }
    }

    pub fn value(&self) -> Option<&ValueType> {
        match self {
            TokenType::Value(value) => Some(value),
            _ => None,
        }
    }
}

impl Display for TokenType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TokenType::AndroidBp(bp) => write!(f, "{:?}", bp),
            TokenType::Module(module) => write!(f, "{:?}", module),
            TokenType::Property(property) => write!(f, "{:?}", property),
            TokenType::Variable(variable) => write!(f, "{:?}", variable),
            TokenType::Value(value) => write!(f, "{:?}", value),
            TokenType::Ident(ident) => write!(f, "{:?}", ident),
            TokenType::Unknown => write!(f, "Unknown"),
        }
    }
}

impl From<AndroidBp> for TokenType {
    fn from(bp: AndroidBp) -> Self {
        TokenType::AndroidBp(bp)
    }
}

impl From<Module> for TokenType {
    fn from(module: Module) -> Self {
        TokenType::Module(module)
    }
}

impl From<Property> for TokenType {
    fn from(property: Property) -> Self {
        TokenType::Property(property)
    }
}

impl From<Variable> for TokenType {
    fn from(variable: Variable) -> Self {
        TokenType::Variable(variable)
    }
}

impl From<ValueType> for TokenType {
    fn from(value: ValueType) -> Self {
        TokenType::Value(value)
    }
}

impl From<Ident> for TokenType {
    fn from(ident: Ident) -> Self {
        TokenType::Ident(ident)
    }
}

#[derive(Debug, Clone, Default)]
pub struct AndroidBp {
    pub modules: Vec<Spanned<Module>>,
    pub variables: Vec<Spanned<Variable>>,
}

#[derive(Debug, Clone, Default)]
pub struct Module {
    pub name: Spanned<Ident>,
    pub properties: Vec<Spanned<Property>>,
}

#[derive(Debug, Clone, Default)]
pub struct Property {
    pub name: Spanned<Ident>,
    pub value: Spanned<ValueType>,
}

#[derive(Debug, Clone, Default)]
pub struct Variable {
    pub name: Spanned<Ident>,
    pub value: Spanned<ValueType>,
}

#[derive(Debug, Clone, Default)]
pub enum ValueType {
    String(String),
    Number(u32),
    Bool(bool),
    List(Vec<Spanned<ValueType>>),
    Dict(HashMap<String, Spanned<ValueType>>),
    Ident(Ident),
    #[default]
    Unknown,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Ident(pub String);

impl From<String> for Ident {
    fn from(s: String) -> Self {
        Ident(s)
    }
}

impl From<Ident> for String {
    fn from(ident: Ident) -> Self {
        ident.0
    }
}

impl From<String> for ValueType {
    fn from(s: String) -> Self {
        ValueType::String(s)
    }
}

impl From<u32> for ValueType {
    fn from(n: u32) -> Self {
        ValueType::Number(n)
    }
}

impl From<bool> for ValueType {
    fn from(b: bool) -> Self {
        ValueType::Bool(b)
    }
}

impl From<Vec<Spanned<ValueType>>> for ValueType {
    fn from(list: Vec<Spanned<ValueType>>) -> Self {
        ValueType::List(list)
    }
}

impl From<HashMap<String, Spanned<ValueType>>> for ValueType {
    fn from(dict: HashMap<String, Spanned<ValueType>>) -> Self {
        ValueType::Dict(dict)
    }
}

impl From<Ident> for ValueType {
    fn from(ident: Ident) -> Self {
        ValueType::Ident(ident)
    }
}

#[derive(Debug, Copy, Clone, Default)]
pub struct Span {
    pub start: usize,
    pub end: usize,
}

impl Span {
    pub fn new(start: usize, end: usize) -> Self {
        Self { start, end }
    }

    pub fn len(&self) -> usize {
        self.end - self.start
    }

    pub fn is_empty(&self) -> bool {
        self.start == self.end
    }

    pub fn contains(&self, other: usize) -> bool {
        self.start <= other && other <= self.end
    }
}

impl From<pest::Span<'_>> for Span {
    fn from(span: pest::Span) -> Self {
        Self {
            start: span.start(),
            end: span.end(),
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct Spanned<T> {
    pub node: T,
    pub span: Span,
}

impl<T> Spanned<T> {
    pub fn new(node: T, span: Span) -> Self {
        Self { node, span }
    }

    pub fn unwrap(self) -> T {
        self.node
    } 

    pub fn map<U, F: FnOnce(T) -> U>(self, f: F) -> Spanned<U> {
        Spanned {
            node: f(self.node),
            span: self.span,
        }
    }

    pub fn contains(&self, other: usize) -> bool {
        self.span.contains(other)
    }

    pub fn as_ref(&self) -> Spanned<&T> {
        Spanned {
            node: &self.node,
            span: self.span,
        }
    }
}
