use serenity::{
    builder::ExecuteWebhook,
    http::Http,
    model::webhook::Webhook
};

pub(crate) fn send(websocket_url: String, msg: String, tag: String) {
    tokio::spawn(async move {
        let http = Http::new("");
        let webhook = Webhook::from_url(&http, &websocket_url)
            .await
            .expect("Webhook Failed!");

        let builder = ExecuteWebhook::new().content(msg).username(tag);
        webhook.execute(&http, false, builder).await.expect("Could not execute webhook.");
    });
}