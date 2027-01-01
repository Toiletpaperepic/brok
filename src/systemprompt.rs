use jiff::ZonedDateTime;
use std::ops::Add;

pub(crate) fn systemprompt(current_user: &String, author: &String, template: Option<String>) -> String {
    if let Some(s) = template {
        let time = ZonedDateTime::now().strftime("%A, %B %d, %Y %I:%M:%S %p");

        s   
            .lines()
            .fold(String::new(), |i, x| {if !x.trim().starts_with('#') {i.add(x).add("\n")} else {i}}) // lines starting in '#' get removed.
            .replace("{TIME}", &time.to_string())
            .replace("{BOT_NAME}", current_user)
            .replace("{AUTHOR}", author)
    } else {
        "You are a helpful assistant.".to_string()
    }
}