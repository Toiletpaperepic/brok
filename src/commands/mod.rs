mod ping;
mod debug;
mod listmodels;
mod unloadmodel;
mod register;
mod ask;
mod autocomplete;

pub(crate) struct Data {} // User data, which is stored and accessible in all command invocations
type Context<'a> = poise::Context<'a, crate::commands::Data, crate::commands::Error>;
type Error = Box<dyn std::error::Error + Send + Sync>;

pub(crate) fn getcommands() -> Vec<poise::Command<Data, Error>> {
    vec![
        ping::ping(),
        debug::debug(),
        listmodels::listmodels(),
        unloadmodel::unloadmodel(),
        register::register(),
        ask::ask(),
    ]
}