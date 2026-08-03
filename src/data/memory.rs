use std::fs::{File};
use std::io::Read;

use crate::Result;

const MEM_INFO_PATH: &str = "/proc/meminfo";

#[derive(Debug)]
pub struct MemoryInfo {
    total: usize,
    free: usize,
    available: usize,
    stotal: usize,
    sfree: usize,
}

impl MemoryInfo {
    fn new(total: usize, free: usize, available: usize, stotal: usize, sfree: usize) -> Self {
        MemoryInfo { 
            total, 
            free, 
            available,
            stotal,
            sfree,
        }
    }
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
            .parse::<usize>()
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