use async_trait::async_trait;
use serde_json::Value;
use core::fmt;

#[derive(Debug)]
pub(crate) enum LLMProviderError {
    ServerAPIError(String),
    ClientAPIError(String),
    UnknownAPIError,
}

impl fmt::Display for LLMProviderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LLMProviderError::ServerAPIError(s) => write!(f, "Server had a error: {}", s),
            LLMProviderError::ClientAPIError(s) => write!(f, "Client had a error: {}", s),
            LLMProviderError::UnknownAPIError => write!(f, "Unknown API Error"),
        }
    }
}

#[async_trait]
pub(crate) trait LLMProvider: Send + Sync {
    async fn chat(&self, model: String, messages: Value) -> Result<String, LLMProviderError>;
    async fn listmodels(&self) -> Result<Vec<String>, LLMProviderError>;
}