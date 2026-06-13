use std::collections::HashMap;
use std::process::Command;

use anyhow::{Context, Result};

#[derive(Debug, Default, Clone)]
pub struct VmStats {
    pub page_size: u64,
    pub pages_anonymous: u64,
    pub pages_wired: u64,
    pub pages_compressed: u64,
}

impl VmStats {
    pub fn collect() -> Result<Self> {
        let output = Command::new("vm_stat")
            .output()
            .context("failed to run vm_stat")?;
        let stdout = String::from_utf8(output.stdout).context("vm_stat output was not utf-8")?;

        let mut stats = Self::default();
        let mut values = HashMap::new();

        for line in stdout.lines() {
            if let Some(page_size) =
                line.strip_prefix("Mach Virtual Memory Statistics: (page size of ")
            {
                if let Some(size_str) = page_size.strip_suffix(" bytes)") {
                    stats.page_size = size_str.parse().unwrap_or(4096);
                }
                continue;
            }

            if let Some((key, value)) = line.split_once(':') {
                let value = value.trim().trim_end_matches('.');
                if let Ok(parsed) = value.parse::<u64>() {
                    values.insert(key.trim().to_string(), parsed);
                }
            }
        }

        stats.pages_anonymous = values.get("Anonymous pages").copied().unwrap_or(0);
        stats.pages_wired = values.get("Pages wired down").copied().unwrap_or(0);
        stats.pages_compressed = values
            .get("Pages occupied by compressor")
            .copied()
            .unwrap_or(0);

        if stats.page_size == 0 {
            stats.page_size = 4096;
        }

        Ok(stats)
    }

    pub fn activity_monitor_memory_used(&self) -> u64 {
        let app_memory = self.pages_anonymous.saturating_mul(self.page_size);
        let wired_memory = self.pages_wired.saturating_mul(self.page_size);
        let compressed_memory = self.pages_compressed.saturating_mul(self.page_size);

        app_memory
            .saturating_add(wired_memory)
            .saturating_add(compressed_memory)
    }
}
