use actix_web_server::{configuration::get_configuration, startup::Application};
use tracing::subscriber::set_global_default;
use tracing_bunyan_formatter::{BunyanFormattingLayer, JsonStorageLayer};
use tracing_log::LogTracer;
use tracing_subscriber::{EnvFilter, Registry, layer::SubscriberExt};


#[tokio::main]
async fn main() {
    //converts logs to trace spans so tracing subscribers can pick them up
    LogTracer::init().expect("Failed to set logger");

    //configuration for the minimum log level to pick
    //check environment variable RUST_LOG first
    //if cannot parse from RUST_LOG env, then default to "info" logs
    let env_filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("info"));

    //where and how to emit spans,
    //in this case, standard output (terminal)
    //using bunyan, json format
    let formatting_layer = BunyanFormattingLayer::new(
        "rstream".into(),
        std::io::stdout
    );

    //create a subscriber using the filter layer and formatting layer
    let subscriber = Registry::default()
        .with(env_filter)
        .with(JsonStorageLayer)
        .with(formatting_layer);

    //make subscriber active
    set_global_default(subscriber).expect("Failed to set up tracing subscriber");

    let config = get_configuration()
        .expect("failed to get server settings ");
    let app = Application::build(config).await;


    app.run().await
}
