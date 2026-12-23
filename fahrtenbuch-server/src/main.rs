mod api;
mod app;
mod auth;
mod response;
mod session_key;
mod username;
pub(crate) mod utils;

use std::env;

use log::error;

use app::App;

fn env_or(name: &str, default: &str) -> String {
    env::var(name).unwrap_or_else(|_| default.to_string())
}

#[tokio::main]
async fn main() {
    color_backtrace::install();
    pretty_env_logger::formatted_builder()
        .parse_filters(&env_or("RUST_APP_LOG", "trace"))
        .init();

    if let Err(e) = run().await {
        error!("{:?}", e);
        ::std::process::exit(1);
    }
}

async fn run() -> anyhow::Result<()> {
    let app = App::connect("sqlite:data.db").await?;
    //let app = App::connect("sqlite::memory:").await?;
    app.serve(env_or("ADDR", "127.0.0.1:3000")).await?;

    Ok(())
}
