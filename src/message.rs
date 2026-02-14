use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    pub role: String, //
    pub parts: Vec<Part>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Part {
    pub text: String,
}

impl Message {
    // Helper function that create user message
    pub fn user(text: String) -> Self {
        Message {
            role: "user".to_string(),
            parts: vec![Part { text }],
        }
    }

    // Helper function that create model message
    pub fn model(text: String) -> Self {
        Message {
            role: "model".to_string(),
            parts: vec![Part { text }],
        }
    }
}
