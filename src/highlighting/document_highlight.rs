use tower_lsp::{
    jsonrpc,
    lsp_types::{DocumentHighlight, DocumentHighlightKind, DocumentHighlightParams, Position, Range},
};

use crate::backend::Backend;

#[tower_lsp::async_trait]
pub trait DocumentHighlightProvider {
    async fn document_highlight(
        &self,
        params: DocumentHighlightParams,
    ) -> jsonrpc::Result<Option<Vec<DocumentHighlight>>>;
    
    fn find_token_highlights(&self, lines: &[&str], line: usize, character: usize) -> Option<Vec<DocumentHighlight>>;
    fn find_word_boundaries(&self, line: &str, position: usize) -> (usize, usize);
    fn is_identifier_char(&self, c: char) -> bool;
    fn is_word_boundary(&self, line: &str, position: usize) -> bool;
    fn is_punctuation_or_keyword(&self, token: &str) -> bool;
}

#[tower_lsp::async_trait]
impl DocumentHighlightProvider for Backend {
    async fn document_highlight(
        &self,
        params: DocumentHighlightParams,
    ) -> jsonrpc::Result<Option<Vec<DocumentHighlight>>> {
        let uri = params.text_document_position_params.text_document.uri;
        let position = params.text_document_position_params.position;

        if let Some(document) = self.documents.read().await.get(&uri) {
            // Use direct position-based highlighting
            let lines: Vec<&str> = document.text.lines().collect();
            let line = position.line as usize;
            
            if line < lines.len() {
                if let Some(highlights) = self.find_token_highlights(&lines, line, position.character as usize) {
                    return Ok(Some(highlights));
                }
            }
        }
        
        Ok(None)
    }
    
    /// Find token occurrences for highlighting
    fn find_token_highlights(&self, lines: &[&str], line: usize, character: usize) -> Option<Vec<DocumentHighlight>> {
        let current_line = lines[line];
        
        // Find the token boundaries
        let (token_start, token_end) = self.find_word_boundaries(current_line, character);
        
        if token_start < token_end {
            let token = &current_line[token_start..token_end];
            
            // Don't highlight very short tokens, punctuation, or keywords
            if token.len() > 1 && !self.is_punctuation_or_keyword(token) {
                let mut highlights = Vec::new();
                
                // Find and highlight all instances of this token
                for (line_idx, line_text) in lines.iter().enumerate() {
                    let mut start_idx = 0;
                    while let Some(idx) = line_text[start_idx..].find(token) {
                        let match_start = start_idx + idx;
                        let match_end = match_start + token.len();
                        
                        // Ensure it's a whole word match
                        let is_whole_word = self.is_word_boundary(line_text, match_start) && 
                                           self.is_word_boundary(line_text, match_end);
                        
                        if is_whole_word {
                            highlights.push(DocumentHighlight {
                                range: Range {
                                    start: Position {
                                        line: line_idx as u32,
                                        character: match_start as u32,
                                    },
                                    end: Position {
                                        line: line_idx as u32,
                                        character: match_end as u32,
                                    },
                                },
                                kind: Some(DocumentHighlightKind::TEXT),
                            });
                        }
                        start_idx = match_start + 1;
                    }
                }
                
                if !highlights.is_empty() {
                    return Some(highlights);
                }
            }
        }
        
        None
    }
    
    /// Find word boundaries in a line of text
    fn find_word_boundaries(&self, line: &str, position: usize) -> (usize, usize) {
        let chars: Vec<char> = line.chars().collect();
        if position >= chars.len() {
            return (0, 0);
        }
        
        // Skip if we're on a non-word character
        if !self.is_identifier_char(chars[position]) {
            return (0, 0);
        }
        
        // Find start of word
        let mut start = position;
        while start > 0 && self.is_identifier_char(chars[start - 1]) {
            start -= 1;
        }
        
        // Find end of word
        let mut end = position;
        while end < chars.len() && self.is_identifier_char(chars[end]) {
            end += 1;
        }
        
        (start, end)
    }
    
    /// Check if a character is part of an identifier
    fn is_identifier_char(&self, c: char) -> bool {
        c.is_alphanumeric() || c == '_'
    }
    
    /// Check if position is a word boundary
    fn is_word_boundary(&self, line: &str, position: usize) -> bool {
        let chars: Vec<char> = line.chars().collect();
        position == 0 || position == chars.len() || 
        (position < chars.len() && !self.is_identifier_char(chars[position])) ||
        (position > 0 && !self.is_identifier_char(chars[position - 1]))
    }
    
    /// Check if token is punctuation or a keyword
    fn is_punctuation_or_keyword(&self, token: &str) -> bool {
        match token {
            "{" | "}" | "(" | ")" | "[" | "]" | "," | ":" | ";" | "=" => true,
            "true" | "false" | "null" => true,
            _ => self.module_types.iter().any(|m| m == token)
        }
    }
} 