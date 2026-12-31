use jemalloc_ctl::{stats, epoch};
use crate::data;
use tracing::*;

#[poise::command(slash_command, prefix_command)]
pub(crate) async fn debug(
    ctx: crate::commands::Context<'_>,
) -> Result<(), crate::commands::Error> {
    info!("/debug ran.");

    epoch::advance().unwrap();

    ctx.say(format!(    
        "env!(\"CARGO_PKG_VERSION\") = {}\n\
        env!(\"TARGET_ARCH\") = {}\n\
        env!(\"GIT_HASH\") = {}\n\
        systemprompt = {:?}\n\
        LLM provider -> {}\n\
        {} bytes allocated/{} bytes resident",
        env!("CARGO_PKG_VERSION"),
        env!("TARGET_ARCH"),
        env!("GIT_HASH"),
        {
            let data = ctx.serenity_context().data.read().await;

            data.get::<data::DataKey>().map_or(Err("data::DataKey is missing!"), |s| Ok(s.clone())).unwrap()
        }.system_prompt_template.unwrap_or("Missing...".to_string()),
        {
            let data = ctx.serenity_context().data.read().await;

            data.get::<data::LLMProviderkey>().map_or(Err("data::LLMProviderkey is missing!"), |s| Ok(s.providername())).unwrap()
        },
        stats::allocated::read().unwrap(),
        stats::resident::read().unwrap()
    )).await?;
    Ok(())
}