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

type DocumentMap = HashMap<Url, (String, Spanned<AndroidBp>)>;
pub struct Backend {
    client: tower_lsp::Client,
    documents: Arc<RwLock<DocumentMap>>,
}

impl Backend {
    pub fn new(client: tower_lsp::Client) -> Self {
        Self {
            client,
            documents: Arc::new(RwLock::new(HashMap::new())),
        }
    }
    
    // Helper for formatting Android.bp files
    fn format_android_bp(&self, content: &str) -> String {
        // A simple formatter for Android.bp files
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
    
    async fn formatting(&self, params: DocumentFormattingParams) -> jsonrpc::Result<Option<Vec<TextEdit>>> {
        let uri = params.text_document.uri;
        
        if let Some((content, _)) = self.documents.read().await.get(&uri) {
            // Format the content
            let formatted = self.format_android_bp(content);
            
            // Only return a text edit if the content actually changed
            if formatted != *content {
                let text_edit = TextEdit {
                    range: Range {
                        start: Position {
                            line: 0,
                            character: 0,
                        },
                        end: Position {
                            line: content.lines().count() as u32,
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

        if let Some((doc, bp)) = self.documents.read().await.get(&uri) {
            let offset = position_to_offset(doc, position.line as usize, position.character as usize);
            
            // Create module and property completions using our documentation repository
            let mut module_types = Vec::new();
            let mut property_names = Vec::new();
            
            // Add module completions - now using the documentation repository
            for module_name in &["cc_binary", "cc_library", "cc_library_shared", "cc_library_static", 
                              "android_app", "java_library", "prebuilt_etc", "android_library",
                              "cc_test", "cc_defaults", "filegroup", "apex", "android_app_certificate",
                              "sh_binary", "cc_genrule", "genrule", "java_test", "java_defaults",
                              "soong_namespace", "java_library_static", "python_binary_host",
                              "python_library_host", "android_test", "bazel_module"] {
                if let Some(doc_info) = get_module_doc(module_name) {
                    module_types.push(CompletionItem {
                        label: module_name.to_string(),
                        kind: Some(CompletionItemKind::CLASS),
                        detail: Some(doc_info.short_desc.clone()),
                        documentation: Some(lsp_types::Documentation::String(
                            doc_info.detailed_desc.clone().unwrap_or_default()
                        )),
                        ..Default::default()
                    });
                } else {
                    // Fallback for undocumented modules
                    module_types.push(CompletionItem {
                        label: module_name.to_string(),
                        kind: Some(CompletionItemKind::CLASS),
                        detail: Some(format!("A {} module", module_name)),
                        ..Default::default()
                    });
                }
            }
            
            // Add property completions - now using the documentation repository
            for prop_name in &["name", "srcs", "vendor", "shared_libs", "static_libs", 
                               "local_include_dirs", "export_include_dirs", "cflags", 
                               "defaults", "host_supported", "device_supported", "installable",
                               "cpp_std", "c_std", "sdk_version", "min_sdk_version", "resource_dirs",
                               "manifest", "certificate", "stem", "system_ext_specific", 
                               "product_specific", "whole_static_libs", "rtti", "stl", "sanitize",
                               "apex_available", "java_resources", "java_resource_dirs", "proto",
                               "optimize", "tidy", "strip", "required", "init_rc", "vintf_fragments",
                               "native_coverage", "coverage", "owner"] {
                if let Some(doc_info) = get_property_doc(prop_name) {
                    property_names.push(CompletionItem {
                        label: prop_name.to_string(),
                        kind: Some(CompletionItemKind::PROPERTY),
                        detail: Some(doc_info.short_desc.clone()),
                        documentation: Some(lsp_types::Documentation::String(
                            doc_info.detailed_desc.clone().unwrap_or_default()
                        )),
                        insert_text: Some(format!("{}: ", prop_name)), // Add colon and space for easier input
                        ..Default::default()
                    });
                } else {
                    // Fallback for undocumented properties
                    property_names.push(CompletionItem {
                        label: prop_name.to_string(),
                        kind: Some(CompletionItemKind::PROPERTY),
                        detail: Some(format!("A {} property", prop_name)),
                        insert_text: Some(format!("{}: ", prop_name)), // Add colon and space for easier input
                        ..Default::default()
                    });
                }
            }
            
            // Get the current line and content up to the cursor
            let current_line = position.line as usize;
            let lines: Vec<&str> = doc.lines().collect();
            let line_content = if current_line < lines.len() { lines[current_line] } else { "" };
            
            // Check if we're inside a module block by counting open/close braces
            let is_inside_module_block = {
                // First, check if the current line has an opening brace and no closing brace
                if line_content.contains('{') && !line_content.contains('}') {
                    true
                } else if line_content.trim().is_empty() || line_content.contains(':') {
                    // If the current line is empty or contains a colon, we need to look at line context
                    let mut brace_count = 0;
                    
                    // Count braces from the beginning of the file to the current line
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
                    brace_count > 0
                } else {
                    false
                }
            };
            
            // Determine what completions to show based on context
            if is_inside_module_block {
                // Inside a module block, suggest property names
                return Ok(Some(CompletionResponse::List(CompletionList {
                    is_incomplete: false,
                    items: property_names,
                })));
            } else if line_content.contains(":") {
                // After a colon but not in a module block, might be a property value
                // This was in the original code, keeping it for compatibility
                return Ok(Some(CompletionResponse::List(CompletionList {
                    is_incomplete: false,
                    items: property_names,
                })));
            } else {
                // At the start of a line or elsewhere, suggest module types
                return Ok(Some(CompletionResponse::List(CompletionList {
                    is_incomplete: false,
                    items: module_types,
                })));
            }
        }
        
        Ok(None)
    }

    async fn shutdown(&self) -> jsonrpc::Result<()> {
        Ok(())
    }

    async fn hover(&self, params: HoverParams) -> jsonrpc::Result<Option<Hover>> {
        let uri = params.text_document_position_params.text_document.uri;
        let position = params.text_document_position_params.position;

        if let Some((doc, bp)) = self.documents.read().await.get(&uri) {
            let offset =
                position_to_offset(doc, position.line as usize, position.character as usize);
            let span = bp.span;
            let bp = bp.clone().unwrap();
            if let Some(spanned_token) = find_by_position(Spanned::new(&bp.into(), span), offset) {
                let start = offset_to_position(doc, spanned_token.span.start);
                let end = offset_to_position(doc, spanned_token.span.end);
                let range = Range {
                    start: Position {
                        line: start.0 as u32,
                        character: start.1 as u32,
                    },
                    end: lsp_types::Position {
                        line: end.0 as u32,
                        character: end.1 as u32,
                    },
                };

                let contents = match spanned_token.node {
                    TokenType::Module(module) => {
                        let name = module.name.node.0.clone();
                        
                        // Get documentation from our documentation module
                        if let Some(doc_info) = get_module_doc(&name) {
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
                    TokenType::Property(prop) => {
                        let name = prop.name.node.0.clone();
                        
                        // Get documentation from our documentation module
                        if let Some(doc_info) = get_property_doc(&name) {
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
                            
                            // Add the value information after documentation
                            match prop.value.node {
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
                            
                            HoverContents::Markup(MarkupContent {
                                kind: MarkupKind::Markdown,
                                value: content,
                            })
                        } else {
                            // Fallback for undocumented properties
                            let mut content = format!("# {}\n\nA property in Android.bp\n\n", name);
                            
                            // Add the value information for undocumented properties too
                            match prop.value.node {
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
                            
                            HoverContents::Markup(MarkupContent {
                                kind: MarkupKind::Markdown,
                                value: content,
                            })
                        }
                    }
                    TokenType::Variable(var) => {
                        let name = var.name.node.0;
                        let mut content = String::new();
                        
                        content.push_str(&format!("# {}\n\n", name));
                        content.push_str("A variable in Android.bp\n\n");
                        content.push_str("Variables allow reusing values across multiple modules in an Android.bp file.\n\n");
                        
                        match var.value.node {
                            ValueType::String(ref value) => {
                                content.push_str(&format!("**Value:** `\"{}\"`\n", value));
                            }
                            ValueType::Bool(value) => {
                                content.push_str(&format!("**Value:** `{}`\n", value));
                            }
                            ValueType::Number(value) => {
                                content.push_str(&format!("**Value:** `{}`\n", value));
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
                                
                                content.push_str("**Value:** \n```\n[\n    ");
                                content.push_str(&list_items.join(",\n    "));
                                content.push_str("\n]\n```\n");
                            }
                            _ => {}
                        }
                        
                        HoverContents::Markup(MarkupContent {
                            kind: MarkupKind::Markdown,
                            value: content,
                        })
                    }
                    TokenType::Ident(ident) => {
                        HoverContents::Markup(MarkupContent {
                            kind: MarkupKind::Markdown,
                            value: format!("# {}\n\nAn identifier in Android.bp", ident.0),
                        })
                    }
                    _ => {
                        return Ok(None);
                    }
                };

                return Ok(Some(Hover {
                    contents,
                    range: Some(range),
                }));
            }
        }

        Ok(None)
    }

    async fn did_open(&self, params: DidOpenTextDocumentParams) {
        let text = params.text_document.text;
        let uri = params.text_document.uri.clone();

        match parse_bp_file(&text) {
            Ok(bp) => {
                self.documents.write().await.insert(uri.clone(), (text, bp));
                // Clear diagnostics since file is valid
                let diagnostics: Vec<Diagnostic> = vec![];
                self.client
                    .publish_diagnostics(uri, diagnostics, None)
                    .await;
            }
            Err(e) => {
                self.client
                    .log_message(
                        MessageType::ERROR,
                        format!("Error parsing bp file: {:?}", e),
                    )
                    .await;
                
                // Report diagnostics for the parse error
                let diagnostic = Diagnostic {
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
                    message: format!("Parse error: {}", e),
                    related_information: None,
                    tags: None,
                    data: None,
                };
                
                let diagnostics = vec![diagnostic];
                self.client
                    .publish_diagnostics(uri, diagnostics, None)
                    .await;
                    
                eprintln!("Error parsing bp file: {:?}", e);
            }
        };
    }

    async fn did_change(&self, params: DidChangeTextDocumentParams) {
        let uri = params.text_document.uri.clone();
        let text = params.content_changes[0].text.clone();
        
        match parse_bp_file(&text) {
            Ok(bp) => {
                self.documents.write().await.insert(uri.clone(), (text, bp));
                // Clear diagnostics since file is valid
                let diagnostics: Vec<Diagnostic> = vec![];
                self.client
                    .publish_diagnostics(uri, diagnostics, None)
                    .await;
            }
            Err(e) => {
                // Report diagnostics for the parse error
                let diagnostic = Diagnostic {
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
                    message: format!("Parse error: {}", e),
                    related_information: None,
                    tags: None,
                    data: None,
                };
                
                let diagnostics = vec![diagnostic];
                self.client
                    .publish_diagnostics(uri, diagnostics, None)
                    .await;
                    
                self.client
                    .log_message(
                        MessageType::ERROR,
                        format!("Error parsing bp file: {:?}", e),
                    )
                    .await;
                eprintln!("Error parsing bp file: {:?}", e);
            }
        }
    }

    async fn document_symbol(
        &self,
        params: DocumentSymbolParams,
    ) -> jsonrpc::Result<Option<DocumentSymbolResponse>> {
        let uri = params.text_document.uri;
        
        if let Some((doc, bp)) = self.documents.read().await.get(&uri) {
            let bp = bp.clone().node;
            let mut symbols = Vec::new();
            
            // Add variables
            for var in bp.variables {
                let var_start = offset_to_position(doc, var.span.start);
                let var_end = offset_to_position(doc, var.span.end);
                let name = var.node.name.node.0.clone();
                
                let symbol = DocumentSymbol {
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
                };
                
                symbols.push(symbol);
            }
            
            // Add modules
            for module in bp.modules {
                let mod_start = offset_to_position(doc, module.span.start);
                let mod_end = offset_to_position(doc, module.span.end);
                let name = module.node.name.node.0.clone();
                
                // Create child symbols for properties
                let mut children = Vec::new();
                for prop in &module.node.properties {
                    let prop_start = offset_to_position(doc, prop.span.start);
                    let prop_end = offset_to_position(doc, prop.span.end);
                    let prop_name = prop.node.name.node.0.clone();
                    
                    let child_symbol = DocumentSymbol {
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
                    };
                    
                    children.push(child_symbol);
                }
                
                let symbol = DocumentSymbol {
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
                };
                
                symbols.push(symbol);
            }
            
            return Ok(Some(DocumentSymbolResponse::Nested(symbols)));
        }
        
        Ok(None)
    }

    async fn document_highlight(
        &self,
        params: DocumentHighlightParams,
    ) -> jsonrpc::Result<Option<Vec<DocumentHighlight>>> {
        let uri = params.text_document_position_params.text_document.uri;
        let position = params.text_document_position_params.position;

        if let Some((doc, bp)) = self.documents.read().await.get(&uri) {
            let offset = position_to_offset(doc, position.line as usize, position.character as usize);
            let span = bp.span;
            let bp_node = bp.clone().node;
            
            // Use direct position-based highlighting rather than token-based
            let line = position.line as usize;
            let lines: Vec<&str> = doc.lines().collect();
            
            if line < lines.len() {
                let current_line = lines[line];
                
                // Find the token boundaries by looking for word boundaries
                let (token_start, token_end) = find_word_boundaries(current_line, position.character as usize);
                
                if token_start < token_end {
                    let token = &current_line[token_start..token_end];
                    
                    // Don't highlight very short tokens, punctuation, or keywords
                    if token.len() > 1 && !is_punctuation_or_keyword(token) {
                        let mut highlights = Vec::new();
                        
                        // Find and highlight all instances of this token
                        for (line_idx, line_text) in lines.iter().enumerate() {
                            let mut start_idx = 0;
                            while let Some(idx) = line_text[start_idx..].find(token) {
                                let match_start = start_idx + idx;
                                let match_end = match_start + token.len();
                                
                                // Ensure it's a whole word match
                                let is_whole_word = is_word_boundary(line_text, match_start) && 
                                                  is_word_boundary(line_text, match_end);
                                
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
                            return Ok(Some(highlights));
                        }
                    }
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
        
        if let Some((doc, bp)) = self.documents.read().await.get(&uri) {
            let lines: Vec<&str> = doc.lines().collect();
            let token_types = [
                SemanticTokenType::KEYWORD,    // 0: Module types
                SemanticTokenType::PROPERTY,   // 1: Property names
                SemanticTokenType::STRING,     // 2: String literals
                SemanticTokenType::NUMBER,     // 3: Number literals
                SemanticTokenType::TYPE,       // 4: Boolean literals
                SemanticTokenType::VARIABLE,   // 5: Variables
            ];
            
            // Collect all module types for highlighting
            let mut module_types = vec![
                "cc_binary", "cc_library", "cc_library_shared", "cc_library_static", 
                "android_app", "java_library", "prebuilt_etc", "android_library",
                "cc_test", "cc_defaults", "filegroup", "apex", "android_app_certificate",
                "sh_binary", "cc_genrule", "genrule", "java_test", "java_defaults",
                "soong_namespace", "java_library_static", "python_binary_host"
            ];
            
            // First, collect all tokens in absolute position
            let mut all_tokens = Vec::new();
            
            // Create a simple buffer-based tokenizer focused on module types
            for (line_idx, line) in lines.iter().enumerate() {
                // Tokenize each line
                let trimmed_line = line.trim_start();
                let indent = line.len() - trimmed_line.len();
                
                // Simple (but effective) heuristic: module names are at the start of a line
                // and followed by a space or open brace
                for module_type in &module_types {
                    if trimmed_line.starts_with(module_type) {
                        let next_char_idx = module_type.len();
                        if next_char_idx < trimmed_line.len() {
                            let next_char = trimmed_line.chars().nth(next_char_idx).unwrap();
                            if next_char == ' ' || next_char == '{' {
                                // This is a module type!
                                all_tokens.push((
                                    line_idx,              // line
                                    indent,                // start character
                                    module_type.len(),     // length
                                    0                      // token type (KEYWORD)
                                ));
                            }
                        }
                    }
                }
                
                // Find property names (heuristic: ends with ":" and isn't a module type)
                for (idx, part) in trimmed_line.split_whitespace().enumerate() {
                    if part.ends_with(':') && idx > 0 {
                        let name = &part[0..part.len()-1];
                        let colon_pos = trimmed_line.find(part).unwrap() + part.len() - 1;
                        
                        // Get the start position of this token
                        let token_start = indent + trimmed_line.find(part).unwrap();
                        
                        all_tokens.push((
                            line_idx,              // line
                            token_start,           // start character
                            name.len() + 1,        // length (including colon)
                            1                      // token type (PROPERTY)
                        ));
                    }
                }
                
                // Find string literals
                let mut pos = 0;
                while let Some(start) = trimmed_line[pos..].find('"') {
                    let string_start = pos + start;
                    if let Some(end) = trimmed_line[string_start+1..].find('"') {
                        let string_end = string_start + 1 + end;
                        let token_start = indent + string_start;
                        let token_length = string_end - string_start + 1;
                        
                        all_tokens.push((
                            line_idx,          // line
                            token_start,       // start character
                            token_length,      // length
                            2                  // token type (STRING)
                        ));
                        
                        pos = string_end + 1;
                    } else {
                        break;
                    }
                }
                
                // Find numbers
                for (idx, part) in trimmed_line.split_whitespace().enumerate() {
                    if part.chars().all(|c| c.is_digit(10) || c == '.') && part.chars().any(|c| c.is_digit(10)) {
                        let token_start = indent + trimmed_line.find(part).unwrap();
                        
                        all_tokens.push((
                            line_idx,          // line
                            token_start,       // start character
                            part.len(),        // length
                            3                  // token type (NUMBER)
                        ));
                    }
                }
                
                // Find booleans
                for boolean in ["true", "false"] {
                    let mut pos = 0;
                    while let Some(idx) = trimmed_line[pos..].find(boolean) {
                        let bool_start = pos + idx;
                        let token_start = indent + bool_start;
                        
                        // Check if it's a full token
                        let is_token_start = bool_start == 0 || !trimmed_line.chars().nth(bool_start - 1).unwrap().is_alphanumeric();
                        let is_token_end = bool_start + boolean.len() == trimmed_line.len() || 
                            !trimmed_line.chars().nth(bool_start + boolean.len()).unwrap().is_alphanumeric();
                        
                        if is_token_start && is_token_end {
                            all_tokens.push((
                                line_idx,          // line
                                token_start,       // start character
                                boolean.len(),     // length
                                4                  // token type (TYPE)
                            ));
                        }
                        
                        pos = bool_start + 1;
                    }
                }
            }
            
            // Sort tokens by line and character
            all_tokens.sort_by_key(|t| (t.0, t.1));
            
            // Convert to LSP deltas
            let mut result_tokens = Vec::with_capacity(all_tokens.len());
            let mut prev_line = 0;
            let mut prev_start = 0;
            
            for (i, (line, start, length, token_type)) in all_tokens.iter().enumerate() {
                let delta_line = if i == 0 { *line as u32 } else { *line as u32 - prev_line };
                let delta_start = if delta_line == 0 { *start as u32 - prev_start } else { *start as u32 };
                
                result_tokens.push(SemanticToken {
                    delta_line,
                    delta_start,
                    length: *length as u32,
                    token_type: *token_type,
                    token_modifiers_bitset: 0,
                });
                
                prev_line = *line as u32;
                prev_start = *start as u32;
            }
            
            return Ok(Some(SemanticTokensResult::Tokens(
                lsp_types::SemanticTokens {
                    result_id: None,
                    data: result_tokens,
                },
            )));
        }
        
        Ok(None)
    }
}

/// Helper function to add a highlight from a span
fn add_highlight_from_span(
    doc: &str,
    span: Span,
    highlights: &mut Vec<DocumentHighlight>
) {
    let start = offset_to_position(doc, span.start);
    let end = offset_to_position(doc, span.end);
    
    highlights.push(DocumentHighlight {
        range: Range {
            start: Position {
                line: start.0 as u32,
                character: start.1 as u32,
            },
            end: Position {
                line: end.0 as u32,
                character: end.1 as u32,
            },
        },
        kind: Some(DocumentHighlightKind::TEXT),
    });
}

/// Represents a token with its text and range
struct Token {
    text: String,
    range: Range,
}

/// Find the token at a given position and its range
fn find_token_range_at_position(content: &str, offset: usize) -> Option<Token> {
    if offset >= content.len() {
        return None;
    }
    
    // Find the start of the token
    let mut start = offset;
    while start > 0 && is_token_char(content.as_bytes()[start - 1]) {
        start -= 1;
    }
    
    // Find the end of the token
    let mut end = offset;
    while end < content.len() && is_token_char(content.as_bytes()[end]) {
        end += 1;
    }
    
    // If we found a valid token
    if end > start {
        let token_text = content[start..end].to_string();
        
        // Skip short tokens and common symbols/operators
        if token_text.len() <= 1 || token_text == "{" || token_text == "}" || 
           token_text == ":" || token_text == "," || token_text == "\"" {
            return None;
        }
        
        let start_pos = offset_to_position(content, start);
        let end_pos = offset_to_position(content, end);
        
        Some(Token {
            text: token_text,
            range: Range {
                start: Position {
                    line: start_pos.0 as u32,
                    character: start_pos.1 as u32,
                },
                end: Position {
                    line: end_pos.0 as u32,
                    character: end_pos.1 as u32,
                },
            },
        })
    } else {
        None
    }
}

/// Check if a character is part of a token
fn is_token_char(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_'
}

/// Find all occurrences of a token in the document
fn find_all_matching_tokens(content: &str, token: &str) -> Option<Vec<Range>> {
    // Skip empty or very short tokens
    if token.len() <= 1 {
        return None;
    }
    
    let mut ranges = Vec::new();
    let mut start = 0;
    
    while let Some(pos) = content[start..].find(token) {
        let match_start = start + pos;
        let match_end = match_start + token.len();
        
        // Check that we found a whole token, not part of a larger token
        let is_whole_token = (match_start == 0 || !is_token_char(content.as_bytes()[match_start - 1])) &&
                           (match_end == content.len() || !is_token_char(content.as_bytes()[match_end]));
        
        if is_whole_token {
            let start_pos = offset_to_position(content, match_start);
            let end_pos = offset_to_position(content, match_end);
            
            ranges.push(Range {
                start: Position {
                    line: start_pos.0 as u32,
                    character: start_pos.1 as u32,
                },
                end: Position {
                    line: end_pos.0 as u32,
                    character: end_pos.1 as u32,
                },
            });
        }
        
        start = match_start + 1;
    }
    
    if ranges.is_empty() {
        None
    } else {
        Some(ranges)
    }
}

// Helper functions for document highlighting
fn find_word_boundaries(line: &str, position: usize) -> (usize, usize) {
    let chars: Vec<char> = line.chars().collect();
    if position >= chars.len() {
        return (0, 0);
    }
    
    // Skip if we're on a non-word character
    if !is_identifier_char(chars[position]) {
        return (0, 0);
    }
    
    // Find start of word
    let mut start = position;
    while start > 0 && is_identifier_char(chars[start - 1]) {
        start -= 1;
    }
    
    // Find end of word
    let mut end = position;
    while end < chars.len() && is_identifier_char(chars[end]) {
        end += 1;
    }
    
    (start, end)
}

fn is_identifier_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

fn is_word_boundary(line: &str, position: usize) -> bool {
    let chars: Vec<char> = line.chars().collect();
    position == 0 || position == chars.len() || 
    (position < chars.len() && !is_identifier_char(chars[position])) ||
    (position > 0 && !is_identifier_char(chars[position - 1]))
}

fn is_punctuation_or_keyword(token: &str) -> bool {
    match token {
        "{" | "}" | "(" | ")" | "[" | "]" | "," | ":" | ";" | "=" => true,
        "true" | "false" | "null" => true,
        _ => false
    }
}
