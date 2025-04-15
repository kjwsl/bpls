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
        ServerCapabilities, ServerInfo, SymbolKind, TextEdit, Url,
    },
};

use crate::documentation::{get_module_doc, get_property_doc};
use crate::parse::{
    ast_type::{AndroidBp, Spanned, TokenType, ValueType},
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

        if let Some((doc, _)) = self.documents.read().await.get(&uri) {
            let offset = position_to_offset(doc, position.line as usize, position.character as usize);
            let line_content = doc.lines().nth(position.line as usize).unwrap_or("");
            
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
                        ..Default::default()
                    });
                } else {
                    // Fallback for undocumented properties
                    property_names.push(CompletionItem {
                        label: prop_name.to_string(),
                        kind: Some(CompletionItemKind::PROPERTY),
                        detail: Some(format!("A {} property", prop_name)),
                        ..Default::default()
                    });
                }
            }
            
            // Determine context and return appropriate completions
            if line_content.contains("{") && (line_content.contains(":") || offset > 0 && doc.as_bytes()[offset-1] as char == ':') {
                // Inside a module definition after a colon, suggest property values
                return Ok(Some(CompletionResponse::List(CompletionList {
                    is_incomplete: false,
                    items: property_names,
                })));
            } else if line_content.trim().is_empty() || line_content.ends_with("}") || offset == 0 || doc.as_bytes()[offset-1] as char == ' ' {
                // At the start of a line or after spaces, suggest module types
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
                        let mut content = Vec::new();
                        
                        // Get documentation from our documentation module
                        if let Some(doc_info) = get_module_doc(&name) {
                            content.push(MarkedString::String(format!("## {}", name)));
                            content.push(MarkedString::String(doc_info.short_desc.clone()));
                            
                            if let Some(details) = &doc_info.detailed_desc {
                                content.push(MarkedString::String(details.clone()));
                            }
                            
                            if let Some(example) = &doc_info.example {
                                content.push(MarkedString::String(format!("### Example\n{}", example)));
                            }
                            
                            if let Some(version) = &doc_info.since_version {
                                content.push(MarkedString::String(format!("**Since:** Android {}", version)));
                            }
                            
                            if let Some(compatibility) = &doc_info.compatibility {
                                content.push(MarkedString::String(format!("**Compatible with:** {}", compatibility)));
                            }
                            
                            if !doc_info.related.is_empty() {
                                content.push(MarkedString::String(format!(
                                    "### Related\n{}", 
                                    doc_info.related.iter()
                                        .map(|r| format!("- {}", r))
                                        .collect::<Vec<_>>()
                                        .join("\n")
                                )));
                            }
                        } else {
                            // Fallback for undocumented modules
                            content.push(MarkedString::String(format!("## {}", name)));
                            content.push(MarkedString::String("A module type in Android.bp".to_string()));
                        }
                        
                        HoverContents::Array(content)
                    }
                    TokenType::Property(prop) => {
                        let name = prop.name.node.0.clone();
                        let mut content = Vec::new();
                        
                        // Get documentation from our documentation module
                        if let Some(doc_info) = get_property_doc(&name) {
                            content.push(MarkedString::String(format!("## {}", name)));
                            content.push(MarkedString::String(doc_info.short_desc.clone()));
                            
                            if let Some(details) = &doc_info.detailed_desc {
                                content.push(MarkedString::String(details.clone()));
                            }
                            
                            if let Some(example) = &doc_info.example {
                                content.push(MarkedString::String(format!("### Example\n{}", example)));
                            }
                            
                            if let Some(version) = &doc_info.since_version {
                                content.push(MarkedString::String(format!("**Since:** Android {}", version)));
                            }
                            
                            if let Some(compatibility) = &doc_info.compatibility {
                                content.push(MarkedString::String(format!("**Compatible with:** {}", compatibility)));
                            }
                            
                            if !doc_info.related.is_empty() {
                                content.push(MarkedString::String(format!(
                                    "### Related\n{}", 
                                    doc_info.related.iter()
                                        .map(|r| format!("- {}", r))
                                        .collect::<Vec<_>>()
                                        .join("\n")
                                )));
                            }
                        } else {
                            // Fallback for undocumented properties
                            content.push(MarkedString::String(format!("## {}", name)));
                            content.push(MarkedString::String("A property in Android.bp".to_string()));
                        }
                        
                        // Add the value information as a final item in the hover regardless of documentation
                        match prop.value.node {
                            ValueType::String(ref value) => {
                                content.push(MarkedString::String(format!(
                                    "**Current value:** \"{}\"",
                                    value
                                )));
                            }
                            ValueType::Bool(value) => {
                                content.push(MarkedString::String(format!(
                                    "**Current value:** {}",
                                    value
                                )));
                            }
                            ValueType::Number(value) => {
                                content.push(MarkedString::String(format!(
                                    "**Current value:** {}",
                                    value
                                )));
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
                                
                                content.push(MarkedString::String(format!(
                                    "**Current value:** [\n    {}\n]",
                                    list_items.join(",\n    ")
                                )));
                            }
                            _ => {}
                        }
                        
                        HoverContents::Array(content)
                    }
                    TokenType::Variable(var) => {
                        let mut content = Vec::new();
                        let name = var.name.node.0;
                        content.push(MarkedString::String(format!("## {}", name)));
                        content.push(MarkedString::String("A variable in Android.bp".to_string()));
                        content.push(MarkedString::String(
                            "Variables allow reusing values across multiple modules in an Android.bp file.".to_string()
                        ));
                        
                        match var.value.node {
                            ValueType::String(ref value) => {
                                content.push(MarkedString::String(format!(
                                    "**Value:** \"{}\"",
                                    value
                                )));
                            }
                            ValueType::Bool(value) => {
                                content.push(MarkedString::String(format!(
                                    "**Value:** {}",
                                    value
                                )));
                            }
                            ValueType::Number(value) => {
                                content.push(MarkedString::String(format!(
                                    "**Value:** {}",
                                    value
                                )));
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
                                
                                content.push(MarkedString::String(format!(
                                    "**Value:** [\n    {}\n]",
                                    list_items.join(",\n    ")
                                )));
                            }
                            _ => {}
                        }
                        
                        HoverContents::Array(content)
                    }
                    TokenType::Ident(ident) => {
                        let mut content = Vec::new();
                        content.push(MarkedString::String(format!("## {}", ident.0)));
                        content.push(MarkedString::String("An identifier in Android.bp".to_string()));
                        HoverContents::Array(content)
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

    async fn semantic_tokens_full(
        &self,
        params: SemanticTokensParams,
    ) -> jsonrpc::Result<Option<SemanticTokensResult>> {
        let uri = params.text_document.uri;
        
        if let Some((doc, bp)) = self.documents.read().await.get(&uri) {
            let mut tokens = Vec::new();
            let bp_node = bp.node.clone();
            
            // Process modules
            for module in bp_node.modules {
                let mod_name = &module.node.name;
                // Add module name token (KEYWORD type)
                let start_pos = offset_to_position(doc, mod_name.span.start);
                let length = mod_name.span.end - mod_name.span.start;
                
                tokens.push(SemanticToken {
                    delta_line: start_pos.0 as u32,
                    delta_start: start_pos.1 as u32,
                    length: length as u32,
                    token_type: 0, // KEYWORD
                    token_modifiers_bitset: 0,
                });
                
                // Process module properties
                for prop in &module.node.properties {
                    let prop_name = &prop.node.name;
                    let prop_value = &prop.node.value;
                    
                    // Add property name token (PROPERTY type)
                    let start_pos = offset_to_position(doc, prop_name.span.start);
                    let prev_token_end_line = if tokens.is_empty() {
                        0
                    } else {
                        tokens.last().unwrap().delta_line
                    };
                    let delta_line = start_pos.0 as u32 - prev_token_end_line;
                    let delta_start = if delta_line == 0 {
                        start_pos.1 as u32 - tokens.last().unwrap().delta_start - tokens.last().unwrap().length
                    } else {
                        start_pos.1 as u32
                    };
                    
                    tokens.push(SemanticToken {
                        delta_line,
                        delta_start,
                        length: (prop_name.span.end - prop_name.span.start) as u32,
                        token_type: 1, // PROPERTY
                        token_modifiers_bitset: 0,
                    });
                    
                    // Add property value token with appropriate token type
                    let start_pos = offset_to_position(doc, prop_value.span.start);
                    let prev_token_end_line = tokens.last().unwrap().delta_line;
                    let delta_line = start_pos.0 as u32 - prev_token_end_line;
                    let delta_start = if delta_line == 0 {
                        start_pos.1 as u32 - tokens.last().unwrap().delta_start - tokens.last().unwrap().length
                    } else {
                        start_pos.1 as u32
                    };
                    
                    // Choose token type based on value type
                    let token_type = match prop_value.node {
                        ValueType::String(_) => 2, // STRING
                        ValueType::Number(_) => 3, // NUMBER
                        ValueType::Bool(_) => 4, // TYPE (for boolean)
                        _ => 1, // Default to PROPERTY
                    };
                    
                    tokens.push(SemanticToken {
                        delta_line,
                        delta_start,
                        length: (prop_value.span.end - prop_value.span.start) as u32,
                        token_type,
                        token_modifiers_bitset: 0,
                    });
                }
            }
            
            // Process variables
            for var in bp_node.variables {
                let var_name = &var.node.name;
                // Add variable name token (VARIABLE type)
                let start_pos = offset_to_position(doc, var_name.span.start);
                let prev_token_end_line = if tokens.is_empty() {
                    0
                } else {
                    tokens.last().unwrap().delta_line
                };
                let delta_line = start_pos.0 as u32 - prev_token_end_line;
                let delta_start = if delta_line == 0 && !tokens.is_empty() {
                    start_pos.1 as u32 - tokens.last().unwrap().delta_start - tokens.last().unwrap().length
                } else {
                    start_pos.1 as u32
                };
                
                tokens.push(SemanticToken {
                    delta_line,
                    delta_start,
                    length: (var_name.span.end - var_name.span.start) as u32,
                    token_type: 5, // VARIABLE
                    token_modifiers_bitset: 0,
                });
                
                // Add variable value token with appropriate token type
                let var_value = &var.node.value;
                let start_pos = offset_to_position(doc, var_value.span.start);
                let prev_token_end_line = tokens.last().unwrap().delta_line;
                let delta_line = start_pos.0 as u32 - prev_token_end_line;
                let delta_start = if delta_line == 0 {
                    start_pos.1 as u32 - tokens.last().unwrap().delta_start - tokens.last().unwrap().length
                } else {
                    start_pos.1 as u32
                };
                
                // Choose token type based on value type
                let token_type = match var_value.node {
                    ValueType::String(_) => 2, // STRING
                    ValueType::Number(_) => 3, // NUMBER
                    ValueType::Bool(_) => 4, // TYPE (for boolean)
                    _ => 1, // Default to PROPERTY
                };
                
                tokens.push(SemanticToken {
                    delta_line,
                    delta_start,
                    length: (var_value.span.end - var_value.span.start) as u32,
                    token_type,
                    token_modifiers_bitset: 0,
                });
            }
            
            return Ok(Some(SemanticTokensResult::Tokens(
                lsp_types::SemanticTokens {
                    result_id: None,
                    data: tokens,
                },
            )));
        }
        
        Ok(None)
    }
}
