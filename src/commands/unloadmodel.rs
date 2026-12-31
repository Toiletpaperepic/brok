use crate::data;
use tracing::*;

#[poise::command(slash_command, prefix_command)]
pub(crate) async fn unloadmodel(
    ctx: crate::commands::Context<'_>,
    model: String
) -> Result<(), crate::commands::Error> {
    info!("/unloadmodel ran.");

    ctx.say(
        {
            let data = ctx.serenity_context().data.read().await;

            data.get::<data::LLMProviderkey>().map_or(Err("data::LLMProviderkey is missing!"), |s| Ok(s.clone())).unwrap()
        }
        .unloadmodels(model)
        .await
        .map_or_else(|e| {let msg = e.to_string(); error!("{}", e); msg.replace("==>", "\n-#")}, |_| "OK".to_string())
    ).await?;
    Ok(())
}