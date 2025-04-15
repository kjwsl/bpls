use tower_lsp::{
    jsonrpc,
    lsp_types::{DocumentSymbol, DocumentSymbolParams, DocumentSymbolResponse, Position, Range, SymbolKind},
};

use crate::{
    backend::Backend,
    parse::{
        ast_type::{Module, Property, Variable},
        parser::offset_to_position,
    },
};

#[tower_lsp::async_trait]
pub trait DocumentSymbolProvider {
    async fn document_symbol(
        &self,
        params: DocumentSymbolParams,
    ) -> jsonrpc::Result<Option<DocumentSymbolResponse>>;
    
    fn create_module_symbol(&self, document: &str, module: &crate::parse::ast_type::Spanned<Module>) -> DocumentSymbol;
    fn create_property_symbol(&self, document: &str, prop: &crate::parse::ast_type::Spanned<Property>) -> DocumentSymbol;
    fn create_variable_symbol(&self, document: &str, var: &crate::parse::ast_type::Spanned<Variable>) -> DocumentSymbol;
}

#[tower_lsp::async_trait]
impl DocumentSymbolProvider for Backend {
    async fn document_symbol(
        &self,
        params: DocumentSymbolParams,
    ) -> jsonrpc::Result<Option<DocumentSymbolResponse>> {
        let uri = params.text_document.uri;
        
        if let Some(document) = self.documents.read().await.get(&uri) {
            if let Some(ast) = &document.ast {
                let ast_node = ast.node.clone();
                let mut symbols = Vec::new();
                
                // Process variables
                for var in ast_node.variables {
                    symbols.push(self.create_variable_symbol(&document.text, &var));
                }
                
                // Process modules
                for module in ast_node.modules {
                    symbols.push(self.create_module_symbol(&document.text, &module));
                }
                
                return Ok(Some(DocumentSymbolResponse::Nested(symbols)));
            }
        }
        
        Ok(None)
    }
    
    /// Create a document symbol for a module
    fn create_module_symbol(&self, document: &str, module: &crate::parse::ast_type::Spanned<Module>) -> DocumentSymbol {
        let mod_start = offset_to_position(document, module.span.start);
        let mod_end = offset_to_position(document, module.span.end);
        let name = module.node.name.node.0.clone();
        
        // Create child symbols for properties
        let mut children = Vec::new();
        for prop in &module.node.properties {
            children.push(self.create_property_symbol(document, prop));
        }
        
        DocumentSymbol {
            name,
            detail: None,
            kind: SymbolKind::CLASS, // Using CLASS for modules
            deprecated: None,
            range: Range {
                start: Position {
                    line: mod_start.0 as u32,
                    character: mod_start.1 as u32,
                },
                end: Position {
                    line: mod_end.0 as u32,
                    character: mod_end.1 as u32,
                },
            },
            selection_range: Range {
                start: Position {
                    line: mod_start.0 as u32,
                    character: mod_start.1 as u32,
                },
                end: Position {
                    line: mod_end.0 as u32,
                    character: mod_end.1 as u32,
                },
            },
            children: Some(children),
            tags: None,
        }
    }
    
    /// Create a document symbol for a property
    fn create_property_symbol(&self, document: &str, prop: &crate::parse::ast_type::Spanned<Property>) -> DocumentSymbol {
        let prop_start = offset_to_position(document, prop.span.start);
        let prop_end = offset_to_position(document, prop.span.end);
        let prop_name = prop.node.name.node.0.clone();
        
        DocumentSymbol {
            name: prop_name,
            detail: None,
            kind: SymbolKind::PROPERTY,
            deprecated: None,
            range: Range {
                start: Position {
                    line: prop_start.0 as u32,
                    character: prop_start.1 as u32,
                },
                end: Position {
                    line: prop_end.0 as u32,
                    character: prop_end.1 as u32,
                },
            },
            selection_range: Range {
                start: Position {
                    line: prop_start.0 as u32,
                    character: prop_start.1 as u32,
                },
                end: Position {
                    line: prop_end.0 as u32,
                    character: prop_end.1 as u32,
                },
            },
            children: None,
            tags: None,
        }
    }
    
    /// Create a document symbol for a variable
    fn create_variable_symbol(&self, document: &str, var: &crate::parse::ast_type::Spanned<Variable>) -> DocumentSymbol {
        let var_start = offset_to_position(document, var.span.start);
        let var_end = offset_to_position(document, var.span.end);
        let name = var.node.name.node.0.clone();
        
        DocumentSymbol {
            name,
            detail: None,
            kind: SymbolKind::VARIABLE,
            deprecated: None,
            range: Range {
                start: Position {
                    line: var_start.0 as u32,
                    character: var_start.1 as u32,
                },
                end: Position {
                    line: var_end.0 as u32,
                    character: var_end.1 as u32,
                },
            },
            selection_range: Range {
                start: Position {
                    line: var_start.0 as u32,
                    character: var_start.1 as u32,
                },
                end: Position {
                    line: var_end.0 as u32,
                    character: var_end.1 as u32,
                },
            },
            children: None,
            tags: None,
        }
    }
} 