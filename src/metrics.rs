use std::thread;
use std::time::Instant;
use sysinfo::{CpuRefreshKind, MemoryRefreshKind, System};
use tokio::sync::watch;
use tokio::task;
use tracing::{debug, warn};

use crate::config::Config;
use crate::memory_pressure;
use crate::system_profile::DeviceLabels;
use crate::vm_stat::VmStats;

#[derive(Debug, Clone)]
pub struct MetricSnapshot {
    pub cpu_percent: u8,
    pub gpu_percent: u8,
    pub ram_percent: u8,
    pub cpu_name: String,
    pub gpu_name: String,
}

pub struct MetricCollector {
    labels: DeviceLabels,
    system: System,
    gpu_sampler: Option<macmon::Sampler>,
}

pub fn spawn_collection_task(
    config: Config,
    labels: DeviceLabels,
) -> watch::Receiver<Option<MetricSnapshot>> {
    let (tx, rx) = watch::channel(None);

    task::spawn_blocking(move || {
        let mut collector = MetricCollector::new(labels);
        let interval = config.interval();

        loop {
            let started_at = Instant::now();
            let snapshot = collector.collect(&config);

            if tx.send(Some(snapshot)).is_err() {
                break;
            }

            if let Some(remaining) = interval.checked_sub(started_at.elapsed()) {
                thread::sleep(remaining);
            }
        }
    });

    rx
}

impl MetricCollector {
    pub fn new(labels: DeviceLabels) -> Self {
        let mut system = System::new();

        system.refresh_cpu_specifics(CpuRefreshKind::default().with_cpu_usage());
        system.refresh_memory_specifics(MemoryRefreshKind::everything());

        let gpu_sampler = match macmon::Sampler::new() {
            Ok(sampler) => Some(sampler),
            Err(err) => {
                warn!(error = %err, "failed to initialize macmon sampler, GPU usage will fallback to 0");
                None
            }
        };

        Self {
            labels,
            system,
            gpu_sampler,
        }
    }

    pub fn collect(&mut self, config: &Config) -> MetricSnapshot {
        let gpu_percent = match self.gpu_sampler.as_mut() {
            Some(sampler) => match sampler.get_metrics((config.interval * 1000) as u32) {
                Ok(metrics) => clamp_percent(metrics.gpu_usage.1 * 100.0),
                Err(err) => {
                    warn!(error = %err, "failed to collect GPU metrics");
                    0
                }
            },
            None => 0,
        };

        self.system
            .refresh_cpu_specifics(CpuRefreshKind::default().with_cpu_usage());
        self.system
            .refresh_memory_specifics(MemoryRefreshKind::default().with_ram());

        let cpu_percent = average_cpu_usage(&self.system);
        let ram_percent = memory_pressure_percent(&self.system);

        debug!(
            cpu_percent,
            gpu_percent, ram_percent, "collected metrics snapshot"
        );

        MetricSnapshot {
            cpu_percent,
            gpu_percent,
            ram_percent,
            cpu_name: self.labels.cpu_name.clone(),
            gpu_name: self.labels.gpu_name.clone(),
        }
    }
}

fn average_cpu_usage(system: &System) -> u8 {
    let cpus = system.cpus();
    if cpus.is_empty() {
        return 0;
    }

    let total: f32 = cpus.iter().map(|cpu| cpu.cpu_usage()).sum();
    clamp_percent(total / cpus.len() as f32)
}

fn memory_pressure_percent(system: &System) -> u8 {
    if let Ok(pressure) = memory_pressure::collect() {
        return pressure.pressure_score();
    }

    warn!("failed to collect memory_pressure, falling back to vm_stat/sysinfo derived pressure");

    let total = system.total_memory();
    if total == 0 {
        return 0;
    }

    let used = match VmStats::collect() {
        Ok(stats) => stats.activity_monitor_memory_used(),
        Err(err) => {
            warn!(error = %err, "failed to collect vm_stat memory, falling back to sysinfo used memory");
            system.used_memory()
        }
    };

    let ratio = (used as f64 / total as f64).clamp(0.0, 1.0);
    clamp_percent((ratio * 100.0) as f32)
}

fn clamp_percent(value: f32) -> u8 {
    value.round().clamp(0.0, 100.0) as u8
}
