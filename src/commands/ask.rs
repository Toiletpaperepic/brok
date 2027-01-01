use poise::CreateReply;
use serenity::utils::{ContentSafeOptions, content_safe};
use std::option::Option;
use serde_json::json;
use crate::data;

async fn autocomplete_model(
    ctx: crate::commands::Context<'_>,
    partial: &str,
) -> serenity::builder::CreateAutocompleteResponse {
    let models = {
        let data = ctx.serenity_context().data.read().await;

        data.get::<data::LLMProviderkey>().map_or(Err("data::LLMProviderkey is missing!"), |s| Ok(s)).unwrap().listmodels().await.unwrap()
    };

    let choices = models
        .into_iter()
        .filter(move |name| name.starts_with(partial))
        .map(serenity::builder::AutocompleteChoice::from)
        .collect();

    serenity::builder::CreateAutocompleteResponse::new().set_choices(choices)
}

#[poise::command(slash_command, install_context = "Guild|User", interaction_context = "Guild|BotDm|PrivateChannel")]
pub async fn ask(
    ctx: crate::commands::Context<'_>,
    #[description = "What do you want to know..."]
    msg: String,
    #[description = "Choose a model to use..."]
    #[autocomplete = "autocomplete_model"]
    model: Option<String>,
) -> Result<(), crate::commands::Error> {
    let llmprovider = {
        let data = ctx.serenity_context().data.read().await;

        data.get::<data::LLMProviderkey>().map_or(Err("data::LLMProviderkey is missing!"), |s| Ok(s.clone()))?
    };

    let data = {
        let data = ctx.serenity_context().data.read().await;

        data.get::<data::DataKey>().map_or(Err("data::DataKey is missing!"), |s| Ok(s.clone()))?
    };

    let messages = json!([
        {"role": "system", "content": crate::systemprompt::systemprompt(&ctx.cache().current_user().name, &ctx.author().to_string(), data.system_prompt_template)},
        {"role": "user", "content": content_safe(&ctx.cache(), msg, &ContentSafeOptions::default(), &[])},
    ]);

    let reply = ctx.say("⚙️ Please wait...").await?;

    let response = llmprovider.chat(model.unwrap_or(data.default_model), messages).await.unwrap();

    reply.edit(ctx, CreateReply::new().content(response)).await?;

    Ok(())
}
