#[poise::command(prefix_command)]
pub async fn register(ctx: crate::commands::Context<'_>) -> Result<(), crate::commands::Error> {
    poise::builtins::register_application_commands_buttons(ctx).await?;
    Ok(())
}
