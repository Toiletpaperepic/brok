use jemalloc_ctl::{stats, epoch};
use std::error::Error;
use crate::data;
use tracing::*;

#[poise::command(slash_command, owners_only)]
pub(super) async fn debug(
    ctx: crate::commands::Context<'_>,
) -> Result<(), crate::commands::Error> {
    info!("/debug ran.");

    epoch::advance().map_err(|e| Box::<dyn Error + Send + Sync>::from(e.to_string()))?;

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

            data.get::<data::DataKey>().map_or(Err("data::DataKey is missing!"), |s| Ok(s.clone()))?
        }.system_prompt_template.unwrap_or("Missing...".to_string()),
        {
            let data = ctx.serenity_context().data.read().await;

            data.get::<data::LLMProviderkey>().map_or(Err("data::LLMProviderkey is missing!"), |s| Ok(s.providername()))?
        },
        stats::allocated::read().map_err(|e| Box::<dyn Error + Send + Sync>::from(e.to_string()))?,
        stats::resident::read().map_err(|e| Box::<dyn Error + Send + Sync>::from(e.to_string()))?
    )).await?;
    Ok(())
}