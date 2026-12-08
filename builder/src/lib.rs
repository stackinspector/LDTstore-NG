//! The build pipeline: processor IR in memory, minified CSS, Deno-rendered
//! pages and a deterministic tar. Nothing is written to disk.

pub mod build;
pub mod deno;
pub mod git;
pub mod tar;
