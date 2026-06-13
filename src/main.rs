mod config;
mod discovery;
mod memory_pressure;
mod metrics;
mod sender;
mod system_profile;
mod vm_stat;

use anyhow::Result;
use clap::Parser;
use tokio::signal;
use tracing::info;
use tracing_subscriber::EnvFilter;

use crate::config::Config;
use crate::metrics::spawn_collection_task;
use crate::system_profile::detect_labels;

#[tokio::main]
async fn main() -> Result<()> {
    init_tracing();

    let config = Config::parse();
    let labels = detect_labels();
    let metrics = spawn_collection_task(config.clone(), labels.clone());

    info!(cpu_name = %labels.cpu_name, gpu_name = %labels.gpu_name, "detected hardware labels");

    let discovery_task = tokio::spawn(discovery::run(config.clone(), metrics));

    tokio::select! {
        result = discovery_task => {
            result??;
        }
        signal = signal::ctrl_c() => {
            signal?;
            info!("received ctrl-c, shutting down");
        }
    }

    Ok(())
}

fn init_tracing() {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));

    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .compact()
        .init();
}
