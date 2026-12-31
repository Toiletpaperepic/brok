use serenity::{all::prelude::Context, model::channel::Message};
use jiff::ZonedDateTime;
use std::ops::Add;

pub(crate) fn systemprompt(ctx: &Context, msg: &Message, template: Option<String>) -> String {
    if let Some(s) = template {
        let time = ZonedDateTime::now().strftime("%A, %B %d, %Y %I:%M:%S %p");

        s   
            .lines()
            .fold(String::new(), |i, x| {if !x.trim().starts_with('#') {i.add(x).add("\n")} else {i}}) // lines starting in '#' get removed.
            .replace("{TIME}", &time.to_string())
            .replace("{BOT_NAME}", &ctx.cache.current_user().name)
            .replace("{AUTHOR}", &msg.author.name)
    } else {
        "You are a helpful assistant.".to_string()
    }
}