use tracing::*;

#[poise::command(slash_command, install_context = "Guild|User")]
pub(crate) async fn ping(
    ctx: crate::commands::Context<'_>,
) -> Result<(), crate::commands::Error> {
    info!("/Ping ran.");
    ctx.say("Pong!").await?;
    Ok(())
}