mod openai;

use env_logger::Env;
use jiff::ZonedDateTime;
use serde_json::json;
use serde::Deserialize;
use serenity::all::{ActivityData, ChannelId, ContentSafeOptions, OnlineStatus, UserId, content_safe};
use serenity::model::channel::Message;
use serenity::async_trait;
use serenity::prelude::*;
use std::fs;
use log::*;

#[derive(Deserialize)]
pub(crate) struct ClientHandlerConfigKeys {
    // Needed services to use this program.
    discord: String,
    openai: Option<String>,
    
}

#[derive(Deserialize)]
pub(crate) struct ClientHandlerConfig {
    keys: ClientHandlerConfigKeys,
    openai_host: String,
    bot_channel_id: u64,
    bot_owner: u64,
    system_file:Option<String>,
    main_guild: u64,
}

struct ClientHandler {
    bot_channel_id: ChannelId,
    system_prompt_template: Option<String>, 
    bot_owner: UserId,
    main_guild: ChannelId,
    config: ClientHandlerConfig,
    openai: openai::Api,
}

fn systemprompt(ctx: &Context, msg: &Message, template: Option<String>) -> Option<String> {
    return template.map(|v| {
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
            openai: openai::Api::new(config.openai_host.clone(), config.keys.openai.clone()),
            main_guild: ChannelId::new(config.main_guild),
            bot_channel_id: ChannelId::new(config.bot_channel_id),
            bot_owner: UserId::new(config.bot_owner),
            system_prompt_template: fs::read_to_string(&systemfile).map_or_else(|e| {warn!("couldn't find system file ({})!: {}.", &systemfile, e); None}, |v| Some(v)),
            config,
        }
    }
}

#[async_trait]
impl EventHandler for ClientHandler {
    async fn ready(&self, ctx: Context, botinfo: serenity::all::Ready) {
        info!("Logged into {}", botinfo.user.name);

        let activity = ActivityData::playing(format!("I am {}.", botinfo.user.name));
        let status = OnlineStatus::DoNotDisturb;
    
        ctx.set_presence(Some(activity), status);
    }

    async fn message(&self, ctx: Context, msg: Message) {
        if msg.author.bot || msg.content.is_empty() {
            return;
        }

        if msg.channel_id == self.bot_channel_id || msg.mentions_me(&ctx.http).await.unwrap_or(false) {
            let messages = json!([
                {"role": "system", "content": systemprompt(&ctx, &msg, self.system_prompt_template.clone())},
                {"role": "user", "content": msg.content_safe(&ctx.cache)},
            ]);

            let typing = msg.channel_id.start_typing(&ctx.http);

            let response = match self.openai.chat_completions_create("arzaan789/qwen2-0.5b-uncensored:Q8_0", messages).await {
                Err(e) => {
                    error!("{e:?}");

                    if let Err(why) = msg.channel_id.say(&ctx.http, format!("{:?}", e)).await {
                        error!("Error sending message: {why:?}");
                    }

                    return;
                },
                Ok(v) => v,
            }["choices"][0]["message"]["content"].as_str().expect("response.choices.[0].message.content is empty!").to_string();

            typing.stop();

            let response_safe = content_safe(&ctx.cache, &response, &ContentSafeOptions::default(), &[]);

            if let Err(why) = msg.channel_id.say(&ctx.http, response_safe).await {
                error!("Error sending message: {why:?}");
            }
        }
    }
}

#[tokio::main]
async fn main() {
    let env = Env::default()
        .filter_or("RUST_LOG", "brok=trace,warn");
        // .write_style_or("RUST_LOG_STYLE", "always");

    env_logger::init_from_env(env);

    info!("Hello, World!");

    let intents = GatewayIntents::GUILD_MESSAGES
        | GatewayIntents::DIRECT_MESSAGES
        | GatewayIntents::MESSAGE_CONTENT;

    let config: ClientHandlerConfig = toml::from_str(&fs::read_to_string("./config.toml").expect("couldn't read ./config.toml")).unwrap();
    let token = config.keys.discord.clone();
    let client_handler = ClientHandler::new(config);

    let mut client =
        Client::builder(token, intents).event_handler(client_handler).await.expect("Failed while setting up the client");

    client.start().await.expect("Failed while starting up the client");
}