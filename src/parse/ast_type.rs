use std::collections::HashMap;
use std::default::Default;

#[derive(Debug, Clone, Default)]
pub enum AstType {
    AndroidBp(AndroidBp),
    Module(Module),
    Property(Property),
    Variable(Variable),
    Value(ValueType),
    #[default]
    Unknown
}

#[derive(Debug, Clone, Default)]
pub struct AndroidBp {
    pub modules: Vec<Module>,
    pub variables: Vec<Variable>,
}

#[derive(Debug, Clone, Default)]
pub struct Module {
    pub name: String,
    pub properties: Vec<Property>,
}

#[derive(Debug, Clone, Default)]
pub struct Property {
    pub name: String,
    pub value: ValueType,
}

#[derive(Debug, Clone, Default)]
pub struct Variable {
    pub name: String,
    pub value: ValueType,
}

#[derive(Debug, Clone, Default)]
pub enum ValueType {
    String(String),
    Number(u32),
    Bool(bool),
    List(Vec<ValueType>),
    Dict(HashMap<String, ValueType>),
    Ident(String),
    #[default]
    Unknown,
}

