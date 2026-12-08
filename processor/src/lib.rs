//! Library form of the data processor.
//!
//! The `ldtstore-data-processor` binary uses this library to write the IR as
//! JSON; the builder calls it in-process to keep the IR in memory.

pub mod pipeline;

pub use pipeline::{build, check, Output, FILE_COUNT};
pub mod consts;
pub mod ir;
pub mod model;
pub mod pages;
pub mod public;
pub mod report;
pub mod validate;
