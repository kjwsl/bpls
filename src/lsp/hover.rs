use tower_lsp::{
    jsonrpc,
    lsp_types::{
        Hover, HoverContents, HoverParams, MarkupContent, MarkupKind, Position, Range,
    },
};

use crate::{
    backend::Backend,
    documentation::{get_module_doc, get_property_doc},
    parse::{
        ast_type::ValueType,
        parser::{offset_to_position, position_to_offset},
    },
};

#[tower_lsp::async_trait]
pub trait HoverProvider {
    async fn hover(&self, params: HoverParams) -> jsonrpc::Result<Option<Hover>>;
    
    fn create_module_hover(&self, name: &str) -> HoverContents;
    fn create_property_hover(&self, name: &str, value: &ValueType) -> HoverContents;
    fn create_variable_hover(&self, name: &str, value: &ValueType) -> HoverContents;
    fn add_value_info(&self, content: &mut String, value: &ValueType);
}

#[tower_lsp::async_trait]
impl HoverProvider for Backend {
    async fn hover(&self, params: HoverParams) -> jsonrpc::Result<Option<Hover>> {
        let uri = params.text_document_position_params.text_document.uri;
        let position = params.text_document_position_params.position;

        if let Some(document) = self.documents.read().await.get(&uri) {
            if let Some(ast) = &document.ast {
                let offset = position_to_offset(&document.text, position.line as usize, position.character as usize);
                
                // Direct use of the already parsed AST
                let node_ref = &ast.node;
                
                // Check modules
                for module in &node_ref.modules {
                    // Check if the offset is within this module's span
                    if module.span.start <= offset && offset <= module.span.end {
                        // Create range for the module
                        let start = offset_to_position(&document.text, module.span.start);
                        let end = offset_to_position(&document.text, module.span.end);
                        let range = Range {
                            start: Position {
                                line: start.0 as u32,
                                character: start.1 as u32,
                            },
                            end: Position {
                                line: end.0 as u32,
                                character: end.1 as u32,
                            },
                        };
                        
                        // Check if we're hovering over the module name
                        let name_span = module.node.name.span;
                        if name_span.start <= offset && offset <= name_span.end {
                            let name = module.node.name.node.0.clone();
                            return Ok(Some(Hover {
                                contents: self.create_module_hover(&name),
                                range: Some(range),
                            }));
                        }
                        
                        // Check properties within this module
                        for prop in &module.node.properties {
                            if prop.span.start <= offset && offset <= prop.span.end {
                                // Check if we're hovering over the property name
                                let name_span = prop.node.name.span;
                                if name_span.start <= offset && offset <= name_span.end {
                                    let name = prop.node.name.node.0.clone();
                                    let prop_range = Range {
                                        start: Position {
                                            line: offset_to_position(&document.text, prop.span.start).0 as u32,
                                            character: offset_to_position(&document.text, prop.span.start).1 as u32,
                                        },
                                        end: Position {
                                            line: offset_to_position(&document.text, prop.span.end).0 as u32,
                                            character: offset_to_position(&document.text, prop.span.end).1 as u32,
                                        },
                                    };
                                    return Ok(Some(Hover {
                                        contents: self.create_property_hover(&name, &prop.node.value.node),
                                        range: Some(prop_range),
                                    }));
                                }
                            }
                        }
                    }
                }
                
                // Check variables
                for var in &node_ref.variables {
                    if var.span.start <= offset && offset <= var.span.end {
                        let start = offset_to_position(&document.text, var.span.start);
                        let end = offset_to_position(&document.text, var.span.end);
                        let range = Range {
                            start: Position {
                                line: start.0 as u32,
                                character: start.1 as u32,
                            },
                            end: Position {
                                line: end.0 as u32,
                                character: end.1 as u32,
                            },
                        };
                        
                        let name = var.node.name.node.0.clone();
                        return Ok(Some(Hover {
                            contents: self.create_variable_hover(&name, &var.node.value.node),
                            range: Some(range),
                        }));
                    }
                }
            }
        }

        Ok(None)
    }
    
    /// Generate markdown hover content for a module
    fn create_module_hover(&self, name: &str) -> HoverContents {
        if let Some(doc_info) = get_module_doc(name) {
            let mut content = String::new();
            
            content.push_str(&format!("# {}\n\n", name));
            content.push_str(&doc_info.short_desc);
            content.push_str("\n\n");
            
            if let Some(details) = &doc_info.detailed_desc {
                content.push_str(details);
                content.push_str("\n\n");
            }
            
            if let Some(example) = &doc_info.example {
                content.push_str(&format!("## Example\n\n{}\n\n", example));
            }
            
            if let Some(version) = &doc_info.since_version {
                content.push_str(&format!("**Since:** Android {}\n\n", version));
            }
            
            // Show compatible properties
            content.push_str("## Compatible Properties\n\n");
            let mut compatible_props = Vec::new();
            for prop_name in &self.property_names {
                if let Some(prop_doc) = get_property_doc(prop_name) {
                    if let Some(compatibility) = &prop_doc.compatibility {
                        // Special case: "*" means compatible with all module types
                        if compatibility == "*" || compatibility.split(", ").any(|m| m == name) {
                            compatible_props.push(format!("- `{}`: {}", prop_name, prop_doc.short_desc));
                        }
                    }
                }
            }
            if !compatible_props.is_empty() {
                content.push_str(&compatible_props.join("\n"));
                content.push_str("\n\n");
            } else {
                content.push_str("No documented properties available.\n\n");
            }
            
            if !doc_info.related.is_empty() {
                content.push_str("## Related\n\n");
                for r in &doc_info.related {
                    content.push_str(&format!("- {}\n", r));
                }
                content.push_str("\n");
            }
            
            HoverContents::Markup(MarkupContent {
                kind: MarkupKind::Markdown,
                value: content,
            })
        } else {
            // Fallback for undocumented modules
            HoverContents::Markup(MarkupContent {
                kind: MarkupKind::Markdown,
                value: format!("# {}\n\nA module type in Android.bp", name),
            })
        }
    }
    
    /// Generate markdown hover content for a property
    fn create_property_hover(&self, name: &str, value: &ValueType) -> HoverContents {
        let mut content = String::new();
        
        if let Some(doc_info) = get_property_doc(name) {
            content.push_str(&format!("# {}\n\n", name));
            content.push_str(&doc_info.short_desc);
            content.push_str("\n\n");
            
            if let Some(details) = &doc_info.detailed_desc {
                content.push_str(details);
                content.push_str("\n\n");
            }
            
            if let Some(example) = &doc_info.example {
                content.push_str(&format!("## Example\n\n{}\n\n", example));
            }
            
            if let Some(version) = &doc_info.since_version {
                content.push_str(&format!("**Since:** Android {}\n\n", version));
            }
            
            if let Some(compatibility) = &doc_info.compatibility {
                content.push_str(&format!("**Compatible with:** {}\n\n", compatibility));
            }
            
            if !doc_info.related.is_empty() {
                content.push_str("## Related\n\n");
                for r in &doc_info.related {
                    content.push_str(&format!("- {}\n", r));
                }
                content.push_str("\n");
            }
        } else {
            // Fallback for undocumented properties
            content.push_str(&format!("# {}\n\nA property in Android.bp\n\n", name));
        }
        
        // Add the value information
        self.add_value_info(&mut content, value);
        
        HoverContents::Markup(MarkupContent {
            kind: MarkupKind::Markdown,
            value: content,
        })
    }
    
    /// Generate markdown hover content for a variable
    fn create_variable_hover(&self, name: &str, value: &ValueType) -> HoverContents {
        let mut content = String::new();
        
        content.push_str(&format!("# {}\n\n", name));
        content.push_str("A variable in Android.bp\n\n");
        content.push_str("Variables allow reusing values across multiple modules in an Android.bp file.\n\n");
        
        // Add the value information
        self.add_value_info(&mut content, value);
        
        HoverContents::Markup(MarkupContent {
            kind: MarkupKind::Markdown,
            value: content,
        })
    }
    
    /// Add value information to hover content
    fn add_value_info(&self, content: &mut String, value: &ValueType) {
        match value {
            ValueType::String(ref value) => {
                content.push_str(&format!("**Current value:** `\"{}\"`\n", value));
            }
            ValueType::Bool(value) => {
                content.push_str(&format!("**Current value:** `{}`\n", value));
            }
            ValueType::Number(value) => {
                content.push_str(&format!("**Current value:** `{}`\n", value));
            }
            ValueType::List(items) => {
                let list_items: Vec<String> = items.iter().map(|item| {
                    match &item.node {
                        ValueType::String(s) => format!("\"{}\"", s),
                        ValueType::Number(n) => format!("{}", n),
                        ValueType::Bool(b) => format!("{}", b),
                        ValueType::List(_) => "[...]".to_string(),
                        _ => "...".to_string(),
                    }
                }).collect();
                
                content.push_str("**Current value:** \n```\n[\n    ");
                content.push_str(&list_items.join(",\n    "));
                content.push_str("\n]\n```\n");
            }
            _ => {}
        }
    }
} 