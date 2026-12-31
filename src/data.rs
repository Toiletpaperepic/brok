use serenity::all::prelude::TypeMapKey;
use serde::Deserialize;
use std::sync::Arc;
use crate::llm_provider;

#[derive(Deserialize)]
pub(crate) struct ConfigKeys {
    // Needed services to use this program.
    pub(crate) discord_websocket: Option<String>,
    pub(crate) discord: String,
    pub(crate) llm_provider_key: Option<String>,
}

#[derive(Deserialize)]
pub(crate) enum LLMProvider {
    OpenAI,
    Llamacpp,
}

#[derive(Deserialize)]
pub(crate) struct Config {
    pub(crate) default_model: String,
    pub(crate) llm_provider_host: String,
    pub(crate) llm_provider: LLMProvider,
    pub(crate) bot_channel: String,
    pub(crate) system_file: Option<String>,
    pub(crate) keys: ConfigKeys,
}

// data needed once the event loop starts
#[derive(Clone)]
pub(crate) struct Data {
    pub(crate) bot_channel: String,
    pub(crate) default_model: String,
    pub(crate) system_prompt_template: Option<String>,
}

pub(crate) struct DataKey;
impl TypeMapKey for DataKey {
    type Value = Data;
}

pub(crate) struct LLMProviderkey;
impl TypeMapKey for LLMProviderkey {
    type Value = Arc<dyn llm_provider::LLMProvider + Send + Sync>;
}
