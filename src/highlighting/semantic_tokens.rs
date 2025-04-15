use tower_lsp::{
    jsonrpc,
    lsp_types::{SemanticToken, SemanticTokensParams, SemanticTokensResult},
};

use crate::backend::Backend;

#[tower_lsp::async_trait]
pub trait SemanticTokensProvider {
    async fn semantic_tokens_full(
        &self,
        params: SemanticTokensParams,
    ) -> jsonrpc::Result<Option<SemanticTokensResult>>;
    
    fn tokenize_document(&self, document: &str) -> Vec<SemanticToken>;
    fn find_module_tokens(&self, line: &str, line_idx: usize, indent: usize, tokens: &mut Vec<(usize, usize, usize, u32)>);
    fn find_property_tokens(&self, line: &str, line_idx: usize, indent: usize, tokens: &mut Vec<(usize, usize, usize, u32)>);
    fn find_string_tokens(&self, line: &str, line_idx: usize, indent: usize, tokens: &mut Vec<(usize, usize, usize, u32)>);
    fn find_number_tokens(&self, line: &str, line_idx: usize, indent: usize, tokens: &mut Vec<(usize, usize, usize, u32)>);
    fn find_boolean_tokens(&self, line: &str, line_idx: usize, indent: usize, tokens: &mut Vec<(usize, usize, usize, u32)>);
    fn convert_to_semantic_tokens(&self, tokens: Vec<(usize, usize, usize, u32)>) -> Vec<SemanticToken>;
}

#[tower_lsp::async_trait]
impl SemanticTokensProvider for Backend {
    async fn semantic_tokens_full(
        &self,
        params: SemanticTokensParams,
    ) -> jsonrpc::Result<Option<SemanticTokensResult>> {
        let uri = params.text_document.uri;
        
        if let Some(document) = self.documents.read().await.get(&uri) {
            // Use the text-based tokenizer approach
            let tokens = self.tokenize_document(&document.text);
            
            if !tokens.is_empty() {
                return Ok(Some(SemanticTokensResult::Tokens(
                    tower_lsp::lsp_types::SemanticTokens {
                        result_id: None,
                        data: tokens,
                    },
                )));
            }
        }
        
        Ok(None)
    }
    
    /// Tokenize a document for semantic highlighting
    fn tokenize_document(&self, document: &str) -> Vec<SemanticToken> {
        let lines: Vec<&str> = document.lines().collect();
        
        // First, collect all tokens in absolute position
        let mut all_tokens = Vec::new();
        
        // Create a simple buffer-based tokenizer
        for (line_idx, line) in lines.iter().enumerate() {
            // Tokenize each line
            let trimmed_line = line.trim_start();
            let indent = line.len() - trimmed_line.len();
            
            // Find module types (at start of line)
            self.find_module_tokens(trimmed_line, line_idx, indent, &mut all_tokens);
            
            // Find property names
            self.find_property_tokens(trimmed_line, line_idx, indent, &mut all_tokens);
            
            // Find string literals
            self.find_string_tokens(trimmed_line, line_idx, indent, &mut all_tokens);
            
            // Find numbers
            self.find_number_tokens(trimmed_line, line_idx, indent, &mut all_tokens);
            
            // Find booleans
            self.find_boolean_tokens(trimmed_line, line_idx, indent, &mut all_tokens);
        }
        
        // Sort tokens by line and character
        all_tokens.sort_by_key(|t| (t.0, t.1));
        
        // Convert to LSP deltas
        self.convert_to_semantic_tokens(all_tokens)
    }
    
    /// Find module type tokens in a line
    fn find_module_tokens(&self, line: &str, line_idx: usize, indent: usize, tokens: &mut Vec<(usize, usize, usize, u32)>) {
        // Simple heuristic: module names are at the start of a line
        for module_type in &self.module_types {
            if line.starts_with(module_type) {
                let next_char_idx = module_type.len();
                if next_char_idx < line.len() {
                    let next_char = line.chars().nth(next_char_idx).unwrap();
                    if next_char == ' ' || next_char == '{' {
                        // This is a module type!
                        tokens.push((
                            line_idx,            // line
                            indent,              // start character
                            module_type.len(),   // length
                            0                    // token type (KEYWORD)
                        ));
                    }
                }
            }
        }
    }
    
    /// Find property name tokens in a line
    fn find_property_tokens(&self, line: &str, line_idx: usize, indent: usize, tokens: &mut Vec<(usize, usize, usize, u32)>) {
        // Property names end with a colon
        for (idx, part) in line.split_whitespace().enumerate() {
            if part.ends_with(':') && idx > 0 {
                let name = &part[0..part.len()-1];
                
                // Get the start position of this token
                if let Some(token_start) = line.find(part) {
                    tokens.push((
                        line_idx,               // line
                        indent + token_start,   // start character
                        name.len() + 1,         // length (including colon)
                        1                       // token type (PROPERTY)
                    ));
                }
            }
        }
    }
    
    /// Find string literals in a line
    fn find_string_tokens(&self, line: &str, line_idx: usize, indent: usize, tokens: &mut Vec<(usize, usize, usize, u32)>) {
        let mut pos = 0;
        while let Some(start) = line[pos..].find('"') {
            let string_start = pos + start;
            if let Some(end) = line[string_start+1..].find('"') {
                let string_end = string_start + 1 + end;
                let token_start = indent + string_start;
                let token_length = string_end - string_start + 1;
                
                tokens.push((
                    line_idx,        // line
                    token_start,     // start character
                    token_length,    // length
                    2                // token type (STRING)
                ));
                
                pos = string_end + 1;
            } else {
                break;
            }
        }
    }
    
    /// Find number literals in a line
    fn find_number_tokens(&self, line: &str, line_idx: usize, indent: usize, tokens: &mut Vec<(usize, usize, usize, u32)>) {
        for part in line.split_whitespace() {
            if part.chars().all(|c| c.is_digit(10) || c == '.') && part.chars().any(|c| c.is_digit(10)) {
                if let Some(token_start) = line.find(part) {
                    tokens.push((
                        line_idx,               // line
                        indent + token_start,   // start character
                        part.len(),             // length
                        3                       // token type (NUMBER)
                    ));
                }
            }
        }
    }
    
    /// Find boolean literals in a line
    fn find_boolean_tokens(&self, line: &str, line_idx: usize, indent: usize, tokens: &mut Vec<(usize, usize, usize, u32)>) {
        for boolean in ["true", "false"] {
            let mut pos = 0;
            while let Some(idx) = line[pos..].find(boolean) {
                let bool_start = pos + idx;
                let token_start = indent + bool_start;
                
                // Check if it's a full token
                let is_token_start = bool_start == 0 || 
                    !line.chars().nth(bool_start - 1).map_or(false, |c| c.is_alphanumeric() || c == '_');
                
                let is_token_end = bool_start + boolean.len() >= line.len() || 
                    !line.chars().nth(bool_start + boolean.len()).map_or(false, |c| c.is_alphanumeric() || c == '_');
                
                if is_token_start && is_token_end {
                    tokens.push((
                        line_idx,        // line
                        token_start,     // start character
                        boolean.len(),   // length
                        4                // token type (TYPE)
                    ));
                }
                
                pos = bool_start + 1;
            }
        }
    }
    
    /// Convert absolute token positions to semantic token deltas
    fn convert_to_semantic_tokens(&self, tokens: Vec<(usize, usize, usize, u32)>) -> Vec<SemanticToken> {
        let mut result = Vec::with_capacity(tokens.len());
        let mut prev_line = 0;
        let mut prev_start = 0;
        
        for (i, (line, start, length, token_type)) in tokens.iter().enumerate() {
            let delta_line = if i == 0 { *line as u32 } else { *line as u32 - prev_line };
            let delta_start = if delta_line == 0 { *start as u32 - prev_start } else { *start as u32 };
            
            result.push(SemanticToken {
                delta_line,
                delta_start,
                length: *length as u32,
                token_type: *token_type,
                token_modifiers_bitset: 0,
            });
            
            prev_line = *line as u32;
            prev_start = *start as u32;
        }
        
        result
    }
} 