use std::process::Command;

use serde_json::Value;

#[derive(Debug, Clone)]
pub struct DeviceLabels {
    pub cpu_name: String,
    pub gpu_name: String,
}

pub fn detect_labels() -> DeviceLabels {
    let cpu_name = detect_cpu_name().unwrap_or_else(|| "Unknown CPU".to_string());
    let gpu_name = detect_gpu_name().unwrap_or_else(|| "Unknown GPU".to_string());

    DeviceLabels { cpu_name, gpu_name }
}

fn detect_cpu_name() -> Option<String> {
    let output = Command::new("system_profiler")
        .args(["SPHardwareDataType", "-json"])
        .output()
        .ok()?;
    let value: Value = serde_json::from_slice(&output.stdout).ok()?;
    value
        .get("SPHardwareDataType")?
        .as_array()?
        .first()?
        .get("chip_type")?
        .as_str()
        .map(ToOwned::to_owned)
}

fn detect_gpu_name() -> Option<String> {
    let output = Command::new("system_profiler")
        .args(["SPDisplaysDataType", "-json"])
        .output()
        .ok()?;
    let value: Value = serde_json::from_slice(&output.stdout).ok()?;
    let first = value.get("SPDisplaysDataType")?.as_array()?.first()?;
    first
        .get("sppci_model")
        .and_then(Value::as_str)
        .or_else(|| first.get("_name").and_then(Value::as_str))
        .map(ToOwned::to_owned)
}
