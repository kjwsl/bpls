use std::{collections::HashMap, sync::Arc};

use tokio::sync::RwLock;
use tower_lsp::{
    jsonrpc,
    lsp_types::{
        self, CompletionParams, CompletionResponse, Diagnostic, DiagnosticSeverity,
        DidChangeTextDocumentParams, DidOpenTextDocumentParams, DocumentFormattingParams,
        DocumentHighlight, DocumentHighlightParams, DocumentSymbolParams, DocumentSymbolResponse,
        Hover, HoverParams, HoverProviderCapability, InitializeParams, InitializeResult,
        MessageType, SemanticTokenModifier, SemanticTokenType, SemanticTokensFullOptions,
        SemanticTokensLegend, SemanticTokensOptions, SemanticTokensParams, SemanticTokensResult,
        ServerCapabilities, ServerInfo, TextEdit, Url,
    },
};

use crate::{
    document::Document,
    highlighting::{DocumentHighlightProvider, SemanticTokensProvider},
    lsp::{CompletionProvider, DocumentFormattingProvider, DocumentSymbolProvider, HoverProvider},
    parse::parser::parse_bp_file,
};

/// Holds all documents in the workspace
pub type DocumentMap = Arc<RwLock<HashMap<Url, Document>>>;

/// Android.bp Language Server implementation
pub struct Backend {
    pub client: tower_lsp::Client,
    pub documents: DocumentMap,
    /// Module types supported by the language server
    pub module_types: Vec<String>,
    /// Property names supported by the language server
    pub property_names: Vec<String>,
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
                // Rust module types
                "rust_binary".to_string(),
                "rust_library".to_string(),
                "rust_library_host".to_string(),
                "rust_test".to_string(),
                "cc_rust_test".to_string(),
                // Prebuilt module types
                "cc_prebuilt_binary".to_string(),
                "cc_prebuilt_library".to_string(),
                "cc_prebuilt_library_shared".to_string(),
                "cc_prebuilt_library_static".to_string(),
                // Additional module types
                "java_binary".to_string(),
                "java_genrule".to_string(),
                "aidl_interface".to_string(),
                "android_app_import".to_string(),
                "java_sdk_library".to_string(),
                "android_test_helper_app".to_string(),
                "prebuilt_apex".to_string(),
                "cc_fuzz".to_string(),
                "cc_benchmark".to_string(),
                "hidl_interface".to_string(),
            ],
            property_names: vec![
                "name".to_string(),
                "srcs".to_string(),
                "src".to_string(),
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
                // Rust-specific properties
                "rustlibs".to_string(),
                "proc_macros".to_string(),
                "features".to_string(),
                // Additional properties
                "generate_aidl_headers".to_string(),
                "aidl".to_string(),
                "libs".to_string(),
                "header_libs".to_string(),
                "static_executable".to_string(),
                "visibility".to_string(),
                "test_suites".to_string(),
                "dist".to_string(),
                "privileged".to_string(),
                "cmd".to_string(),
                "tools".to_string(),
                "out".to_string(),
                "depfile".to_string(),
                "deps".to_string(),
                "ld_flags".to_string(),
                "version".to_string(),
                "enabled".to_string(),
                "bootstrap".to_string(),
                "multilib".to_string(),
                "enforce_soong_module_owner".to_string(),
                "native_shared_libs".to_string(),
                "native_bridge_supported".to_string(),
                "data".to_string(),
                "test_config".to_string(),
                "interfaces".to_string(),
                "flags".to_string(),
                "backend".to_string(),
                "apex_name".to_string(),
                "jni_libs".to_string(),
                "required_modules".to_string(),
                "install_in_apex".to_string(),
            ],
        }
    }
    
    /// Create a diagnostic for a parse error
    pub fn create_parse_error_diagnostic(&self, error: &str) -> Diagnostic {
        Diagnostic {
            range: tower_lsp::lsp_types::Range {
                start: tower_lsp::lsp_types::Position {
                    line: 0,
                    character: 0,
                },
                end: tower_lsp::lsp_types::Position {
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
    
    // Delegate to trait implementations
    async fn hover(&self, params: HoverParams) -> jsonrpc::Result<Option<Hover>> {
        <Self as HoverProvider>::hover(self, params).await
    }
    
    async fn completion(&self, params: CompletionParams) -> jsonrpc::Result<Option<CompletionResponse>> {
        <Self as CompletionProvider>::completion(self, params).await
    }
    
    async fn document_symbol(
        &self,
        params: DocumentSymbolParams,
    ) -> jsonrpc::Result<Option<DocumentSymbolResponse>> {
        <Self as DocumentSymbolProvider>::document_symbol(self, params).await
    }
    
    async fn document_highlight(
        &self,
        params: DocumentHighlightParams,
    ) -> jsonrpc::Result<Option<Vec<DocumentHighlight>>> {
        <Self as DocumentHighlightProvider>::document_highlight(self, params).await
    }
    
    async fn semantic_tokens_full(
        &self,
        params: SemanticTokensParams,
    ) -> jsonrpc::Result<Option<SemanticTokensResult>> {
        <Self as SemanticTokensProvider>::semantic_tokens_full(self, params).await
    }
    
    async fn formatting(
        &self,
        params: DocumentFormattingParams,
    ) -> jsonrpc::Result<Option<Vec<TextEdit>>> {
        <Self as DocumentFormattingProvider>::formatting(self, params).await
    }
} 