use std::time::Duration;

use clap::Parser;

#[derive(Debug, Clone, Parser)]
#[command(author, version, about = "EleksMaker System Monitor")]
pub struct Config {
    #[arg(long, default_value = "0.0.0.0:8765")]
    pub bind_addr: String,

    #[arg(long, default_value_t = 3)]
    pub interval: u64,

    #[arg(long, default_value_t = 5)]
    pub reconnect_delay: u64,

    #[arg(long, default_value_t = 60)]
    pub timeout: u64,
}

impl Config {
    pub fn interval(&self) -> Duration {
        Duration::from_secs(self.interval)
    }

    pub fn reconnect_delay(&self) -> Duration {
        Duration::from_secs(self.reconnect_delay)
    }

    pub fn device_timeout(&self) -> Duration {
        Duration::from_secs(self.timeout)
    }
}
