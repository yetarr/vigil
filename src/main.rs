use std::{fs::File, io::{Read, Result}};

const MEM_INFO_PATH: &str = "/proc/meminfo";
const NUM_MEM_INFO: usize = 3;

#[derive(Debug)]
struct MemoryInfo {
    total: usize,
    free: usize,
    available: usize,
}

impl MemoryInfo {
    fn new(total: usize, free: usize, available: usize) -> Self {
        MemoryInfo { total, free, available }
    }
}

/// Reads the contents inside /proc/meminfo
fn read_mem_file() -> Result<String> {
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
fn parse_mem(cont: &str) -> Result<MemoryInfo> {
    let mut ungrouped: [usize; 3] = [0; 3];
    for (i, ln) in cont.lines().enumerate() {
        if i >= NUM_MEM_INFO { break; }
        let value = ln.split(":").last().expect("split memory key-value").trim();
        let mem = value.split(" ").nth(0).expect("split memory value");
        ungrouped[i] = mem.parse().expect("parse memory str value to usize");
    }
    Ok(MemoryInfo::new(ungrouped[0], ungrouped[1], ungrouped[2]))
}

fn main() -> Result<()> {
    let cont = read_mem_file()?;
    let info = parse_mem(&cont)?;
    println!("{:?}", info);
    Ok(())
}
