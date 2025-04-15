use std::{collections::HashMap, sync::Arc};

use tokio::sync::RwLock;
use tower_lsp::{
    jsonrpc,
    lsp_types::{
        self, CompletionItem, CompletionItemKind, CompletionList, CompletionParams,
        CompletionResponse, Diagnostic, DiagnosticSeverity,
        DidChangeTextDocumentParams, DidOpenTextDocumentParams, DocumentFormattingParams,
        DocumentSymbol, DocumentSymbolParams, DocumentSymbolResponse, Hover, HoverContents, 
        HoverParams, HoverProviderCapability, InitializeParams, InitializeResult, 
        MarkedString, MessageType, Position, Range, SemanticToken, SemanticTokenType, 
        SemanticTokenModifier, SemanticTokensFullOptions, SemanticTokensLegend, 
        SemanticTokensOptions, SemanticTokensParams, SemanticTokensResult, 
        ServerCapabilities, ServerInfo, SymbolKind, TextEdit, Url, MarkupContent, MarkupKind,
        DocumentHighlight, DocumentHighlightParams, DocumentHighlightKind,
    },
};

use crate::documentation::{get_module_doc, get_property_doc};
use crate::parse::{
    ast_type::{AndroidBp, Spanned, TokenType, ValueType, Span},
    parser::{find_by_position, offset_to_position, parse_bp_file, position_to_offset},
};

/// Represents a document in the workspace
#[derive(Clone)]
struct Document {
    text: String,
    ast: Option<Spanned<AndroidBp>>,
}

impl Document {
    fn new(text: String, ast: Option<Spanned<AndroidBp>>) -> Self {
        Self { text, ast }
    }
    
    fn update(&mut self, text: String) -> Result<(), String> {
        match parse_bp_file(&text) {
            Ok(ast) => {
                self.text = text;
                self.ast = Some(ast);
                Ok(())
            },
            Err(e) => Err(format!("Parse error: {}", e)),
        }
    }
}

type DocumentMap = Arc<RwLock<HashMap<Url, Document>>>;

/// Android.bp Language Server implementation
pub struct Backend {
    client: tower_lsp::Client,
    documents: DocumentMap,
    /// Module types supported by the language server
    module_types: Vec<String>,
    /// Property names supported by the language server
    property_names: Vec<String>,
}

impl Backend {
    pub fn new(client: tower_lsp::Client) -> Self {
        Self {
            client,
            documents: Arc::new(RwLock::new(HashMap::new())),
            module_types: vec![
                "cc_binary".to_string(),
                "cc_library".to_string(),
                "cc_library_shared".to_string(),
                "cc_library_static".to_string(),
                "android_app".to_string(),
                "java_library".to_string(),
                "prebuilt_etc".to_string(),
                "android_library".to_string(),
                "cc_test".to_string(),
                "cc_defaults".to_string(),
                "filegroup".to_string(),
                "apex".to_string(),
                "android_app_certificate".to_string(),
                "sh_binary".to_string(),
                "cc_genrule".to_string(),
                "genrule".to_string(),
                "java_test".to_string(),
                "java_defaults".to_string(),
                "soong_namespace".to_string(),
                "java_library_static".to_string(),
                "python_binary_host".to_string(),
                "python_library_host".to_string(),
                "android_test".to_string(),
                "bazel_module".to_string(),
            ],
            property_names: vec![
                "name".to_string(),
                "srcs".to_string(),
                "vendor".to_string(),
                "shared_libs".to_string(), 
                "static_libs".to_string(),
                "local_include_dirs".to_string(),
                "export_include_dirs".to_string(), 
                "cflags".to_string(),
                "defaults".to_string(),
                "host_supported".to_string(),
                "device_supported".to_string(), 
                "installable".to_string(),
                "cpp_std".to_string(),
                "c_std".to_string(),
                "sdk_version".to_string(),
                "min_sdk_version".to_string(), 
                "resource_dirs".to_string(),
                "manifest".to_string(),
                "certificate".to_string(),
                "stem".to_string(),
                "system_ext_specific".to_string(),
                "product_specific".to_string(),
                "whole_static_libs".to_string(),
                "rtti".to_string(),
                "stl".to_string(),
                "sanitize".to_string(),
                "apex_available".to_string(),
                "java_resources".to_string(),
                "java_resource_dirs".to_string(),
                "proto".to_string(),
                "optimize".to_string(),
                "tidy".to_string(),
                "strip".to_string(),
                "required".to_string(),
                "init_rc".to_string(),
                "vintf_fragments".to_string(),
                "native_coverage".to_string(),
                "coverage".to_string(),
                "owner".to_string(),
            ],
        }
    }
    
    /// Formats an Android.bp file with proper indentation
    fn format_android_bp(&self, content: &str) -> String {
        let mut result = String::new();
        let mut indent_level: usize = 0;
        let indent = "    "; // 4 spaces per indent level
        
        for line in content.lines() {
            let trimmed = line.trim();
            
            // Decrease indent for closing braces
            if trimmed.starts_with('}') {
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
            if trimmed.ends_with('{') {
                indent_level += 1;
            }
        }
        
        // Remove trailing newline if present
        if result.ends_with('\n') {
            result.pop();
        }
        
        result
    }
    
    /// Create a diagnostic for a parse error
    fn create_parse_error_diagnostic(&self, error: &str) -> Diagnostic {
        Diagnostic {
            range: Range {
                start: Position {
                    line: 0,
                    character: 0,
                },
                end: Position {
                    line: 0,
                    character: 0,
                },
            },
            severity: Some(DiagnosticSeverity::ERROR),
            code: None,
            code_description: None,
            source: Some("bpls".to_string()),
            message: format!("Parse error: {}", error),
            related_information: None,
            tags: None,
            data: None,
        }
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
    
    /// Creates module completion items with documentation
    fn create_module_completions(&self) -> Vec<CompletionItem> {
        let mut completions = Vec::with_capacity(self.module_types.len());
        
        for module_name in &self.module_types {
            if let Some(doc_info) = get_module_doc(module_name) {
                completions.push(CompletionItem {
                    label: module_name.clone(),
                    kind: Some(CompletionItemKind::CLASS),
                    detail: Some(doc_info.short_desc.clone()),
                    documentation: Some(lsp_types::Documentation::String(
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
                    documentation: Some(lsp_types::Documentation::String(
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
    
    /// Create a document symbol for a variable
    fn create_variable_symbol(&self, document: &str, var: &Spanned<crate::parse::ast_type::Variable>) -> DocumentSymbol {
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
    
    /// Create a document symbol for a module
    fn create_module_symbol(&self, document: &str, module: &Spanned<crate::parse::ast_type::Module>) -> DocumentSymbol {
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
    fn create_property_symbol(&self, document: &str, prop: &Spanned<crate::parse::ast_type::Property>) -> DocumentSymbol {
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

#[tower_lsp::async_trait]
impl tower_lsp::LanguageServer for Backend {
    async fn initialize(&self, _params: InitializeParams) -> jsonrpc::Result<InitializeResult> {
        // Define the semantic token types we'll support
        let token_types = vec![
            SemanticTokenType::KEYWORD,    // Module types like cc_binary, cc_library
            SemanticTokenType::PROPERTY,   // Property names like name, srcs
            SemanticTokenType::STRING,     // String literals
            SemanticTokenType::NUMBER,     // Number literals
            SemanticTokenType::TYPE,       // Boolean literals (using TYPE since BOOLEAN doesn't exist)
            SemanticTokenType::VARIABLE,   // Variables
        ];
        
        // Define token modifiers (we don't use any in this simple implementation)
        let token_modifiers = vec![
            SemanticTokenModifier::READONLY,
        ];
        
        let capabilities = ServerCapabilities {
            text_document_sync: Some(lsp_types::TextDocumentSyncCapability::Options(
                lsp_types::TextDocumentSyncOptions {
                    open_close: Some(true),
                    change: Some(lsp_types::TextDocumentSyncKind::FULL),
                    ..Default::default()
                },
            )),
            hover_provider: Some(HoverProviderCapability::Simple(true)),
            completion_provider: Some(lsp_types::CompletionOptions {
                resolve_provider: Some(true),
                trigger_characters: Some(vec![":".to_string(), "=".to_string()]),
                ..Default::default()
            }),
            document_symbol_provider: Some(lsp_types::OneOf::Left(true)),
            document_highlight_provider: Some(lsp_types::OneOf::Left(true)),
            semantic_tokens_provider: Some(
                lsp_types::SemanticTokensServerCapabilities::SemanticTokensOptions(
                    SemanticTokensOptions {
                        legend: SemanticTokensLegend {
                            token_types,
                            token_modifiers,
                        },
                        full: Some(SemanticTokensFullOptions::Bool(true)),
                        range: None,
                        ..Default::default()
                    },
                ),
            ),
            document_formatting_provider: Some(lsp_types::OneOf::Left(true)),
            ..Default::default()
        };
        
        let server_info = ServerInfo {
            name: "Bpls".to_string(),
            version: Some("1.0".to_string()),
        };

        Ok(InitializeResult {
            capabilities,
            server_info: Some(server_info),
        })
    }

    async fn shutdown(&self) -> jsonrpc::Result<()> {
        Ok(())
    }

    // LSP implementation methods follow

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

    async fn completion(&self, params: CompletionParams) -> jsonrpc::Result<Option<CompletionResponse>> {
        let uri = params.text_document_position.text_document.uri;
        let position = params.text_document_position.position;

        if let Some(document) = self.documents.read().await.get(&uri) {
            // Lazy initialization of completion items
            let module_completions = self.create_module_completions();
            let property_completions = self.create_property_completions();
            
            // Determine context for appropriate completions
            let is_inside_module = self.is_inside_module_block(&document.text, position);
            
            // Get the current line
            let current_line = document.text.lines()
                .nth(position.line as usize)
                .unwrap_or("");
            
            // Determine what completions to show based on context
            if is_inside_module {
                // Inside a module block, suggest property names
                return Ok(Some(CompletionResponse::List(CompletionList {
                    is_incomplete: false,
                    items: property_completions,
                })));
            } else if current_line.contains(":") {
                // After a colon, might be a property value
                return Ok(Some(CompletionResponse::List(CompletionList {
                    is_incomplete: false,
                    items: property_completions,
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

    async fn hover(&self, params: HoverParams) -> jsonrpc::Result<Option<Hover>> {
        let uri = params.text_document_position_params.text_document.uri;
        let position = params.text_document_position_params.position;

        if let Some(document) = self.documents.read().await.get(&uri) {
            if let Some(ast) = &document.ast {
                let offset = position_to_offset(&document.text, position.line as usize, position.character as usize);
                
                // Direct use of the already parsed AST instead of trying to rewrap it
                let node_ref = &ast.node;
                
                // We need to search through the parsed AST ourselves since find_by_position has 
                // type compatibility issues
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

    async fn did_open(&self, params: DidOpenTextDocumentParams) {
        let text = params.text_document.text;
        let uri = params.text_document.uri.clone();

        match parse_bp_file(&text) {
            Ok(ast) => {
                // Store the document with parsed AST
                self.documents.write().await.insert(
                    uri.clone(), 
                    Document::new(text, Some(ast))
                );
                
                // Clear diagnostics since file is valid
                self.client
                    .publish_diagnostics(uri, Vec::new(), None)
                    .await;
            }
            Err(e) => {
                // Store the document without AST
                self.documents.write().await.insert(
                    uri.clone(), 
                    Document::new(text, None)
                );
                
                // Report diagnostics for the parse error
                let diagnostic = self.create_parse_error_diagnostic(&e.to_string());
                self.client
                    .publish_diagnostics(uri.clone(), vec![diagnostic], None)
                    .await;
                
                self.client
                    .log_message(
                        MessageType::ERROR,
                        format!("Error parsing bp file: {:?}", e),
                    )
                    .await;
                eprintln!("Error parsing bp file: {:?}", e);
            }
        };
    }

    async fn did_change(&self, params: DidChangeTextDocumentParams) {
        let uri = params.text_document.uri.clone();
        let text = params.content_changes[0].text.clone();
        
        // Update existing document
        if let Some(document) = self.documents.write().await.get_mut(&uri) {
            match document.update(text) {
                Ok(_) => {
                    // Clear diagnostics since file is valid
                    self.client
                        .publish_diagnostics(uri, Vec::new(), None)
                        .await;
                }
                Err(e) => {
                    // Report diagnostics for the parse error
                    let diagnostic = self.create_parse_error_diagnostic(&e);
                    self.client
                        .publish_diagnostics(uri.clone(), vec![diagnostic], None)
                        .await;
                    
                    self.client
                        .log_message(
                            MessageType::ERROR,
                            format!("Error parsing bp file: {}", e),
                        )
                        .await;
                    eprintln!("Error parsing bp file: {}", e);
                }
            }
        }
    }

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
                    lsp_types::SemanticTokens {
                        result_id: None,
                        data: tokens,
                    },
                )));
            }
        }
        
        Ok(None)
    }
}
