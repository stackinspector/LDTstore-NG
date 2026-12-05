//! Public type definition shared by the handlist model and the IR.
//!
//! `TileSize` appears on both sides, so it lives here once: `model` validates it
//! on the way in, `ir` (and therefore `types.ts`) reuses the same definition.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export, export_to = "types.ts")]
pub enum TileSize {
    Small,
    Wide,
    Large,
}
