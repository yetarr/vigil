use std::{fs::{File, read_dir}, io::{ErrorKind, Read}};

use crate::{KB, Pid, Result, error::VigilError};

const PROCESSES_PATH: &str = "/proc";

#[derive(Debug)]
pub struct ProcessStatus {
    name: String,
    pid: Pid,
    vmrss: KB
}

/// Returns a vector of pids of all processes under /proc
pub fn get_processes() -> Result<Vec<Pid>> {
    let mut processes = Vec::new();
    for entry in read_dir(PROCESSES_PATH)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            if let Some(name) = path.file_name() {
                if let Some(name) = name.to_str() {
                    if let Ok(pid) = name.parse::<Pid>() {
                        processes.push(pid);
                    }
                }
            }
        }
    }
    
    Ok(processes)
}

/// Reads the contents inside /proc/{pid}/status
fn read_status_file(pid: Pid) -> Result<String> {
    let path = format!("{}/{}/status", PROCESSES_PATH, pid);
    let mut file = File::open(path)?;
    let mut cont = String::new();
    file.read_to_string(&mut cont)?;
    Ok(cont)
}

/// Parses a string literal to ProcessStatus..
///
/// # Arguments
/// * `cont` - strign literal containing the contents of /proc/{pid}/status
///
/// # Returns
/// Instance of ProcessStatus
fn parse_status(cont: &str) -> ProcessStatus {
    let mut name = String::new();
    let mut pid = 0;
    let mut vmrss = 0;

    for ln in cont.lines() {
        let (key, value) = ln.split_once(':').expect("split process status key-value");
        let mem = value.trim()
            .split(' ')
            .next()
            .expect("split process status value");

        match key {
            "Name" => name = mem.to_string(),
            "Pid" => pid = mem.parse::<Pid>().expect("parse pid value"),
            "VmRSS" => vmrss = mem.parse::<KB>().expect("parse vmrss value"),
            _ => {}
        }
    }
    
    ProcessStatus { name, pid, vmrss }
}

/// Obtains a list of all listed processes under /proc/
/// 
/// By the pid of process, it reads the contents of /proc/{pid}/{status}
///
/// # Returns
/// A vector of ProcessStatus
pub fn parse_processes() -> Result<Vec<ProcessStatus>> {
    let mut statuses = Vec::new();
    let procs = get_processes()?;
    for pid in procs {
        match read_status_file(pid) {
            Ok(cont) => statuses.push(parse_status(&cont)),
            Err(error) => match error {
                VigilError::Io(io_err) if io_err.kind() == ErrorKind::NotFound => continue,
                _ => return Err(error)
            },
        }
    }
    Ok(statuses)
}