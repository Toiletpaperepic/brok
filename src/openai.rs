use core::fmt;

use reqwest::StatusCode;
use serde_json::{Value, json};
use tracing::*;

pub(crate) struct OpenAIError {
    statuscode: StatusCode,
    message: String,
    r#type: String,
}

impl fmt::Display for OpenAIError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "statuscode=\"{}\",message=\"{}\",type=\"{}\"", self.statuscode, self.message, self.r#type)
    }
}

pub(crate) enum ApiError {
    RequestFailed(reqwest::Error),
    ParseError(serde_json::Error),
    OpenAIError(OpenAIError),
}

#[derive(Clone)]
pub(crate) struct Api {
    host: String,
    key: Option<String>,
    client: reqwest::Client,
}

impl Api {
    pub(crate) fn new(host: String, key: Option<String>) -> Api {
        info!("Initialising Http client");
        let client = reqwest::Client::builder().user_agent(
            concat!(
                env!("CARGO_PKG_NAME"),
                "/",
                env!("CARGO_PKG_VERSION")
            )
        ).build().unwrap();
        Api { host, client, key }
    }

    pub(crate) async fn chat_completions_create(&self, model: &str, messages: Value) -> Result<Value, ApiError> {
        let requestbody = json!({
            "model": model,
            "messages": messages,
        });

        debug!("Sending requestbody: {:?}", requestbody);

        let request = self.client.post(format!("{}/v1/chat/completions", self.host))
            .bearer_auth(self.key.clone().unwrap_or("no-key".to_string()))
            .body(requestbody.to_string())
            .send()
            .await
            .map_err(ApiError::RequestFailed)?;

        let statuscode = request.status();

        let responsebody: Value = serde_json::from_str(
                &request.text()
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

        debug!("{:?}", responsebody);
        
        Ok(responsebody)
    } 
}