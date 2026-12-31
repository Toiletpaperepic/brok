use crate::llm_provider::{LLMProvider, LLMProviderError};
use async_trait::async_trait;
use serde_json::Value;

pub(crate) enum ApiError {
}

#[derive(Clone)]
pub(crate) struct Api {
}

impl Api {
    pub(crate) fn new(host: String, key: Option<String>) -> Api {
        todo!()
    }
}

#[async_trait]
impl LLMProvider for Api {
    async fn chat(&self, model: String, messages: Value) -> Result<String, LLMProviderError> {
        todo!();
    }
    
    async fn listmodels(&self) -> Result<Vec<String>, LLMProviderError> {
        todo!();
    }
}