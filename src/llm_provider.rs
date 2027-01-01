use async_trait::async_trait;
use serde_json::Value;
use core::fmt;

// TODO! implement https://doc.rust-lang.org/std/error/trait.Error.html
#[derive(Debug)]
pub(crate) enum LLMProviderError {
    ServerAPIError(String),
    ClientAPIError(String),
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

#[async_trait]
pub(crate) trait LLMProvider: Send + Sync {
    async fn chat(&self, model: String, messages: Value) -> LLMProviderResult<String>;
    async fn unloadmodels(&self, model: String) -> LLMProviderResult<()>;
    async fn listmodels(&self) -> LLMProviderResult<Vec<String>>;
    fn providername(&self) -> &'static str;
}