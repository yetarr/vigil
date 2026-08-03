use vigil::data::{cpu, memory, process};
use vigil::Result;

fn main() -> Result<()> {
    let cont = memory::read_mem_file()?;
    let info = memory::parse_mem(&cont);
    println!("{:?}", info);
    let cpu_usg = cpu::CpuInfo::usg_perc()?;
    println!("cpu: {:.1}%", cpu_usg);
    let processes = process::parse_processes();
    println!("processes:\n\t{:?}", processes);
    Ok(())
}
