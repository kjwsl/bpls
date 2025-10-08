use std::{collections::HashMap, sync::Arc};

use tokio::sync::RwLock;
use tower_lsp::{
    jsonrpc,
    lsp_types::{
        self, CompletionItem, CompletionItemKind, CompletionParams, CompletionResponse, DidChangeTextDocumentParams, DidOpenTextDocumentParams, Hover, HoverContents,
        HoverParams, HoverProviderCapability, InitializeParams, InitializeResult, MarkedString, MessageType, Position, Range, ServerInfo, Url,
    },
};

use crate::{parse::{
    ast_type::{AndroidBp, Spanned, TokenType, ValueType},
    parser::{find_by_position, offset_to_position, parse_bp_file, position_to_offset},
}, LSP_NAME, LSP_VERSION};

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
    async fn initialize(&self, _params: InitializeParams) -> jsonrpc::Result<InitializeResult> {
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
                ..Default::default()
            }),
            ..Default::default()
        };
        let server_info = ServerInfo {
            name: LSP_NAME.to_string(),
            version: Some(LSP_VERSION.to_string()),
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

        async fn completion(&self, _: CompletionParams) -> jsonrpc::Result<Option<CompletionResponse>> {
            let items = vec![
                CompletionItem {
                    label: "aconfig_declarations".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "aconfig_declarations_group".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "aconfig_value_set".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "aconfig_values".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "adb_keys".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "aidl_interface".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "aidl_interface_defaults".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "aidl_interfaces_metadata".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "aidl_library".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "all_aconfig_declarations".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "all_aconfig_declarations_extension".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "all_apex_certs".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "all_apex_contributions".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "android_app".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "android_app_certificate".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "android_app_import".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "android_app_set".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "android_binary".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "android_filesystem".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "android_filesystem_defaults".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "android_info".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "android_library".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "android_library_import".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "android_ravenwood_libgroup".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "android_ravenwood_test".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "android_robolectric_runtimes".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "android_robolectric_test".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "android_sdk_repo_host".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "android_system_image".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "android_test".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "android_test_helper_app".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "android_test_import".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "apex".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "apex_contributions".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "apex_contributions_defaults".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "apex_defaults".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "apex_key".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "apex_set".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "apex_test".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "apex_vndk".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "art_boot_images".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "art_cc_binary".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "art_cc_defaults".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "art_cc_library".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "art_cc_library_static".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "art_cc_test".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "art_cc_test_library".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "art_global_defaults".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "autogen_runtime_resource_overlay".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "avb_add_hash_footer".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "avb_add_hash_footer_defaults".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "avb_gen_vbmeta_image".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "avb_gen_vbmeta_image_defaults".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "avbpubkey".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "blueprint_go_binary".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "bootclasspath_fragment".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "bootclasspath_fragment_test".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "bootconfig".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "bootimg".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "bootstrap_go_package".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "bpf".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "bpf_defaults".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "build_flag_declarations".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "build_flags_json".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "build_prop".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "cc_aconfig_library".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "cc_benchmark".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "cc_benchmark_host".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "cc_binary".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "cc_binary_host".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "cc_cmake_snapshot".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "cc_defaults".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "cc_fuzz".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "cc_genrule".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "cc_library".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "cc_library_headers".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "cc_library_host_shared".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "cc_library_host_static".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "cc_library_shared".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "cc_library_static".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "cc_object".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "cc_prebuilt_binary".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "cc_prebuilt_library".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "cc_prebuilt_library_headers".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "cc_prebuilt_library_shared".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "cc_prebuilt_library_static".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "cc_prebuilt_object".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "cc_prebuilt_test_library_shared".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "cc_preprocess_no_configuration".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "cc_rustlibs_for_make".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "cc_test".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "cc_test_host".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "cc_test_library".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "clang_binary_host".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "clang_builtin_headers".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "clang_tblgen".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "csuite_config".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "csuite_test".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "cxsd_config".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "dex_bootjars".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "dex_import".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "dexpreopt_systemserver_check".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "dirgroup".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "doc_defaults".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "droiddoc".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "droiddoc_exported_dir".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "droiddoc_host".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "droidstubs".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "droidstubs_host".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "fdo_profile".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "filegroup".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "filegroup_defaults".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "force_build_llvm_components_defaults".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "gen_notice".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "genrule".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "genrule_defaults".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "gensrcs".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "global_compat_config".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "hidl_interface".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "hidl_interfaces_metadata".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "hidl_package_root".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "install_symlink".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "install_symlink_host".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "java_aconfig_library".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "java_api_contribution".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "java_api_contribution_import".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "java_api_library".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "java_binary".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "java_binary_host".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "java_defaults".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "java_device_for_host".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "java_fuzz".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "java_genrule".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "java_genrule_combiner".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "java_genrule_host".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "java_host_for_device".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "java_import".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "java_import_host".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "java_library".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "java_library_host".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "java_library_static".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "java_plugin".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "java_sdk_library".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "java_sdk_library_import".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "java_system_features_srcs".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "java_system_modules".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "java_system_modules_import".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "java_test".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "java_test_helper_library".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "java_test_host".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "java_test_import".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "javadoc".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "javadoc_host".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "kernel_headers".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "kotlin_plugin".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "libbpf_defaults".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "libbpf_prog".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "libclang_rt_prebuilt_library_shared".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "libclang_rt_prebuilt_library_static".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "libclang_rt_prebuilt_object".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "license".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "license_kind".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "linker_config".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "llndk_libraries_txt".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "llvm_darwin_filegroup".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "llvm_defaults".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "llvm_host_defaults".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "llvm_prebuilt_build_tool".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "llvm_prebuilt_library_shared".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "llvm_prebuilt_library_static".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "llvm_tblgen".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "llvm_tools_filegroup".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "logical_partition".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "module_exports".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "module_exports_snapshot".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "ndk_headers".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "ndk_library".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "ndk_prebuilt_shared_stl".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "ndk_prebuilt_static_stl".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "notice_xml".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "otacerts_zip".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "otatools_package_cert_files".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "override_android_app".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "override_android_test".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "override_apex".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "override_runtime_resource_overlay".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "package".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "phony".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "phony_rule".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "phony_rule_defaults".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "platform_bootclasspath".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "platform_compat_config".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "platform_systemserverclasspath".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "prebuilt_any".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "prebuilt_apis".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "prebuilt_avb".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "prebuilt_bin".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "prebuilt_bootclasspath_fragment".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "prebuilt_bt_firmware".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "prebuilt_build_tool".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "prebuilt_defaults".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "prebuilt_dsp".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "prebuilt_etc".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "prebuilt_etc_cacerts".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "prebuilt_etc_host".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "prebuilt_etc_xml".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "prebuilt_firmware".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "prebuilt_first_stage_ramdisk".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "prebuilt_font".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "prebuilt_framework".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "prebuilt_gpu".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "prebuilt_hidl_interfaces".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "prebuilt_kernel_modules".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "prebuilt_lib".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "prebuilt_media".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "prebuilt_odm".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "prebuilt_optee".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "prebuilt_overlay".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "prebuilt_platform_compat_config".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "prebuilt_priv_app".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "prebuilt_radio".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "prebuilt_renderscript_bitcode".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "prebuilt_res".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "prebuilt_rfs".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "prebuilt_rfsa".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "prebuilt_root".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "prebuilt_root_host".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "prebuilt_sbin".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "prebuilt_stubs_sources".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "prebuilt_system".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "prebuilt_systemserverclasspath_fragment".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "prebuilt_tee".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "prebuilt_tvconfig".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "prebuilt_tvservice".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "prebuilt_usr_hyphendata".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "prebuilt_usr_idc".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "prebuilt_usr_keychars".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "prebuilt_usr_keylayout".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "prebuilt_usr_odml".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "prebuilt_usr_share".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "prebuilt_usr_share_host".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "prebuilt_usr_srec".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "prebuilt_vendor".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "prebuilt_vendor_dlkm".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "prebuilt_vendor_overlay".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "prebuilt_voicepack".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "prebuilt_wallpaper".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "prebuilt_wlc_upt".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "preprocessed_ndk_headers".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "product_config".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "python_binary_host".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "python_defaults".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "python_library".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "python_library_host".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "python_test".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "python_test_host".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "raw_binary".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "recovery_build_prop".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "release_config_contributions".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "removed_package".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "runtime_resource_overlay".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "rust_aconfig_library".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "rust_benchmark".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "rust_benchmark_host".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "rust_binary".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "rust_binary_host".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "rust_bindgen".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "rust_bindgen_host".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "rust_defaults".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "rust_ffi".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "rust_ffi_host".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "rust_ffi_host_shared".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "rust_ffi_host_static".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "rust_ffi_shared".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "rust_ffi_static".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "rust_fuzz".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "rust_fuzz_host".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "rust_library".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "rust_library_dylib".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "rust_library_host".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "rust_library_host_dylib".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "rust_library_host_rlib".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "rust_library_rlib".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "rust_prebuilt_dylib".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "rust_prebuilt_library".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "rust_prebuilt_proc_macro".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "rust_prebuilt_rlib".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "rust_proc_macro".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "rust_protobuf".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "rust_protobuf_host".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "rust_stdlib_prebuilt_filegroup_host".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "rust_stdlib_prebuilt_host".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "rust_test".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "rust_test_host".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "rust_toolchain_library".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "rust_toolchain_library_dylib".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "rust_toolchain_library_rlib".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "rust_toolchain_rustc_prebuilt".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "sanitizer_libraries_txt".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "sdk".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "sdk_snapshot".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "sh_binary".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "sh_binary_host".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "sh_defaults".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "sh_test".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "sh_test_host".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "soong_config_bool_variable".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "soong_config_module_type".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "soong_config_module_type_import".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "soong_config_string_variable".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "soong_config_value_variable".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "soong_filesystem_creator".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "soong_namespace".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "stubs_defaults".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "super_image".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "sysprop_library".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "systemserverclasspath_fragment".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "target_fs_config_gen_filegroup".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "team".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "test_module_config".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "test_module_config_host".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "test_package".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "tradefed_binary_host".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "tradefed_java_library_host".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "vbmeta".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "vintf_data".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "vintf_fragment".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
                CompletionItem {
                    label: "vndk_prebuilt_shared".to_string(),
                    kind: Some(CompletionItemKind::MODULE),
                    ..Default::default()
                },
            ];
            Ok(Some(CompletionResponse::Array(items)))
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
        let text = &params.content_changes[0].text;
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
        self.documents
            .write()
            .await
            .insert(uri, (text.to_string(), bp));
    }
}
