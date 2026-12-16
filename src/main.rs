mod openai;
mod formater;
mod reporter;

use jiff::ZonedDateTime;
use serde_json::json;
use serde::Deserialize;
use serenity::{
    all::{
        ActivityData, 
        ChannelId, 
        ContentSafeOptions, 
        OnlineStatus, 
        content_safe
    }, 
    async_trait,
    model::{
        channel::Message,
    }, 
    prelude::*
};
use std::fs;
use log::*;

#[derive(Deserialize)]
pub(crate) struct ClientHandlerConfigKeys {
    // Needed services to use this program.
    discord_websocket: String,
    discord: String,
    openai: Option<String>,
}

#[derive(Deserialize)]
pub(crate) struct ClientHandlerConfig {
    openai_host: String,
    bot_channel_id: u64,
    system_file:Option<String>,
    keys: ClientHandlerConfigKeys,
}

struct ClientHandler {
    bot_channel_id: ChannelId,
    system_prompt_template: Option<String>,
    openai: openai::Api,
}

fn systemprompt(ctx: &Context, msg: &Message, template: Option<String>) -> Option<String> {
    template.map(|v| {
        let time = ZonedDateTime::now().strftime("%A, %B %d, %Y %I:%M:%S %p");

        v.
            replace("{TIME}", &time.to_string()).
            replace("{BOT_NAME}", &ctx.cache.current_user().name).
            replace("{AUTHOR}", &msg.author.name)
    })
}

impl ClientHandler {
    fn new(config: ClientHandlerConfig) -> ClientHandler {
        let systemfile = config.system_file.clone().unwrap_or("system_prompt.txt".to_string());

        ClientHandler { 
            system_prompt_template: fs::read_to_string(&systemfile).map_or_else(|e| {warn!("couldn't find system file ({})!: {}.", systemfile, e); None}, Some),
            openai: openai::Api::new(config.openai_host.clone(), config.keys.openai.clone()),
            bot_channel_id: ChannelId::new(config.bot_channel_id),
        }
    }
}

#[async_trait]
impl EventHandler for ClientHandler {
    async fn ready(&self, ctx: Context, botinfo: serenity::all::Ready) {
        info!("Logged into {}", botinfo.user.name);

        let activity = ActivityData::playing(format!("I am {}.", botinfo.user.name));
        let status = OnlineStatus::Idle;
    
        ctx.set_presence(Some(activity), status);
    }

    async fn message(&self, ctx: Context, msg: Message) {
        async fn infnhandle(borrowedself: &ClientHandler, ctx: &Context, msg: &Message) -> Result<(), String> {
            if msg.author.bot || msg.content.is_empty() {
                return Ok(());
            }

            if msg.channel_id == borrowedself.bot_channel_id || msg.mentions_me(&ctx.http).await.unwrap_or(false) {
                let messages = json!([
                    {"role": "system", "content": systemprompt(&ctx, &msg, borrowedself.system_prompt_template.clone())},
                    {"role": "user", "content": msg.content_safe(&ctx.cache)},
                ]);

                let typing = msg.channel_id.start_typing(&ctx.http);

                let response = borrowedself
                    .openai
                    .chat_completions_create("unsloth/Llama-3.2-3B-Instruct-GGUF:Q4_0", messages).await
                    .map_err(|e| format!("{e:?}"))?
                    ["choices"]
                    [0]
                    ["message"]
                    ["content"]
                    .as_str()
                    .map_or(Err("response.choices.[0].message.content is empty!"), |s| Ok(s.to_string()))?;

                typing.stop();

                let response_safe = content_safe(&ctx.cache, response, &ContentSafeOptions::default(), &[]);

                msg.channel_id.say(&ctx.http, response_safe).await.map_err(|e| format!("Error sending message: {e:?}"))?;
            }

            Ok(())
        }

        if let Err(why) = infnhandle(self, &ctx, &msg).await  {
            let str = format!("Error sending message: {why:?}");
            error!("{str}");

            if let Err(why) = msg.react(&ctx.http, '🚩').await  {
                error!("Error sending reaction: {why:?}");
            }

            // if let Err(why) = msg.channel_id.say(&ctx.http, str).await  {
            //     error!("Error sending message: {why:?}");
            // }
        }
    }
}

#[tokio::main]
async fn main() {
    let config: ClientHandlerConfig = toml::from_str(&fs::read_to_string("./config.toml").expect("couldn't read ./config.toml")).unwrap();
    formater::setup(config.keys.discord_websocket.clone());

    let token = config.keys.discord.clone();
    let client_handler = ClientHandler::new(config);

    let intents = GatewayIntents::GUILD_MESSAGES
        | GatewayIntents::DIRECT_MESSAGES
        | GatewayIntents::MESSAGE_CONTENT;

    let mut client =
        Client::builder(token, intents).event_handler(client_handler).await.expect("Failed while setting up the client");

    client.start().await.expect("Failed while starting up the client");
}