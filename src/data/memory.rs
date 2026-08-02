use std::fs::{File};
use std::io::{Read, Result};

const MEM_INFO_PATH: &str = "/proc/meminfo";

#[derive(Debug)]
pub struct MemoryInfo {
    total: usize,
    free: usize,
    available: usize,
}

impl MemoryInfo {
    fn new(total: usize, free: usize, available: usize) -> Self {
        MemoryInfo { 
            total, 
            free, 
            available 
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
/// Only the first 3 lines of the file are read.
///
/// # Arguments
/// * `cont` - strign literal containing the contents of /proc/meminfo
///
/// # Returns
/// MemoryInfo wrapped inside a result
pub fn parse_mem(cont: &str) -> MemoryInfo {
    let mut total = 0;
    let mut free = 0;
    let mut available = 0;

    for ln in cont.lines() {
        let (key, value) = ln.split_once(':').expect("split memory key-value");
        let mem: usize = value.trim().split(' ').next().expect("split memory value").parse()
            .expect("parse memory value");

        match key {
            "MemTotal" => total = mem,
            "MemFree" => free = mem,
            "MemAvailable" => available = mem,
            _ => {}
        }
    }

    MemoryInfo::new(total, free, available)
}