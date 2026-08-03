use std::fs::read_dir;

use crate::Result;

const PROCESSES_PATH: &str = "/proc/";

/// Returns a list of pids of all processes under /proc
pub fn get_processes() -> Result<Vec<u32>> {
    let mut processes = Vec::new();
    for entry in read_dir(PROCESSES_PATH)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            if let Some(name) = path.file_name() {
                if let Some(name) = name.to_str() {
                    if let Ok(pid) = name.parse::<u32>() {
                        processes.push(pid);
                    }
                }
            }
        }
    }

    Ok(processes)
}