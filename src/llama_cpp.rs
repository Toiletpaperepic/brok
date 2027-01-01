use crate::{llm_provider::{self, LLMProvider, LLMProviderResult, LLMProviderError}, openai};
use async_trait::async_trait;
use serde_json::{Value, json};
use reqwest::StatusCode;
use std::error::Error;
use tracing::*;
use core::fmt;

#[derive(Debug)]
struct LlamaCPPError {
    statuscode: StatusCode,
    message: String,
    r#type: String,
}

impl fmt::Display for LlamaCPPError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ==> statuscode=\"{}\",type=\"{}\"", self.message, self.statuscode, self.r#type)
    }
}

impl Error for LlamaCPPError {}

enum ApiError {
    RequestFailed(reqwest::Error),
    ParseError(serde_json::Error),
    LlamaCPPError(LlamaCPPError),
}

impl ApiError {
    fn to_llm_provider_error(self) -> LLMProviderError {
        match self {
            ApiError::RequestFailed(mut error) => {
                error = error.without_url();

                if let Some(s) = error.status() {
                    if s.is_client_error() {
                        LLMProviderError::ClientAPIError(Box::new(error))
                    } else if s.is_server_error() {
                        LLMProviderError::ServerAPIError(Box::new(error))
                    } else {
                        assert!(s.is_informational() || s.is_redirection());
                        LLMProviderError::UnknownAPIError
                    }

                } else {
                    LLMProviderError::ClientAPIError(Box::new(error))
                }
            },
            ApiError::ParseError(error) => LLMProviderError::ClientAPIError(Box::new(error)),
            ApiError::LlamaCPPError(error) => LLMProviderError::ServerAPIError(Box::new(error)),
        }
    }
}

#[derive(Clone)]
pub(crate) struct Api {
    host: String,
    key: Option<String>,
    client: reqwest::Client,
    openai: openai::Api,
}

/// a wrapper for openai::Api but adds LLMProvider.unloadmodels for llama.cpp
impl Api {
    pub(crate) fn new(host: String, key: Option<String>) -> Result<Api, Box<dyn Error + Send + Sync>> {
        info!("Initialising Http client");
        let client = reqwest::Client::builder().user_agent(
            concat!(
                env!("CARGO_PKG_NAME"),
                "/",
                env!("CARGO_PKG_VERSION")
            )
        ).build()?;
        
        Ok(Api { 
            openai: openai::Api::new_with_custom_client(host.clone(), key.clone(), client.clone() /* client is just a Arc<_> anyways */), 
            host,
            key,
            client
        })
    }
}

#[async_trait]
impl LLMProvider for Api {
    async fn chat(&self, model: String, messages: Value) -> LLMProviderResult<String> {
        self.openai.chat(model, messages).await
    }
    
    async fn listmodels(&self) -> LLMProviderResult<Vec<String>> {
        self.openai.listmodels().await
    }

    async fn unloadmodels(&self, model: String) -> LLMProviderResult<()> {
        let request_body = json!({
            "model": model,
        });

        debug!("Sending request_body: {:?}", request_body);

        let response = self.client.post(format!("{}/models/unload", self.host))
            .bearer_auth(self.key.clone().unwrap_or("sk-no-key-required".to_string()))
            .body(request_body.to_string())
            .send()
            .await
            .map_err(ApiError::RequestFailed).map_err(|e| e.to_llm_provider_error())?;

        let statuscode = response.status();

        let responsebody: Value = serde_json::from_str(
                &response.text()
                .await.map_err(ApiError::RequestFailed).map_err(|e| e.to_llm_provider_error())?
            )
            .map_err(ApiError::ParseError).map_err(|e| e.to_llm_provider_error())?;

        if statuscode.is_server_error() || statuscode.is_client_error() {
            return Err(ApiError::LlamaCPPError(LlamaCPPError {
                statuscode,
                message: responsebody["error"]["message"].to_string(),
                r#type: responsebody["error"]["type"].to_string(),
            }).to_llm_provider_error())
        }

        if let Some(s) = responsebody["success"].as_bool() {
            if s {
                Ok(())
            } else {
                Err(llm_provider::LLMProviderError::ClientAPIError(Box::<dyn Error + Send + Sync>::from("Object.success is missing!")))
            }
            
        } else {
            Err(llm_provider::LLMProviderError::ClientAPIError(Box::<dyn Error + Send + Sync>::from("Object.success is missing!")))
        }
    }

    fn providername(&self) -> &'static str {
        "llama.cpp"
    }
}