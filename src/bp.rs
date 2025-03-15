use std::{collections::HashMap, sync::Arc};

use tokio::sync::RwLock;
use tower_lsp::{
    jsonrpc,
    lsp_types::{
        self, DidChangeTextDocumentParams, DidOpenTextDocumentParams, Hover, HoverContents,
        HoverParams, HoverProviderCapability, InitializeParams, InitializeResult, MarkedString,
        MessageType, NumberOrString, Position, Range, ServerInfo, Url,
        VersionedTextDocumentIdentifier,
    },
};

use crate::parse::{
    ast_type::{AndroidBp, Spanned, TokenType},
    parser::{find_by_position, offset_to_position, parse_bp_file, position_to_offset},
};

pub struct Backend {
    client: tower_lsp::Client,
    documents: Arc<RwLock<HashMap<Url, (String, Spanned<AndroidBp>)>>>,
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
        todo!()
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
                if let TokenType::Ident(ident) = spanned_token.node {
                    let start = offset_to_position(doc, spanned_token.span.start);
                    let end = offset_to_position(doc, spanned_token.span.end);

                    let hover = Hover {
                        contents: HoverContents::Scalar(MarkedString::String(ident.0)),
                        range: Some(Range {
                            start: Position {
                                line: start.0 as u32,
                                character: start.1 as u32,
                            },
                            end: lsp_types::Position {
                                line: end.0 as u32,
                                character: end.1 as u32,
                            },
                        }),
                    };

                    return Ok(Some(hover));
                }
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
                        format!("Error parsing BUILD file: {:?}", e),
                    )
                    .await;
                eprintln!("Error parsing BUILD file: {:?}", e);
                return;
            }
        };
        self.documents.write().await.insert(uri, (text, bp));
    }

    async fn did_change(&self, params: DidChangeTextDocumentParams) {
        let uri = params.text_document.uri;
        todo!()
    }
}
