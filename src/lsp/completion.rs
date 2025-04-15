use tower_lsp::{
    jsonrpc,
    lsp_types::{
        CompletionItem, CompletionItemKind, CompletionList, CompletionParams, CompletionResponse,
        Documentation, Position,
    },
};

use crate::{
    backend::Backend,
    documentation::{get_module_doc, get_property_doc},
};

#[tower_lsp::async_trait]
pub trait CompletionProvider {
    async fn completion(&self, params: CompletionParams) -> jsonrpc::Result<Option<CompletionResponse>>;
    
    fn create_module_completions(&self) -> Vec<CompletionItem>;
    fn create_property_completions(&self) -> Vec<CompletionItem>;
    fn find_current_module_type(&self, text: &str, position: Position) -> Option<String>;
    fn create_property_completions_for_module(&self, module_type: Option<String>) -> Vec<CompletionItem>;
    fn is_inside_module_block(&self, text: &str, position: Position) -> bool;
}

#[tower_lsp::async_trait]
impl CompletionProvider for Backend {
    async fn completion(&self, params: CompletionParams) -> jsonrpc::Result<Option<CompletionResponse>> {
        let uri = params.text_document_position.text_document.uri;
        let position = params.text_document_position.position;

        if let Some(document) = self.documents.read().await.get(&uri) {
            // Lazy initialization of completion items
            let module_completions = self.create_module_completions();
            
            // Determine context for appropriate completions
            let is_inside_module = self.is_inside_module_block(&document.text, position);
            
            // Get the current line
            let current_line = document.text.lines()
                .nth(position.line as usize)
                .unwrap_or("");
            
            // Determine what completions to show based on context
            if is_inside_module {
                // Inside a module block, suggest property names
                // First find the current module type
                let current_module_type = self.find_current_module_type(&document.text, position);
                let property_completions = self.create_property_completions_for_module(current_module_type);
                
                return Ok(Some(CompletionResponse::List(CompletionList {
                    is_incomplete: false,
                    items: property_completions,
                })));
            } else if current_line.contains(":") {
                // After a colon, might be a property value
                return Ok(Some(CompletionResponse::List(CompletionList {
                    is_incomplete: false,
                    items: self.create_property_completions(),
                })));
            } else {
                // At the start of a line or elsewhere, suggest module types
                return Ok(Some(CompletionResponse::List(CompletionList {
                    is_incomplete: false,
                    items: module_completions,
                })));
            }
        }
        
        Ok(None)
    }
    
    /// Creates module completion items with documentation
    fn create_module_completions(&self) -> Vec<CompletionItem> {
        let mut completions = Vec::with_capacity(self.module_types.len());
        
        for module_name in &self.module_types {
            if let Some(doc_info) = get_module_doc(module_name) {
                completions.push(CompletionItem {
                    label: module_name.clone(),
                    kind: Some(CompletionItemKind::CLASS),
                    detail: Some(doc_info.short_desc.clone()),
                    documentation: Some(Documentation::String(
                        doc_info.detailed_desc.clone().unwrap_or_default()
                    )),
                    ..Default::default()
                });
            } else {
                // Fallback for undocumented modules
                completions.push(CompletionItem {
                    label: module_name.clone(),
                    kind: Some(CompletionItemKind::CLASS),
                    detail: Some(format!("A {} module", module_name)),
                    ..Default::default()
                });
            }
        }
        
        completions
    }
    
    /// Creates property completion items with documentation
    fn create_property_completions(&self) -> Vec<CompletionItem> {
        let mut completions = Vec::with_capacity(self.property_names.len());
        
        for prop_name in &self.property_names {
            if let Some(doc_info) = get_property_doc(prop_name) {
                completions.push(CompletionItem {
                    label: prop_name.clone(),
                    kind: Some(CompletionItemKind::PROPERTY),
                    detail: Some(doc_info.short_desc.clone()),
                    documentation: Some(Documentation::String(
                        doc_info.detailed_desc.clone().unwrap_or_default()
                    )),
                    insert_text: Some(format!("{}: ", prop_name)),
                    ..Default::default()
                });
            } else {
                // Fallback for undocumented properties
                completions.push(CompletionItem {
                    label: prop_name.clone(),
                    kind: Some(CompletionItemKind::PROPERTY),
                    detail: Some(format!("A {} property", prop_name)),
                    insert_text: Some(format!("{}: ", prop_name)),
                    ..Default::default()
                });
            }
        }
        
        completions
    }
    
    /// Check if the cursor is inside a module block by counting braces
    fn is_inside_module_block(&self, document: &str, position: Position) -> bool {
        let lines: Vec<&str> = document.lines().collect();
        let current_line = position.line as usize;
        
        if current_line >= lines.len() {
            return false;
        }
        
        let line_content = lines[current_line];
        
        // First, check if the current line has an opening brace and no closing brace
        if line_content.contains('{') && !line_content.contains('}') {
            return true;
        } 
        
        if line_content.trim().is_empty() || line_content.contains(':') {
            // Count braces from the beginning of the file to the current line
            let mut brace_count = 0;
            
            for line_idx in 0..=current_line {
                if line_idx < lines.len() {
                    let line = lines[line_idx];
                    for c in line.chars() {
                        if c == '{' {
                            brace_count += 1;
                        } else if c == '}' {
                            brace_count -= 1;
                        }
                    }
                }
            }
            
            // If we have more opening braces than closing braces, we're inside a module block
            return brace_count > 0;
        }
        
        false
    }

    /// Find the current module type at the given position
    fn find_current_module_type(&self, text: &str, position: Position) -> Option<String> {
        let lines: Vec<&str> = text.lines().collect();
        let mut current_line = position.line as usize;
        
        // Search backwards from current position to find the module declaration
        while current_line > 0 {
            let line = lines[current_line];
            for module_type in &self.module_types {
                if line.trim().starts_with(module_type) {
                    return Some(module_type.clone());
                }
            }
            current_line -= 1;
        }
        
        None
    }

    /// Create property completions filtered by module type compatibility
    fn create_property_completions_for_module(&self, module_type: Option<String>) -> Vec<CompletionItem> {
        let mut completions = Vec::new();
        
        for prop_name in &self.property_names {
            if let Some(doc_info) = get_property_doc(prop_name) {
                // Check if this property is compatible with the current module type
                if let Some(module_type) = &module_type {
                    if let Some(compatibility) = &doc_info.compatibility {
                        // Special case: "*" means compatible with all module types
                        if compatibility == "*" {
                            // Always include properties with wildcard compatibility
                        } else if !compatibility.split(", ").any(|m| m == module_type) {
                            continue; // Skip incompatible properties
                        }
                    }
                }
                
                completions.push(CompletionItem {
                    label: prop_name.clone(),
                    kind: Some(CompletionItemKind::PROPERTY),
                    detail: Some(doc_info.short_desc.clone()),
                    documentation: Some(Documentation::String(
                        doc_info.detailed_desc.clone().unwrap_or_default()
                    )),
                    insert_text: Some(format!("{}: ", prop_name)),
                    ..Default::default()
                });
            } else {
                // Fallback for undocumented properties
                completions.push(CompletionItem {
                    label: prop_name.clone(),
                    kind: Some(CompletionItemKind::PROPERTY),
                    detail: Some(format!("A {} property", prop_name)),
                    insert_text: Some(format!("{}: ", prop_name)),
                    ..Default::default()
                });
            }
        }
        
        completions
    }
} 