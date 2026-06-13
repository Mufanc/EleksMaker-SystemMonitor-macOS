use anyhow::Result;
use futures_util::SinkExt;
use serde_json::json;
use tokio::sync::watch;
use tokio::time::sleep;
use tokio_tungstenite::{connect_async, tungstenite::Message};
use tracing::{debug, info, warn};

use crate::config::Config;
use crate::discovery::{self, SharedDevices};
use crate::metrics::MetricSnapshot;

pub async fn run_device_task(
    config: Config,
    devices: SharedDevices,
    mut metrics: watch::Receiver<Option<MetricSnapshot>>,
    mac: String,
) -> Result<()> {
    loop {
        let Some(device) = discovery::lookup_device(&devices, &mac).await else {
            info!(device_mac = %mac, "device task exiting because device was removed");
            return Ok(());
        };

        let url = discovery::websocket_url(&device)?;
        info!(device_mac = %mac, url = %url, "connecting websocket");

        match connect_async(&url).await {
            Ok((mut ws, _response)) => {
                info!(device_mac = %mac, "websocket connected");
                loop {
                    if discovery::lookup_device(&devices, &mac).await.is_none() {
                        info!(device_mac = %mac, "device removed while websocket active");
                        return Ok(());
                    }

                    let Some(current) = metrics.borrow().clone() else {
                        if metrics.changed().await.is_err() {
                            warn!(device_mac = %mac, "metrics stream closed");
                            return Ok(());
                        }
                        continue;
                    };

                    let payload = json!({
                        "EM_API": 101,
                        "EM_SYS_DATA1": current.cpu_percent.to_string(),
                        "EM_SYS_DATA2": current.gpu_percent.to_string(),
                        "EM_SYS_DATA3": current.ram_percent.to_string(),
                        "EM_SYS_DATA4": current.cpu_name,
                        "EM_SYS_DATA5": current.gpu_name,
                    });

                    let text = payload.to_string();
                    if let Err(err) = ws.send(Message::Text(text.into())).await {
                        warn!(device_mac = %mac, error = %err, "websocket send failed");
                        break;
                    }

                    debug!(device_mac = %mac, "telemetry sent");

                    if metrics.changed().await.is_err() {
                        warn!(device_mac = %mac, "metrics stream closed");
                        return Ok(());
                    }
                }
            }
            Err(err) => {
                warn!(device_mac = %mac, url = %url, error = %err, "websocket connect failed");
            }
        }

        sleep(config.reconnect_delay()).await;
    }
}
