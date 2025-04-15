#[cfg(test)]
mod tests {
    use crate::bp::Backend;
    
    #[test]
    fn test_backend_creation() {
        let client = tower_lsp::Client::new(tower_lsp::ClientSocket::Stdout);
        let _backend = Backend::new(client);
        assert!(true); // If we got here, it compiles
    }
} 