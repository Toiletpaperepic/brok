use tracing::*;

#[poise::command(slash_command, install_context = "Guild|User", interaction_context = "Guild|BotDm|PrivateChannel")]
pub(super) async fn ping(
    ctx: crate::commands::Context<'_>,
) -> Result<(), crate::commands::Error> {
    info!("/Ping ran.");
    ctx.say("Pong!").await?;
    Ok(())
}