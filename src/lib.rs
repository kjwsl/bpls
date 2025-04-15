//! Bpls - LSP server for Android.bp files
mod backend;
mod document;
pub mod documentation;
mod highlighting;
mod lsp;
pub mod parse;

#[cfg(test)]
mod tests;

pub use backend::Backend;
pub use highlighting::{DocumentHighlightProvider, SemanticTokensProvider};
pub use lsp::{
    CompletionProvider, DocumentFormattingProvider, DocumentSymbolProvider, HoverProvider,
};
