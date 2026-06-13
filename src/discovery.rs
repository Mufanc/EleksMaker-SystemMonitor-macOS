use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use anyhow::Result;
use serde::Deserialize;
use tokio::net::UdpSocket;
use tokio::sync::{Mutex, watch};
use tracing::{debug, info, warn};

use crate::config::Config;
use crate::metrics::MetricSnapshot;
use crate::sender;

#[derive(Debug, Clone)]
pub struct DiscoveredDevice {
    pub device_type: String,
    pub mac: String,
    pub ip: String,
    pub version: Option<String>,
    pub last_seen: Instant,
    pub task_started: bool,
}

#[derive(Debug, Deserialize)]
struct UdpAdvertisement {
    device: String,
    mac: String,
    ip: Option<String>,
    version: Option<String>,
}

pub type SharedDevices = Arc<Mutex<HashMap<String, DiscoveredDevice>>>;

pub async fn run(config: Config, metrics: watch::Receiver<Option<MetricSnapshot>>) -> Result<()> {
    let devices: SharedDevices = Arc::new(Mutex::new(HashMap::new()));
    let cleanup_devices = Arc::clone(&devices);
    let cleanup_timeout = config.device_timeout();

    tokio::spawn(async move {
        cleanup_loop(cleanup_devices, cleanup_timeout).await;
    });

    let socket = UdpSocket::bind(&config.bind_addr).await?;
    info!(bind_addr = %config.bind_addr, "listening for device broadcasts");

    let mut buffer = vec![0_u8; 65_535];
    loop {
        let (len, addr) = socket.recv_from(&mut buffer).await?;
        let text = match std::str::from_utf8(&buffer[..len]) {
            Ok(text) => text,
            Err(err) => {
                debug!(error = %err, from = %addr, "ignored non-utf8 UDP packet");
                continue;
            }
        };

        let adv: UdpAdvertisement = match serde_json::from_str(text) {
            Ok(ad) => ad,
            Err(err) => {
                debug!(error = %err, from = %addr, payload = text, "ignored non-json UDP packet");
                continue;
            }
        };

        if adv.device.is_empty() || adv.mac.is_empty() {
            continue;
        }

        let ip = adv.ip.unwrap_or_else(|| addr.ip().to_string());
        let should_spawn = update_device(
            Arc::clone(&devices),
            DiscoveredDevice {
                device_type: adv.device,
                mac: adv.mac,
                ip,
                version: adv.version,
                last_seen: Instant::now(),
                task_started: false,
            },
        )
        .await;

        if let Some(mac) = should_spawn {
            let task_devices = Arc::clone(&devices);
            let task_config = config.clone();
            let task_metrics = metrics.clone();

            tokio::spawn(async move {
                if let Err(err) =
                    sender::run_device_task(task_config, task_devices, task_metrics, mac.clone())
                        .await
                {
                    warn!(device_mac = %mac, error = %err, "device sender task exited with error");
                }
            });
        }
    }
}

async fn update_device(devices: SharedDevices, incoming: DiscoveredDevice) -> Option<String> {
    let mut lock = devices.lock().await;

    match lock.get_mut(&incoming.mac) {
        Some(device) => {
            device.device_type = incoming.device_type;
            device.ip = incoming.ip;
            device.version = incoming.version;
            device.last_seen = incoming.last_seen;
            None
        }
        None => {
            let mac = incoming.mac.clone();
            let mut device = incoming;
            device.task_started = true;
            info!(device_mac = %device.mac, device_type = %device.device_type, ip = %device.ip, "discovered new device");
            lock.insert(device.mac.clone(), device);
            Some(mac)
        }
    }
}

async fn cleanup_loop(devices: SharedDevices, timeout: Duration) {
    let interval = timeout.min(Duration::from_secs(10));
    loop {
        tokio::time::sleep(interval).await;

        let now = Instant::now();
        let mut lock = devices.lock().await;

        lock.retain(|mac, device| {
            let keep = now.duration_since(device.last_seen) <= timeout;
            if !keep {
                info!(device_mac = %mac, ip = %device.ip, "removing expired device");
            }
            keep
        });
    }
}

pub async fn lookup_device(devices: &SharedDevices, mac: &str) -> Option<DiscoveredDevice> {
    devices.lock().await.get(mac).cloned()
}

pub fn websocket_url(device: &DiscoveredDevice) -> Result<String> {
    Ok(format!("ws://{}/ws", device.ip))
}
