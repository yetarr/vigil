use std::fs::{File};
use std::io::Read;
use std::thread::sleep;
use std::time::Duration;

use crate::{Result, error::VigilError, Jiffy};

const CPU_STAT_PATH: &str = "/proc/stat";
const DELTA_WAIT_TIME_MILIS: u64 = 1000;

pub struct CpuInfo {
    user: Jiffy,
    nice: Jiffy,
    system: Jiffy,
    idle: Jiffy,
    iowait: Jiffy,
    irq: Jiffy,
    softirq: Jiffy,
    steal: Jiffy,
    guest: Jiffy,
    guest_nice: Jiffy,
}

impl CpuInfo {
    fn new(data: [Jiffy; 10]) -> Self {
        CpuInfo {
            user: data[0],
            nice: data[1],
            system: data[2],
            idle: data[3],
            iowait: data[4],
            irq: data[5],
            softirq: data[6],
            steal: data[7],
            guest: data[8],
            guest_nice: data[9],
        }
    }

    /// Returns the total time of the cpu
    fn total(&self) -> Jiffy {
        self.user + self.nice + self.system + self.idle + self.iowait +
        self.irq + self.softirq + self.steal + self.guest + self.guest_nice
    }

    /// Returns the total idle time of the cpu
    fn idle(&self) -> Jiffy {
        self.idle + self.iowait
    }

    /// Computes the cpu usage percentage of the last second.
    /// 
    /// Reads /proc/stat two times, with one second delay in between,
    /// then calculates the delta of both the total and idle times.
    /// Using the formula, 100 * (1 - (total / idle)), 
    /// obtains the cpu usage percentage.
    /// 
    /// # Returns
    /// A f64 that represents the cpu usage in percentage
    pub fn usg_perc() -> Result<f64> {
        let c1 = parse_stat(&read_stat_file()?);
        let (t1, i1) = (c1.total(), c1.idle());
        sleep(Duration::from_millis(DELTA_WAIT_TIME_MILIS));
        let c2 = parse_stat(&read_stat_file()?);
        let (t2, i2) = (c2.total(), c2.idle());

        let delta_t = (t2 - t1) as f64;
        let delta_i = (i2 - i1) as f64;

        if delta_t == 0.0 {
            return Err(VigilError::ZeroDelta);
        }
        
        Ok(100.0 * (1.0 - (delta_i / delta_t)))
    }
}

/// Reads the contents inside /proc/stat
pub fn read_stat_file() -> Result<String> {
    let mut file = File::open(CPU_STAT_PATH)?;
    let mut cont = String::new();
    file.read_to_string(&mut cont)?;
    Ok(cont)
}

/// Parses a string literal to CpuInfo.
///
/// Only the first line of the file is read.
///
/// # Arguments
/// * `cont` - strign literal containing the contents of /proc/stat
///
/// # Returns
/// Instance of CpuInfo
pub fn parse_stat(cont: &str) -> CpuInfo {
    let mut data = [0; 10];
    let line = cont
        .lines()
        .next()
        .expect("get first line of stat: UNKNOWN FORMAT");
    if !line.starts_with("cpu") {
        panic!("parse stat file: UNKNOWN FORMAT");
    }

    for (i, val) in line.trim_start_matches("cpu").split_whitespace().enumerate() {
        data[i] = val
            .parse::<Jiffy>()
            .expect("parse stat value");
    }
    CpuInfo::new(data)
}
