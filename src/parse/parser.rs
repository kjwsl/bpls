use pest::Parser;
use pest_derive::Parser;

use crate::parse::ast_type::{Ident, Module, Property, ValueType, Variable};
use pest::iterators as pest_it;

use super::ast_type::{AndroidBp, Spanned, TokenType};

#[derive(Parser)]
#[grammar = "parse/grammar.pest"]
pub struct BpParser;

macro_rules! debug {
    ($($arg:tt)*) => {
        if cfg!(debug_assertions) {
            println!($($arg)*);
        }
    };
}

pub fn parse_bp_file(content: &str) -> Result<Spanned<AndroidBp>, String> {
    let mut pairs = BpParser::parse(Rule::AndroidBp, content).map_err(|e| format!("{}", e))?;

    if pairs.len() != 1 {
        return Err("The Android.bp file should contain only one AndroidBp".to_string());
    }

    let pair = pairs
        .next()
        .ok_or_else(|| "Failed to get the AndroidBp pair".to_string())?;
    if pair.as_rule() != Rule::AndroidBp {
        return Err("The pair should be AndroidBp".to_string());
    }

    let spanned = parse_bp(pair)?;
    if let TokenType::AndroidBp(bp) = spanned.node {
        Ok(Spanned::new(bp, spanned.span))
    } else {
        Err("Failed to get the AndroidBp".to_string())
    }
}

fn parse_bp(pair: pest_it::Pair<Rule>) -> Result<Spanned<TokenType>, String> {
    match pair.as_rule() {
        Rule::AndroidBp => {
            debug!("AndroidBp: {:?}", pair);

            let span = pair.as_span().into();
            let inner_pairs = pair.into_inner();

            let mut modules = Vec::new();
            let mut variables = Vec::new();

            for inner_pair in inner_pairs {
                match inner_pair.as_rule() {
                    Rule::Module => {
                        let spanned_module = parse_bp(inner_pair)?;
                        if let TokenType::Module(module) = spanned_module.node {
                            modules.push(Spanned::new(module, spanned_module.span));
                        }
                    }
                    Rule::Variable => {
                        let spanned_variable = parse_bp(inner_pair)?;
                        if let TokenType::Variable(variable) = spanned_variable.node {
                            variables.push(Spanned::new(variable, spanned_variable.span));
                        }
                    }
                    Rule::EOI => {
                        break;
                    }
                    _ => {
                        return Err(format!("Unknown rule: {:?}", inner_pair));
                    }
                }
            }

            let bp = AndroidBp { modules, variables };
            Ok(Spanned::new(bp.into(), span))
        }
        Rule::Module => {
            debug!("Module: {:?}", pair);

            let span = pair.as_span().into();
            let mut inner_pairs = pair.into_inner();

            let ident_pair = inner_pairs.next().expect("Failed to get the ident");
            let name = Spanned::new(
                Ident(ident_pair.as_str().to_string()),
                ident_pair.as_span().into(),
            );

            let mut properties = Vec::new();
            for prop_pair in inner_pairs {
                let spanned_token = parse_bp(prop_pair)?;
                if let TokenType::Property(prop) = spanned_token.node {
                    properties.push(Spanned::new(prop, spanned_token.span));
                }
            }

            let module = Module { name, properties };
            Ok(Spanned::new(module.into(), span))
        }
        Rule::Property => {
            debug!("Property: {:?}", pair);

            let span = pair.as_span().into();
            let mut inner_pairs = pair.into_inner();
            let ident_pair = inner_pairs.next().expect("Failed to get the ident");
            let name = Spanned::new(
                Ident(ident_pair.as_str().to_string().into()),
                ident_pair.as_span().into(),
            );

            let value_pair = inner_pairs.next().expect("Failed to get the value");
            let value_pair_span = value_pair.as_span().into();
            let ast_value = parse_bp(value_pair)?;

            if let TokenType::Value(value) = ast_value.node {
                let value = Spanned::new(value, value_pair_span);
                let prop = Property { name, value };
                Ok(Spanned::new(prop.into(), span))
            } else {
                Err("Failed to get the value".to_string())
            }
        }
        Rule::Variable => {
            debug!("Variable: {:?}", pair);

            let span = pair.as_span().into();
            let mut inner_pairs = pair.into_inner();
            let ident_pair = inner_pairs.next().expect("Failed to get the ident");
            let name = Spanned::new(
                Ident(ident_pair.as_str().to_string()),
                ident_pair.as_span().into(),
            );

            let value_pair = inner_pairs.next().expect("Failed to get the value");
            let value_pair_span = value_pair.as_span().into();
            let ast_value = parse_bp(value_pair)?;

            if let TokenType::Value(value) = ast_value.node {
                let value = Spanned::new(value, value_pair_span);
                let variable = Variable { name, value };
                Ok(Spanned::new(TokenType::Variable(variable), span))
            } else {
                Err("Failed to get the value".to_string())
            }
        }
        Rule::Value => {
            debug!("ValueType: {:?}", pair);
            let mut inner_pairs = pair.into_inner();
            let value_pair = inner_pairs.next().expect("Failed to get the value");
            let value_pair_span = value_pair.as_span().into();

            match value_pair.as_rule() {
                Rule::String => {
                    let str = value_pair.as_str();
                    let str = str[1..str.len() - 1].to_string();

                    let value = ValueType::String(str);
                    Ok(Spanned::new(value.into(), value_pair_span))
                }
                Rule::Number => {
                    if let Ok(value) = value_pair.as_str().trim().parse::<u32>() {
                        Ok(Spanned::new(
                            ValueType::Number(value).into(),
                            value_pair_span,
                        ))
                    } else {
                        Err(format!(
                            "Failed to parse the number: {:?}",
                            value_pair.as_str()
                        ))
                    }
                }
                Rule::Bool => {
                    let value = value_pair
                        .as_str()
                        .parse::<bool>()
                        .expect("Failed to parse the bool");
                    Ok(Spanned::new(ValueType::Bool(value).into(), value_pair_span))
                }
                Rule::List => {
                    let mut values = Vec::new();
                    for value in value_pair.into_inner() {
                        let ast_value = parse_bp(value)?;
                        if let TokenType::Value(value) = ast_value.node {
                            values.push(Spanned::new(value, ast_value.span));
                        }
                    }
                    Ok(Spanned::new(
                        ValueType::List(values).into(),
                        value_pair_span,
                    ))
                }
                Rule::Dict => {
                    let mut dict = std::collections::HashMap::new();
                    for pair in value_pair.into_inner() {
                        let mut inner_pairs = pair.into_inner();
                        let key_pair = inner_pairs.next().expect("Failed to get the key");
                        let key = key_pair.as_str().to_string();

                        let value_pair = inner_pairs.next().expect("Failed to get the value");
                        let ast_value = parse_bp(value_pair)?;

                        if let TokenType::Value(value) = ast_value.node {
                            dict.insert(key, Spanned::new(value, ast_value.span));
                        }
                    }
                    Ok(Spanned::new(ValueType::Dict(dict).into(), value_pair_span))
                }
                Rule::Ident => {
                    let value = value_pair.as_str().to_string();
                    Ok(Spanned::new(
                        ValueType::Ident(value.into()).into(),
                        value_pair_span,
                    ))
                }
                _ => Err("Unknown ValueType".to_string()),
            }
        }
        Rule::Ident => {
            debug!("Ident: {:?}", pair);
            let value = pair.as_str().to_string();
            let value = ValueType::Ident(value.into());
            Ok(Spanned::new(value.into(), pair.as_span().into()))
        }
        _ => Err(format!("Unknown rule: {:?}", pair)),
    }
}

pub fn find_by_position(token: Spanned<&TokenType>, offset: usize) -> Option<Spanned<TokenType>> {
    let span = token.span;
    let token = token.unwrap().to_owned();
    match token {
        TokenType::AndroidBp(bp) => {
            let modules = bp.modules;
            let variables = bp.variables;

            for module in modules {
                let span = module.span;
                let module = module.unwrap();
                if let Some(token) = find_by_position(Spanned::new(&module.into(), span), offset) {
                    return Some(token);
                }
            }

            for variable in variables {
                let span = variable.span;
                let variable = variable.unwrap();
                if let Some(token) = find_by_position(Spanned::new(&variable.into(), span), offset)
                {
                    return Some(token);
                }
            }

            None
        }
        TokenType::Module(module) => {
            let name = module.name.as_ref();
            let properties = &module.properties;

            if name.contains(offset) {
                Some(Spanned::new(TokenType::Module(module), span))
            } else {
                for prop in properties {
                    let span = prop.span;
                    let prop = prop.clone().unwrap();
                    if let Some(token) = find_by_position(Spanned::new(&prop.into(), span), offset)
                    {
                        return Some(token);
                    }
                }
                None
            }
        }
        TokenType::Property(prop) => {
            let name = prop.name.as_ref();
            let value = prop.value.clone();

            if name.contains(offset) {
                Some(Spanned::new(TokenType::Property(prop), span))
            } else if value.contains(offset) {
                Some(value.map(TokenType::Value))
            } else {
                None
            }
        }
        TokenType::Variable(variable) => {
            let name = variable.name.as_ref();
            if name.contains(offset) {
                Some(Spanned::new(TokenType::Variable(variable), span))
            } else {
                let value = variable.value;
                if value.contains(offset) {
                    Some(value.map(TokenType::Value))
                } else {
                    None
                }
            }
        }
        TokenType::Ident(ident) => {
            if span.contains(offset) {
                Some(Spanned::new(TokenType::Ident(ident), span))
            } else {
                None
            }
        }
        _ => None,
    }
}

pub fn position_to_offset(content: &str, row: usize, col: usize) -> usize {
    let mut offset = 0;
    for (i, line) in content.lines().enumerate() {
        if i == row {
            offset += col;
            break;
        }
        offset += line.len() + 1;
    }
    offset
}

pub fn offset_to_position(content: &str, mut offset: usize) -> (usize, usize) {
    let mut row = 0;
    let mut col = 0;
    let mut lines = content.lines().enumerate().peekable();
    while let Some((i, line)) = lines.next() {
        let line_len = line.len();
        if offset <= line_len || lines.peek().is_none() {
            row = i;
            col = offset;
            return (row, col);
        }
        offset = offset.saturating_sub(line_len + 1);
    }
    (row, col)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    const BP_PATH: &str = "testdata/Android.bp";

    #[test]
    fn test_bp_grammar() {
        let content = fs::read_to_string(BP_PATH).expect("Failed to read the bp file");
        if let Err(e) = BpParser::parse(Rule::AndroidBp, &content) {
            eprintln!("{}", e);
            panic!("Failed to parse the bp file");
        }
    }

    #[test]
    fn test_parse_bp() {
        let content = fs::read_to_string(BP_PATH).expect("Failed to read the bp file");
        let result = parse_bp_file(&content);
        match result {
            Ok(bp) => {
                println!("{:?}", bp);
            }
            Err(e) => {
                eprintln!("{}", e);
                panic!("Failed to parse the bp file");
            }
        }
    }

    #[test]
    fn test_parse_bp_accurate() {
        let content = fs::read_to_string(BP_PATH).expect("Failed to read the bp file");
        let bp = parse_bp_file(&content)
            .expect("Failed to parse the bp file")
            .node;

        assert_eq!(bp.modules.len(), 2);
        assert_eq!(bp.variables.len(), 1);

        let (mod1, mod2) = (&bp.modules[0].node, &bp.modules[1].node);
        let var = &bp.variables[0].node;

        assert_eq!(&var.name.node.0, "sensors_src");
        match &var.value.node {
            ValueType::List(values) => {
                assert_eq!(values.len(), 2);
                match &values[0].node {
                    ValueType::String(value) => assert_eq!(value, "Sensors.cpp"),
                    _ => panic!("Failed to get the value"),
                }
                match &values[1].node {
                    ValueType::String(value) => assert_eq!(value, "Sensor.cpp"),
                    _ => panic!("Failed to get the value"),
                }
            }
            _ => panic!("Failed to get the value"),
        }

        assert_eq!(mod1.name.node.0, "cc_binary");
        let mod1_props = mod1.properties.iter().map(|p| &p.node).collect::<Vec<_>>();
        assert_eq!(mod1_props.len(), 5);
        assert_eq!(mod1_props[0].name.node.0, "name");
        match &mod1_props[0].value.node {
            ValueType::String(value) => {
                assert_eq!(value, "android.hardware.sensers-service.example")
            }
            _ => panic!("Failed to get the value"),
        }

        assert_eq!(mod1_props[1].name.node.0, "vendor");
        match &mod1_props[1].value.node {
            ValueType::Bool(value) => assert_eq!(*value, true),
            _ => panic!("Failed to get the value"),
        }

        assert_eq!(mod1_props[2].name.node.0, "srcs");
        match &mod1_props[2].value.node {
            ValueType::List(values) => {
                assert_eq!(values.len(), 1);
                match &values[0].node {
                    ValueType::String(file) => assert_eq!(file, "main.cpp"),
                    _ => panic!("Failed to get the value"),
                }
            }
            _ => panic!("Failed to get the value"),
        }

        assert_eq!(mod1_props[3].name.node.0, "local_include_dirs");
        match &mod1_props[3].value.node {
            ValueType::List(values) => {
                assert_eq!(values.len(), 1);
                match &values[0].node {
                    ValueType::String(value) => assert_eq!(value, "."),
                    _ => panic!("Failed to get the value"),
                }
            }
            _ => panic!("Failed to get the value"),
        }

        assert_eq!(mod1_props[4].name.node.0, "shared_libs");
        match &mod1_props[4].value.node {
            ValueType::List(values) => {
                assert_eq!(values.len(), 1);
                match &values[0].node {
                    ValueType::String(name) => {
                        assert_eq!(name, "android.hardware.sensors-impl")
                    }
                    _ => panic!("Failed to get the value"),
                }
            }
            _ => panic!("Failed to get the value"),
        }

        assert_eq!(mod2.name.node.0, "cc_library_shared");
        let mod2_props = mod2.properties.iter().map(|p| &p.node).collect::<Vec<_>>();

        assert_eq!(mod2_props.len(), 5);
        assert_eq!(mod2_props[0].name.node.0, "name");
        match &mod2_props[0].value.node {
            ValueType::String(value) => assert_eq!(value, "android.hardware.sensors-impl"),
            _ => panic!("Failed to get the value"),
        }

        assert_eq!(mod2_props[1].name.node.0, "vendor");
        match &mod2_props[1].value.node {
            ValueType::Bool(value) => assert_eq!(*value, true),
            _ => panic!("Failed to get the value"),
        }

        assert_eq!(mod2_props[2].name.node.0, "srcs");
        match &mod2_props[2].value.node {
            ValueType::Ident(var) => assert_eq!(var.0, "sensors_src"),
            _ => panic!("Failed to get the value"),
        }

        assert_eq!(mod2_props[3].name.node.0, "local_include_dirs");
        match &mod2_props[3].value.node {
            ValueType::List(values) => {
                assert_eq!(values.len(), 1);
                match &values[0].node {
                    ValueType::String(value) => assert_eq!(value, "."),
                    _ => panic!("Failed to get the value"),
                }
            }
            _ => panic!("Failed to get the value"),
        }

        assert_eq!(mod2_props[4].name.node.0, "shared_libs");
        match &mod2_props[4].value.node {
            ValueType::List(values) => {
                assert_eq!(values.len(), 2);
                match &values[0].node {
                    ValueType::String(value) => assert_eq!(value, "libutils"),
                    _ => panic!("Failed to get the value"),
                }
                match &values[1].node {
                    ValueType::String(value) => assert_eq!(value, "libbinder"),
                    _ => panic!("Failed to get the value"),
                }
            }
            _ => panic!("Failed to get the value"),
        }
    }
}
