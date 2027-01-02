//! The board the Specctra targets read their input against.

use copperpour_ipc::IpcRoutingRules;
use copperpour_routing::specctra::{RoutingSnapshot, prepare_export};
use std::path::Path;

pub const BOARD_PATH: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../crates/copperpour-core/tests/fixtures/specctra_stock_roundrect.kicad_pcb"
);
pub const BOARD: &str =
    include_str!("../../crates/copperpour-core/tests/fixtures/specctra_stock_roundrect.kicad_pcb");

/// The board with KiCad's default net class on each of its nets, as it was when
/// its DSN and SES fixtures were written.
pub fn snapshot() -> RoutingSnapshot {
    let rules = ["GND", "VCC", "SIG"]
        .into_iter()
        .map(|net| {
            let rules = IpcRoutingRules {
                class_name: "Default".to_string(),
                constituents: vec!["Default".to_string()],
                track_width_mm: Some(0.2),
                clearance_mm: Some(0.2),
                via_diameter_mm: Some(0.6),
                via_drill_mm: Some(0.3),
            };
            (net.to_string(), rules)
        })
        .collect();
    prepare_export(Path::new(BOARD_PATH), BOARD, &rules).expect("the fixture exports")
}
