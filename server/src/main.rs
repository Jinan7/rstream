use actix_web_server::{configuration::get_configuration, startup::Application};
use tracing_log::LogTracer;

#[tokio::main]
async fn main() {
    
    LogTracer::init().expect("failed to set up logger");
    let config = get_configuration()
        .expect("failed to get server settings ");
    let app = Application::build(config).await;


    app.run().await
}
