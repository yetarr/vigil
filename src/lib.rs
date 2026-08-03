pub mod data;
pub mod error;

pub type Result<T> = std::result::Result<T, error::VigilError>;
pub type KB = u64;
pub type Pid = u32;
pub type Jiffy = u64;

pub mod ui;