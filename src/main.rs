use bpls::bp::Backend;
use tower_lsp::{LspService, Server};

#[tokio::main]
async fn main() {
    let stdin = tokio::io::stdin();
    let stdout = tokio::io::stdout();

    let (server, socket) = LspService::new(Backend::new);
    Server::new(stdin, stdout, socket).serve(server).await;
}
