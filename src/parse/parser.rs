use std::fs;

use pest::Parser;
use pest_derive::Parser;

use crate::parse::ast_type as ast;
use pest::iterators as pest_it;

use super::ast_type::AstType;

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

pub fn parse_bp_file(bp_path: &str) -> Result<ast::AndroidBp, String> {
    let content =
        fs::read_to_string(bp_path).map_err(|e| format!("Failed to read the bp file: {}", e))?;
    let mut pairs = BpParser::parse(Rule::AndroidBp, &content).map_err(|e| format!("{}", e))?;

    if pairs.len() != 1 {
        return Err("The Android.bp file should contain only one AndroidBp".to_string());
    }

    let pair = pairs
        .next()
        .ok_or_else(|| "Failed to get the AndroidBp pair".to_string())?;
    if pair.as_rule() != Rule::AndroidBp {
        return Err("The pair should be AndroidBp".to_string());
    }

    let bp = parse_bp(pair)?;
    match bp {
        AstType::AndroidBp(bp) => Ok(bp),
        _ => Err("Failed to parse the AndroidBp".to_string()),
    }
}

fn parse_bp(pair: pest_it::Pair<Rule>) -> Result<ast::AstType, String> {
    match pair.as_rule() {
        Rule::AndroidBp => {
            debug!("AndroidBp: {:?}", pair);

            let inner_pairs = pair.into_inner();

            let mut modules = Vec::new();
            let mut variables = Vec::new();

            for inner_pair in inner_pairs {
                match inner_pair.as_rule() {
                    Rule::Module => {
                        let module = parse_bp(inner_pair)?;
                        if let ast::AstType::Module(module) = module {
                            modules.push(module);
                        }
                    }
                    Rule::Variable => {
                        let variable = parse_bp(inner_pair)?;
                        if let ast::AstType::Variable(variable) = variable {
                            variables.push(variable);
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

            return Ok(ast::AstType::AndroidBp(ast::AndroidBp { modules, variables }));
        }
        Rule::Module => {
            debug!("Module: {:?}", pair);

            let mut inner_pairs = pair.into_inner();

            let ident_pair = inner_pairs.next().expect("Failed to get the ident");
            let name = ident_pair.as_str().to_string();

            let mut properties = Vec::new();
            for prop_pair in inner_pairs {
                let prop = parse_bp(prop_pair)?;
                if let ast::AstType::Property(prop) = prop {
                    properties.push(prop);
                }
            }

            return Ok(ast::AstType::Module(ast::Module { name, properties }));
        }
        Rule::Property => {
            debug!("Property: {:?}", pair);
            let mut inner_pairs = pair.into_inner();
            let ident_pair = inner_pairs.next().expect("Failed to get the ident");
            let name = ident_pair.as_str().to_string();

            let value_pair = inner_pairs.next().expect("Failed to get the value");
            let ast_value = parse_bp(value_pair)?;

            if let ast::AstType::Value(value) = ast_value {
                return Ok(ast::AstType::Property(ast::Property { name, value }));
            }
        }
        Rule::Variable => {
            debug!("Variable: {:?}", pair);
            let mut inner_pairs = pair.into_inner();
            let ident_pair = inner_pairs.next().expect("Failed to get the ident");
            let name = ident_pair.as_str().to_string();

            let value_pair = inner_pairs.next().expect("Failed to get the value");
            let ast_value = parse_bp(value_pair)?;

            if let ast::AstType::Value(value) = ast_value {
                return Ok(ast::AstType::Variable(ast::Variable { name, value }));
            }
        }
        Rule::Value => {
            debug!("ValueType: {:?}", pair);
            let mut inner_pairs = pair.into_inner();
            let value_pair = inner_pairs.next().expect("Failed to get the value");

            return match value_pair.as_rule() {
                Rule::String => {
                    let value = value_pair.as_str().to_string();
                    let value = value[1..value.len() - 1].to_string();
                    Ok(ast::AstType::Value(ast::ValueType::String(value)))
                }
                Rule::Number => {
                    let value = value_pair
                        .as_str()
                        .parse::<u32>()
                        .expect("Failed to parse the number");
                    Ok(ast::AstType::Value(ast::ValueType::Number(value)))
                }
                Rule::Bool => {
                    let value = value_pair
                        .as_str()
                        .parse::<bool>()
                        .expect("Failed to parse the bool");
                    Ok(ast::AstType::Value(ast::ValueType::Bool(value)))
                }
                Rule::List => {
                    let mut values = Vec::new();
                    for value in value_pair.into_inner() {
                        let ast_value = parse_bp(value)?;
                        if let ast::AstType::Value(value) = ast_value {
                            values.push(value);
                        }
                    }
                    Ok(ast::AstType::Value(ast::ValueType::List(values)))
                }
                Rule::Dict => {
                    let mut dict = std::collections::HashMap::new();
                    for pair in value_pair.into_inner() {
                        let mut inner_pairs = pair.into_inner();
                        let key_pair = inner_pairs.next().expect("Failed to get the key");
                        let key = key_pair.as_str().to_string();

                        let value_pair = inner_pairs.next().expect("Failed to get the value");
                        let ast_value = parse_bp(value_pair)?;

                        if let ast::AstType::Value(value) = ast_value {
                            dict.insert(key, value);
                        }
                    }
                    Ok(ast::AstType::Value(ast::ValueType::Dict(dict)))
                }
                Rule::Ident => {
                    let value = value_pair.as_str().to_string();
                    Ok(ast::AstType::Value(ast::ValueType::Ident(value)))
                }
                _ => Err("Unknown ValueType".to_string()),
            };
        },
        Rule::Ident => {
            debug!("Ident: {:?}", pair);
            let value = pair.as_str().to_string();
            return Ok(ast::AstType::Value(ast::ValueType::Ident(value)));
        }
        _ => {
            return Err(format!("Unknown rule: {:?}", pair));
        }
    }

    Ok(ast::AstType::Unknown)
}

#[cfg(test)]
mod tests {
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
        let result = parse_bp_file(BP_PATH);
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
        let bp = parse_bp_file(BP_PATH).expect("Failed to parse the bp file");

        assert_eq!(bp.modules.len(), 2);
        assert_eq!(bp.variables.len(), 1);

        let (mod1, mod2) = (&bp.modules[0], &bp.modules[1]);
        let var = &bp.variables[0];

        assert_eq!(mod1.name, "cc_binary");
        let mod1_props = &mod1.properties;
        assert_eq!(mod1_props.len(), 5);
        assert_eq!(mod1_props[0].name, "name");
        match &mod1_props[0].value {
            ast::ValueType::String(value) => assert_eq!(value, "android.hardware.sensers-service.example"),
            _ => panic!("Failed to get the value"),
        }

        assert_eq!(mod1_props[1].name, "vendor");
        match &mod1_props[1].value {
            ast::ValueType::Bool(value) => assert_eq!(*value, true),
            _ => panic!("Failed to get the value"),
        }

        assert_eq!(mod1_props[2].name, "srcs");
        match &mod1_props[2].value {
            ast::ValueType::List(values) => {
                assert_eq!(values.len(), 1);
                match &values[0] {
                    ast::ValueType::String(file) => assert_eq!(file, "main.cpp"),
                    _ => panic!("Failed to get the value"),
                }
            }
            _ => panic!("Failed to get the value"),
        }

        assert_eq!(mod1_props[3].name, "local_include_dirs");
        match &mod1_props[3].value {
            ast::ValueType::List(values) => {
                assert_eq!(values.len(), 1);
                match &values[0] {
                    ast::ValueType::String(value) => assert_eq!(value, "."),
                    _ => panic!("Failed to get the value"),
                }
            }
            _ => panic!("Failed to get the value"),
        }

        assert_eq!(mod1_props[4].name, "shared_libs");
        match &mod1_props[4].value {
            ast::ValueType::List(values) => {
                assert_eq!(values.len(), 1);
                match &values[0] {
                    ast::ValueType::String(name) => assert_eq!(name, "android.hardware.sensors-impl"),
                    _ => panic!("Failed to get the value"),
                }
            }
            _ => panic!("Failed to get the value"),
        }

        assert_eq!(mod2.name, "cc_library_shared");
        let mod2_props = &mod2.properties;

        assert_eq!(mod2_props.len(), 5);
        assert_eq!(mod2_props[0].name, "name");
        match &mod2_props[0].value {
            ast::ValueType::String(value) => assert_eq!(value, "android.hardware.sensors-impl"),
            _ => panic!("Failed to get the value"),
        }

        assert_eq!(mod2_props[1].name, "vendor");
        match &mod2_props[1].value {
            ast::ValueType::Bool(value) => assert_eq!(*value, true),
            _ => panic!("Failed to get the value"),
        }

        assert_eq!(mod2_props[2].name, "srcs");
        match &mod2_props[2].value {
            ast::ValueType::Ident(var) => assert_eq!(var, "sensors_src"),
            _ => panic!("Failed to get the value"),
        }

        assert_eq!(mod2_props[3].name, "local_include_dirs");
        match &mod2_props[3].value {
            ast::ValueType::List(values) => {
                assert_eq!(values.len(), 1);
                match &values[0] {
                    ast::ValueType::String(value) => assert_eq!(value, "."),
                    _ => panic!("Failed to get the value"),
                }
            }
            _ => panic!("Failed to get the value"),
        }

        assert_eq!(mod2_props[4].name, "shared_libs");
        match &mod2_props[4].value {
            ast::ValueType::List(values) => {
                assert_eq!(values.len(), 2);
                match &values[0] {
                    ast::ValueType::String(value) => assert_eq!(value, "libutils"),
                    _ => panic!("Failed to get the value"),
                }
                match &values[1] {
                    ast::ValueType::String(value) => assert_eq!(value, "libbinder"),
                    _ => panic!("Failed to get the value"),
                }
            }
            _ => panic!("Failed to get the value"),
        }

    }
}
