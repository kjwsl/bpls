use crate::parse::{
    ast_type::{AndroidBp, Spanned},
    parser::parse_bp_file,
};

/// Represents a document in the workspace
#[derive(Clone)]
pub struct Document {
    pub text: String,
    pub ast: Option<Spanned<AndroidBp>>,
}

impl Document {
    pub fn new(text: String, ast: Option<Spanned<AndroidBp>>) -> Self {
        Self { text, ast }
    }
    
    pub fn update(&mut self, text: String) -> Result<(), String> {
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