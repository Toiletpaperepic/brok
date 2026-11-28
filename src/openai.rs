use log::debug;
use serde_json::{Value, json};

#[derive(Debug)]
pub(crate) enum ApiError {
    RequestFailed(reqwest::Error),
    ParseError(serde_json::Error),
}

pub(crate) struct Api {
    host: String,
    key: Option<String>,
    client: reqwest::Client,
}

impl Api {
    pub(crate) fn new(host: String, key: Option<String>) -> Api {
        Api { host, client: reqwest::Client::new(), key }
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
            .map_err(ApiError::RequestFailed)?
            .error_for_status()
            .map_err(ApiError::RequestFailed)?;

        let responsebody = serde_json::from_str(
                &request.text()
                .await.map_err(ApiError::RequestFailed)?
            )
            .map_err(ApiError::ParseError);

        debug!("{:?}", responsebody);
        
        responsebody
    } 
}