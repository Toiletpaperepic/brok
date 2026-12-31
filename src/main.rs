mod systemprompt;
mod commands;
mod openai;
mod data;
mod webhooklogger;

use crate::{data::Config, webhooklogger::WebhookLogger};
use serde_json::json;
use serenity::{
    all::{
        ActivityData, 
        ContentSafeOptions, 
        OnlineStatus, 
        content_safe
    }, async_trait, model::
        channel::Message
    , prelude::*
};
use std::fs;
use tracing::*;

#[global_allocator]
static ALLOC: jemallocator::Jemalloc = jemallocator::Jemalloc;

struct ClientHandler;

#[async_trait]
impl EventHandler for ClientHandler {
    async fn ready(&self, ctx: Context, botinfo: serenity::all::Ready) {
        info!("Logged into {}!", botinfo.user.name);

        let activity = ActivityData::playing(format!("I am {}.", botinfo.user.name));
        let status = OnlineStatus::Idle;
    
        ctx.set_presence(Some(activity), status);
    }

    async fn message(&self, ctx: Context, msg: Message) {
        async fn infnhandle(ctx: &Context, msg: &Message) -> Result<(), String> {
            let (data, openai) = {
                let data = ctx.data.read().await;

                (
                    data.get::<data::DataKey>().map_or(Err("data::Datakey is missing!"), |s| Ok(s.clone()))?,
                    data.get::<data::Openai>().map_or(Err("data::Openai is missing!"), |s| Ok(s.clone()))?,
                )
            };

            if msg.author.bot || msg.content.is_empty() {
                return Ok(());
            }

            if msg.channel_id.name(&ctx.http).await.map(|s| s == data.bot_channel).unwrap_or(false) || msg.mentions_me(&ctx.http).await.unwrap_or(false) {
                let messages = json!([
                    {"role": "system", "content": crate::systemprompt::systemprompt(&ctx, &msg, data.system_prompt_template.clone())},
                    {"role": "user", "content": msg.content_safe(&ctx.cache)},
                ]);

                let typing = msg.channel_id.start_typing(&ctx.http);

                let response = openai
                    .chat_completions_create(&data.default_model, messages).await
                    .map_err(|e| format!("{}", match e {
                        openai::ApiError::RequestFailed(error) => error.without_url().to_string(),
                        openai::ApiError::ParseError(error) => error.to_string(),
                        openai::ApiError::OpenAIError(error) => error.to_string(),
                    }))?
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

        if let Err(why) = infnhandle(&ctx, &msg).await  {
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
    let config: Config = toml::from_str(&fs::read_to_string("./config.toml").expect("couldn't read ./config.toml")).unwrap();

    if let Some(s) = config.keys.discord_websocket {
        WebhookLogger::new(s).register();
    } else {
        tracing_subscriber::fmt::init();
    }

    // --------------poise framework setup--------------

    let framework = poise::Framework::builder()
        .options(poise::FrameworkOptions {
            commands: commands::getcommands(),
            ..Default::default()
        })
        .setup(|ctx, _ready, framework| {
            Box::pin(async move {
                poise::builtins::register_globally(ctx, &framework.options().commands).await?;
                Ok(crate::commands::Data {})
            })
        })
        .build();
    
    // --------------------------------------------------

    let intents = GatewayIntents::GUILD_MESSAGES
        | GatewayIntents::DIRECT_MESSAGES
        | GatewayIntents::MESSAGE_CONTENT;

    let mut client =
        Client::builder(config.keys.discord, intents)
            .framework(framework)
            .event_handler(ClientHandler).await.expect("Failed while setting up the client");
    
    let openai_api = openai::Api::new(config.openai_host, config.keys.openai);

    let datakey = data::Data { 
        bot_channel: config.bot_channel, 
        default_model: config.default_model, 
        system_prompt_template: {
            let systemfile = config.system_file.unwrap_or("system_prompt.txt".to_string());
            fs::read_to_string(&systemfile).map_or_else(|e| {warn!("couldn't find system file ({})!: {}.", systemfile, e); None}, Some)
        },
    };
    
    // at the end of this scope, ``data`` will relock.
    {
        let mut data = client.data.write().await;

        data.insert::<data::DataKey>(datakey);
        data.insert::<data::Openai>(openai_api);
    }

    client.start().await.expect("Failed while starting up the client");
}