use actix_web_server::{configuration::get_configuration, startup::Application};
use tracing::subscriber::set_global_default;
use tracing_log::LogTracer;
use tracing_subscriber::Registry;

#[tokio::main]
async fn main() {
    LogTracer::init().expect("Failed to set up logger");
    let subscriber = Registry::default();
    set_global_default(subscriber).expect("failed to set subscriber");
    let config = get_configuration()
        .expect("failed to get server settings ");
    let app = Application::build(config).await;


    app.run().await
}
