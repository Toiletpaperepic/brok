use env_logger::{Builder, Env};
use jiff::ZonedDateTime;
use std::io::Write;
use log::Level;

use crate::reporter;

pub(crate) fn setup(websocket_url: String) {
    let env = Env::default()
        .filter_or("RUST_LOG", "brok=trace,warn");

    let mut builder = Builder::from_env(env);

    builder
        .format(move |buf, record| 
            {
                let time = ZonedDateTime::now().strftime("%A, %B %d, %Y %I:%M:%S %p");

                let tag = format!("[{} | {}:{} | {}]: ",
                    time.to_string(),
                    record.file().map(|s| s.to_string()).unwrap_or("Unknown File".to_string()), 
                    record.line().map(|s| s.to_string()).unwrap_or("Unknown Line".to_string()), 
                    record.level(),
                );

                let return_value = writeln!(buf, "{}", format!("{}{}", tag, record.args()));


                reporter::send(websocket_url.clone(), record.args().to_string(), tag);
                // if record.level() == Level::Error {
                // }
                
                return_value
            }
        )
        .init();
}