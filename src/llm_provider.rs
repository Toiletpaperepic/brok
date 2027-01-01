use async_trait::async_trait;
use serde_json::Value;
use core::fmt;
use std::error::Error;

#[derive(Debug)]
pub(crate) enum LLMProviderError {
    ServerAPIError(Box<dyn Error + Send + Sync>),
    ClientAPIError(Box<dyn Error + Send + Sync>),
    CallNotSupported,
    UnknownAPIError,
}

pub(crate) type LLMProviderResult<T> = Result<T, LLMProviderError>;

impl fmt::Display for LLMProviderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LLMProviderError::ServerAPIError(s) => write!(f, "Server had a error: {}", s),
            LLMProviderError::ClientAPIError(s) => write!(f, "Client had a error: {}", s),
            LLMProviderError::UnknownAPIError => write!(f, "Unknown API error"),
            LLMProviderError::CallNotSupported => write!(f, "Call not supported"),
        }
    }
}

impl Error for LLMProviderError {}

#[async_trait]
pub(crate) trait LLMProvider: Send + Sync {
    async fn chat(&self, model: String, messages: Value) -> LLMProviderResult<String>;
    async fn unloadmodels(&self, model: String) -> LLMProviderResult<()>;
    async fn listmodels(&self) -> LLMProviderResult<Vec<String>>;
    fn providername(&self) -> &'static str;
}