use crate::llm_provider::{LLMProvider, LLMProviderError, LLMProviderResult};
use reqwest::{RequestBuilder, StatusCode};
use serde_json::{Value, json};
use async_trait::async_trait;
use std::error::Error;
use tracing::*;
use core::fmt;

#[derive(Debug)]
pub(crate) struct OpenAIError {
    statuscode: StatusCode,
    message: String,
    r#type: String,
}

impl fmt::Display for OpenAIError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ==> statuscode=\"{}\",type=\"{}\"", self.message, self.statuscode, self.r#type)
    }
}

impl Error for OpenAIError {}

pub(crate) enum ApiError {
    RequestFailed(reqwest::Error),
    ParseError(serde_json::Error),
    OpenAIError(OpenAIError),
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
            ApiError::OpenAIError(error) => LLMProviderError::ServerAPIError(Box::new(error)),
        }
    }
}

#[derive(Clone)]
pub(crate) struct Api {
    host: String,
    key: Option<String>,
    client: reqwest::Client,
}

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

        Ok(Self { 
            host,
            client,
            key
        })
    }

    pub(crate) fn new_with_custom_client(host: String, key: Option<String>, client: reqwest::Client) -> Api {
        Self { host, client, key }
    }

    async fn create_request(rb: RequestBuilder, key: &Option<String>, body: Option<Value>) -> Result<Value, ApiError> {
        let mut request = rb
            .bearer_auth(key.clone().unwrap_or("sk-no-key-required".to_string()));

        if let Some(s) = body {
            request = request.body(s.to_string());
        }

        let response = request
            .send()
            .await
            .map_err(ApiError::RequestFailed)?;

        let statuscode = response.status();

        let responsebody: Value = serde_json::from_str(
                &response.text()
                .await.map_err(ApiError::RequestFailed)?
            )
            .map_err(ApiError::ParseError)?;

        if statuscode.is_server_error() || statuscode.is_client_error() {
            return Err(ApiError::OpenAIError(OpenAIError {
                statuscode,
                message: responsebody["error"]["message"].to_string(),
                r#type: responsebody["error"]["type"].to_string(),
            }))
        }

        debug!("responsebody = {:?}", responsebody);
        
        Ok(responsebody)
    }

    pub(crate) async fn chat_completions_create(&self, model: &str, messages: Value) -> Result<Value, ApiError> {
        let request_body = json!({
            "model": model,
            "messages": messages,
        });

        debug!("Sending request_body: {:?}", request_body);

        Self::create_request(self.client.post(format!("{}/v1/chat/completions", self.host)), &self.key, Some(request_body)).await
    }

    pub(crate) async fn models(&self) -> Result<Value, ApiError> {
        Self::create_request(self.client.get(format!("{}/v1/models", self.host)), &self.key, None).await
    }
}

#[async_trait]
impl LLMProvider for Api {
    async fn chat(&self, model: String, messages: Value) -> LLMProviderResult<String> {
        Ok(self
            .chat_completions_create(&model, messages).await
            .map_err(|e| e.to_llm_provider_error())?
            ["choices"]
            [0]
            ["message"]
            ["content"]
            .as_str()
            .map_or(Err(LLMProviderError::ClientAPIError(Box::<dyn Error + Send + Sync>::from("response.choices.[0].message.content is empty!"))), |s| Ok(s.to_string()))?)
    }
    
    async fn listmodels(&self) -> LLMProviderResult<Vec<String>> {
        self.models()
            .await
            .map_err(|e| e.to_llm_provider_error())?
            ["data"]
            .as_array()
            .map_or(Err(LLMProviderError::ClientAPIError(Box::<dyn Error + Send + Sync>::from("Object.data is missing!"))), |s| Ok(s))?
            .iter()
            .map(|v| 
                v["id"]
                    .as_str()
                    .map_or(Err(LLMProviderError::ClientAPIError(Box::<dyn Error + Send + Sync>::from("Object.data[...].id is missing!"))), |s| Ok(s.to_string()))
            )
            .collect()
    }

    async fn unloadmodels(&self, _model: String) -> LLMProviderResult<()> {
        Err(LLMProviderError::CallNotSupported)
    }

    fn providername(&self) -> &'static str {
        "OpenAI (ChatGPT or another compatible endpoint)"
    }
}