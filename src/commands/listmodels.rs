use crate::data;
use tracing::*;

#[poise::command(slash_command)]
pub(crate) async fn listmodels(
    ctx: crate::commands::Context<'_>,
) -> Result<(), crate::commands::Error> {
    info!("/listmodels ran.");

    ctx.say(format!(    
        "{}",
        {
            let data = ctx.serenity_context().data.read().await;

            data.get::<data::LLMProviderkey>().map_or(Err("data::LLMProviderkey is missing!"), |s| Ok(s.clone()))?
        }
        .listmodels()
        .await?
        .iter()
        .map(|v| format!(r"``{}``", v))
        .collect::<Vec<_>>()
        .join("\n")
    )).await?;
    Ok(())
}