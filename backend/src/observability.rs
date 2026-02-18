use crate::config::Settings;
use tracing_bunyan_formatter::{BunyanFormattingLayer, JsonStorageLayer};
use tracing_log::LogTracer; 
use tracing_subscriber::{EnvFilter, Registry, layer::SubscriberExt};

pub fn init(settings: &Settings) -> Result<(), Box<dyn std::error::Error>> {
    LogTracer::init()?;

    let env_filter =
        EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(&settings.log_level));

    let formatting_layer = BunyanFormattingLayer::new("syrex-backend".into(), std::io::stdout);

    let subscriber = Registry::default()
        .with(env_filter)
        .with(JsonStorageLayer)
        .with(formatting_layer);

    tracing::subscriber::set_global_default(subscriber)?;

    Ok(())
}
