use std::{collections::HashMap, sync::Arc};

use tokio::sync::RwLock;
use tower_lsp::{
    jsonrpc,
    lsp_types::{
        self,
        DidChangeTextDocumentParams, DidOpenTextDocumentParams, Hover, HoverContents, HoverParams,
        HoverProviderCapability, InitializeParams, InitializeResult, MarkedString, MessageType,
        Position, Range, ServerInfo, Url,
    },
};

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
}

#[tower_lsp::async_trait]
impl tower_lsp::LanguageServer for Backend {
    async fn initialize(&self, params: InitializeParams) -> jsonrpc::Result<InitializeResult> {
        let capabilities = lsp_types::ServerCapabilities {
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
                trigger_characters: Some(vec![".".to_string()]),
                ..Default::default()
            }),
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
                        let mut content = Vec::new();
                        let name = module.name.node.0;
                        content.push(MarkedString::String(name.clone()));
                        content.push(MarkedString::String("A module".to_string()));
                        match name.as_str() {
                            "cc_binary" => {
                                content
                                    .push(MarkedString::String("A C++ binary target".to_string()));
                            }
                            "cc_library_shared" => {
                                content.push(MarkedString::String(
                                    "A shared C++ library target".to_string(),
                                ));
                            }
                            _ => {}
                        }
                        HoverContents::Array(content)
                    }
                    TokenType::Variable(var) => {
                        let mut content = Vec::new();
                        let name = var.name.node.0;
                        content.push(MarkedString::String(name.clone()));
                        content.push(MarkedString::String("A variable".to_string()));
                        match var.value.node {
                            ValueType::String(value) => {
                                content.push(MarkedString::String(format!(
                                    "`{} = \"{}\"`",
                                    name, value
                                )));
                            }
                            ValueType::Bool(value) => {
                                content
                                    .push(MarkedString::String(format!("`{} = {}`", name, value)));
                            }
                            ValueType::Number(value) => {
                                content
                                    .push(MarkedString::String(format!("`{} = {}`", name, value)));
                            }
                            _ => {}
                        }
                        HoverContents::Array(content)
                    }
                    TokenType::Property(prop) => {
                        let mut content = Vec::new();
                        let name = prop.name.node.0;
                        content.push(MarkedString::String(name.clone()));
                        content.push(MarkedString::String("A property".to_string()));
                        match prop.value.node {
                            ValueType::String(value) => {
                                content.push(MarkedString::String(format!(
                                    "`{} = \"{}\"`",
                                    name, value
                                )));
                            }
                            ValueType::Bool(value) => {
                                content
                                    .push(MarkedString::String(format!("`{} = {}`", name, value)));
                            }
                            ValueType::Number(value) => {
                                content
                                    .push(MarkedString::String(format!("`{} = {}`", name, value)));
                            }
                            _ => {}
                        }
                        HoverContents::Array(content)
                    }
                    TokenType::Ident(ident) => {
                        let mut content = Vec::new();
                        content.push(MarkedString::String(ident.0.clone()));
                        content.push(MarkedString::String("An identifier".to_string()));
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
        let uri = params.text_document.uri;

        let bp = match parse_bp_file(&text) {
            Ok(bp) => bp,
            Err(e) => {
                self.client
                    .log_message(
                        MessageType::ERROR,
                        format!("Error parsing bp file: {:?}", e),
                    )
                    .await;
                eprintln!("Error parsing bp file: {:?}", e);
                return;
            }
        };
        self.documents.write().await.insert(uri, (text, bp));
    }

    async fn did_change(&self, params: DidChangeTextDocumentParams) {
        let uri = params.text_document.uri;
        let text = params.content_changes[0].text.clone();
        match parse_bp_file(&text) {
            Ok(bp) => {
                self.documents.write().await.insert(uri, (text, bp));
            }
            Err(e) => {
                self.client
                    .log_message(
                        MessageType::ERROR,
                        format!("Error parsing bp file: {:?}", e),
                    )
                    .await;
                eprintln!("Error parsing bp file: {:?}", e);
            }
        }
        // self.client.log_message(MessageType::WARNING, format!("{:#?}", params.content_changes[0].)).await;
    }
}
