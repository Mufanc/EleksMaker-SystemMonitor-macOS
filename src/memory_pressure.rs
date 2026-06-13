use anyhow::{Result, bail};

unsafe extern "C" {
    fn memorystatus_get_level(level: *mut i32) -> i32;
}

#[derive(Debug, Clone, Copy)]
pub struct MemoryPressure {
    pub free_percent: u8,
}

impl MemoryPressure {
    pub fn pressure_score(self) -> u8 {
        100_u8.saturating_sub(self.free_percent)
    }
}

pub fn collect() -> Result<MemoryPressure> {
    let mut level: i32 = 0;
    let status = unsafe { memorystatus_get_level(&mut level as *mut i32) };

    if status != 0 {
        bail!("memorystatus_get_level failed with status {status}");
    }

    if !(0..=100).contains(&level) {
        bail!("memorystatus_get_level returned out-of-range value {level}");
    }

    Ok(MemoryPressure {
        free_percent: level as u8,
    })
}
