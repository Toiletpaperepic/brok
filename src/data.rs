use serde::Deserialize;
use serenity::{all::prelude::TypeMapKey, model::id::ChannelId};
use crate::openai::Api;

#[derive(Deserialize)]
pub(crate) struct ConfigKeys {
    // Needed services to use this program.
    pub(crate) discord_websocket: Option<String>,
    pub(crate) discord: String,
    pub(crate) openai: Option<String>,
}

#[derive(Deserialize)]
pub(crate) struct Config {
    pub(crate) default_model: String,
    pub(crate) openai_host: String,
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

pub(crate) struct SystemPromptTemplateKey;

impl TypeMapKey for SystemPromptTemplateKey {
    type Value = Option<String>;
}

pub(crate) struct Openai;

impl TypeMapKey for Openai {
    type Value = Api;
}
