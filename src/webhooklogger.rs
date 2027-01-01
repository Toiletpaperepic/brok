use tracing::{Event, Level};
use tracing_subscriber::{Layer, filter::filter_fn, fmt, layer::SubscriberExt, registry::Registry, util::SubscriberInitExt};
use std::fmt::Write;
use serenity::{
    builder::ExecuteWebhook,
    http::Http,
    model::webhook::Webhook
};

pub(crate) struct WebhookLogger {
    websocket_url: String,
}

impl WebhookLogger {
    pub(crate) fn new(websocket_url: String) -> Self {
        Self {
            websocket_url,
        }
    }

    pub(crate) fn register(self) {
        let filter = filter_fn(|metadata| {
            if metadata.target().starts_with("brok") { true } else { *metadata.level() <= Level::WARN }
        });

        Registry::default()
            .with(fmt::Layer::default().with_filter(filter.clone()))
            .with(self.with_filter(filter))
            .init();
    }
}

pub struct StringVisitor<'a> {
    string: &'a mut String,
}

impl tracing::field::Visit for StringVisitor<'_> {
    fn record_debug(&mut self, _field: &tracing::field::Field, value: &dyn std::fmt::Debug) {
        write!(self.string, "{value:?}").unwrap();
    }

    fn record_str(&mut self, _field: &tracing::field::Field, value: &str) {
        self.string.push_str(value);
    }
}

impl<S: tracing::Subscriber> tracing_subscriber::Layer<S> for WebhookLogger {
    fn on_event(&self, event: &Event<'_>, _ctx: tracing_subscriber::layer::Context<'_, S>) {
        let mut message = String::new();
        event.record(&mut StringVisitor {
            string: &mut message,
        });

        let level = event.metadata().level();

        let icon = match *level {
            tracing::Level::TRACE | tracing::Level::DEBUG => "https://cdn.discordapp.com/embed/avatars/5.png",
            tracing::Level::ERROR => "https://cdn.discordapp.com/embed/avatars/4.png",
            tracing::Level::WARN => "https://cdn.discordapp.com/embed/avatars/3.png",
            tracing::Level::INFO => "https://cdn.discordapp.com/embed/avatars/0.png",
        };

        let username = format!("{} - {}", level.as_str(), event.metadata().target());

        let wsurl = self.websocket_url.clone();


        // this sends in the wrong order... 
        tokio::spawn(async move {
            let http = Http::new("");
            let webhook = Webhook::from_url(&http, &wsurl)
                .await
                .expect("Webhook Failed!");

            let builder = ExecuteWebhook::new().content(if message.len() >= 2000 {message.split_at(2000).0} else {&message}).username(username).avatar_url(icon);
            webhook.execute(&http, false, builder).await.expect("Could not execute webhook.");
        });
    }
}