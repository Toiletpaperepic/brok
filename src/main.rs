mod webhooklogger;
mod systemprompt;
mod llm_provider;
mod llama_cpp;
mod commands;
mod openai;
mod data;

use crate::{data::Config, webhooklogger::WebhookLogger};
use serde_json::json;
use serenity::{
    all::{
        ActivityData, 
        ContentSafeOptions, 
        OnlineStatus, 
        content_safe
    }, async_trait, model::channel::Message, prelude::*
};
use std::{error::Error, fs, sync::Arc};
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
        async fn inner(ctx: &Context, msg: &Message) -> Result<(), Box<dyn Error + Send + Sync>> {
            let (data, llmprovider) = {
                let data = ctx.data.read().await;

                (
                    data.get::<data::DataKey>().map_or(Err("data::Datakey is missing!"), |s| Ok(s.clone()))?,
                    data.get::<data::LLMProviderkey>().map_or(Err("data::LLMProviderkey is missing!"), |s| Ok(s.clone()))?,
                )
            };

            if msg.author.bot || msg.content.is_empty() {
                return Ok(());
            }

            if msg.channel_id.name(&ctx.http).await.map(|s| s == data.bot_channel).unwrap_or(false) || msg.mentions_me(&ctx.http).await.unwrap_or(false) {
                let reply = if let Some(s) = &msg.referenced_message {
                    if s.author == ctx.http.get_current_user().await?.into() {
                        Some(json!(
                            {"role": "assistant", "content": s.content}
                        ))
                    } 
                    else {None}
                } else {None};

                let mut messages = Vec::from([    
                    json!({"role": "system", "content": crate::systemprompt::systemprompt(&ctx.cache.current_user().name, &msg.author.name, data.system_prompt_template.clone())}),
                ]);
                
                if let Some(s) = reply {
                    messages.push(s);
                }

                messages.push(json!({"role": "user", "content": msg.content_safe(&ctx.cache)}));

                let typing = msg.channel_id.start_typing(&ctx.http);

                let response = llmprovider
                    .chat(data.default_model, json!(messages))
                    .await
                    .map_err(|e| e.to_string())?;

                typing.stop();

                let response_safe = content_safe(&ctx.cache, response, &ContentSafeOptions::default(), &[]);

                msg.channel_id.say(&ctx.http, response_safe).await.map_err(|e| e.to_string())?;
            }

            Ok(())
        }

        if let Err(why) = inner(&ctx, &msg).await  {
            let str = format!("Error sending message: {}", why);
            error!("{str}");

            if let Err(why) = msg.react(&ctx.http, '🚩').await  {
                error!("Error sending reaction: {}", why);
            }

            // if let Err(why) = msg.channel_id.say(&ctx.http, str).await  {
            //     error!("Error sending message: {}", why);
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

    let llmprovider: Arc<dyn llm_provider::LLMProvider + Send + Sync> = match config.llm_provider {
        data::LLMProvider::OpenAI => Arc::new(openai::Api::new(config.llm_provider_host, config.keys.llm_provider_key).unwrap()),
        data::LLMProvider::Llamacpp => Arc::new(llama_cpp::Api::new(config.llm_provider_host, config.keys.llm_provider_key).unwrap()), 
    };

    // --------------poise framework setup--------------
    let framework = poise::Framework::builder()
        .options(poise::FrameworkOptions {
            commands: commands::getcommands(),
            ..Default::default()
        })
        .setup(|_ctx, _ready, _framework| {
            Box::pin(async move {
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
        data.insert::<data::LLMProviderkey>(llmprovider);
    }

    client.start().await.expect("Failed while starting up the client");
}