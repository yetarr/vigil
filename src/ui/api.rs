use crate::data;
use crate::Result;

pub fn get_memory_usage() -> Result<data::memory::MemoryInfo> {
    let cont = data::memory::read_mem_file()?;
    let memory = data::memory::parse_mem(&cont);
    Ok(memory)
}