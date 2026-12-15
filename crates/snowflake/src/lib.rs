//! Implementation of the snowflake-id algorithm for Imfield app

mod id_int;
mod id_str;

pub use id_int::FlakeId;
pub use id_str::FlakeIdStr;

mod generator;

pub use generator::{DEFAULT_EPOCH, FlakeGenerator};
