use serde::Deserialize;
use serenity::{all::prelude::TypeMapKey, model::id::ChannelId};
use crate::openai::Api;

#[derive(Deserialize)]
pub(crate) struct ClientHandlerConfigKeys {
    // Needed services to use this program.
    pub(crate) discord_websocket: Option<String>,
    pub(crate) discord: String,
    pub(crate) openai: Option<String>,
}

#[derive(Deserialize)]
pub(crate) struct ClientHandlerConfig {
    pub(crate) openai_host: String,
    pub(crate) bot_channel_id: u64,
    pub(crate) system_file:Option<String>,
    pub(crate) keys: ClientHandlerConfigKeys,
}

pub(crate) struct BotChannelId;
impl TypeMapKey for BotChannelId {
    type Value = ChannelId;
}

pub(crate) struct SystemPromptTemplate;

impl TypeMapKey for SystemPromptTemplate {
    type Value = Option<String>;
}

pub(crate) struct Openai;

impl TypeMapKey for Openai {
    type Value = Api;
}
