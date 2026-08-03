use std::fs::{File};
use std::io::Read;

use crate::{Result, KB};

const MEM_INFO_PATH: &str = "/proc/meminfo";
const KB_TO_GB: u32 = 1048576;

#[derive(Debug)]
pub struct MemoryInfo {
    pub total: KB,
    pub free: KB,
    pub available: KB,
    pub stotal: KB,
    pub sfree: KB,
}

impl MemoryInfo {
    fn new(total: KB, free: KB, available: KB, stotal: KB, sfree: KB) -> Self {
        MemoryInfo {
            total,
            free,
            available,
            stotal,
            sfree,
        }
    }

    pub fn total(&self) -> f64 {
        to_gb(self.total)
    }

    pub fn free(&self) -> f64 {
        to_gb(self.free)
    }

    pub fn available(&self) -> f64 {
        to_gb(self.available)
    }

    pub fn ratio(&self) -> f64 {
        (self.total - self.available) as f64 / self.total as f64
    }
}

pub fn to_gb(kb: KB) -> f64 {
    kb as f64 / KB_TO_GB as f64
}

/// Reads the contents inside /proc/meminfo
pub fn read_mem_file() -> Result<String> {
    let mut file = File::open(MEM_INFO_PATH)?;
    let mut cont = String::new();
    file.read_to_string(&mut cont)?;
    Ok(cont)
}

/// Parses a string literal to MemoryInfo.
///
/// # Arguments
/// * `cont` - strign literal containing the contents of /proc/meminfo
///
/// # Returns
/// Instance of MemoryInfo
pub fn parse_mem(cont: &str) -> MemoryInfo {
    let mut total = 0;
    let mut free = 0;
    let mut available = 0;
    let mut stotal = 0;
    let mut sfree = 0;

    for ln in cont.lines() {
        let (key, value) = ln.split_once(':').expect("split memory key-value");
        let mem = value.trim()
            .split(' ')
            .next()
            .expect("split memory value")
            .parse::<KB>()
            .expect("parse memory value");

        match key {
            "MemTotal" => total = mem,
            "MemFree" => free = mem,
            "MemAvailable" => available = mem,
            "SwapTotal" => stotal = mem,
            "SwapFree" => sfree = mem,
            _ => {}
        }
    }

    MemoryInfo::new(total, free, available, stotal, sfree)
}
