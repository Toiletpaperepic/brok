use crate::data;
use tracing::*;

pub(super) async fn autocomplete_model(
    ctx: crate::commands::Context<'_>,
    partial: &str,
) -> serenity::builder::CreateAutocompleteResponse {
    async fn inner(ctx: &crate::commands::Context<'_>) -> Result<Vec<String>, crate::commands::Error> {
        let data = ctx.serenity_context().data.read().await;

        Ok(data.get::<data::LLMProviderkey>().map_or(Err("data::LLMProviderkey is missing!"), |s| Ok(s))?.listmodels().await.map_err(Box::new)?)
    }

    let models = inner(&ctx).await;

    let choices = match models {
        Ok(s) => {
            s
                .into_iter()
                .filter(move |name| name.starts_with(partial))
                .map(serenity::builder::AutocompleteChoice::from)
                .collect()
        },
        Err(e) => {
            error!("An error has occured: {}", e);
            Vec::new()
        },
    };

    serenity::builder::CreateAutocompleteResponse::new().set_choices(choices)
}
