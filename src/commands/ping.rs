use tracing::*;

#[poise::command(slash_command, prefix_command)]
pub(crate) async fn ping(
    ctx: crate::commands::Context<'_>,
) -> Result<(), crate::commands::Error> {
    info!("/Ping ran.");
    ctx.say("Pong!").await?;
    Ok(())
}