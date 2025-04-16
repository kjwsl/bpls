use tower_lsp::{
    jsonrpc,
    lsp_types::{DocumentFormattingParams, Position, Range, TextEdit},
};

use crate::backend::Backend;

#[tower_lsp::async_trait]
pub trait DocumentFormattingProvider {
    async fn formatting(&self, params: DocumentFormattingParams) -> jsonrpc::Result<Option<Vec<TextEdit>>>;
    fn format_android_bp(&self, content: &str) -> String;
}

#[tower_lsp::async_trait]
impl DocumentFormattingProvider for Backend {
    async fn formatting(&self, params: DocumentFormattingParams) -> jsonrpc::Result<Option<Vec<TextEdit>>> {
        let uri = params.text_document.uri;
        
        if let Some(document) = self.documents.read().await.get(&uri) {
            // Format the content
            let formatted = self.format_android_bp(&document.text);
            
            // Only return a text edit if the content actually changed
            if formatted != document.text {
                let text_edit = TextEdit {
                    range: Range {
                        start: Position {
                            line: 0,
                            character: 0,
                        },
                        end: Position {
                            line: document.text.lines().count() as u32,
                            character: 0,
                        },
                    },
                    new_text: formatted,
                };
                
                return Ok(Some(vec![text_edit]));
            }
        }
        
        Ok(None)
    }
    
    /// Formats an Android.bp file with proper indentation
    fn format_android_bp(&self, content: &str) -> String {
        let mut result = String::new();
        let mut indent_level: usize = 0;
        let indent = "    "; // 4 spaces per indent level
        
        for line in content.lines() {
            let trimmed = line.trim();
            
            // Decrease indent for closing braces
            if trimmed.starts_with('}') || trimmed.starts_with(']') {
                indent_level = indent_level.saturating_sub(1);
            }
            
            // Add the line with proper indentation
            if !trimmed.is_empty() {
                for _ in 0..indent_level {
                    result.push_str(indent);
                }
                result.push_str(trimmed);
                result.push('\n');
            } else if !result.is_empty() {
                // Add empty lines only if there's already content
                result.push('\n');
            }
            
            // Increase indent after opening braces
            if trimmed.ends_with('{') || trimmed.ends_with('[') {
                indent_level += 1;
            }
        }
        
        // Remove trailing newline if present
        if result.ends_with('\n') {
            result.pop();
        }
        
        result
    }
} 
