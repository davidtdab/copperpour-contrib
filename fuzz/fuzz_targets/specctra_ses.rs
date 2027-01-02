//! A session file as an autorouter returns it, planned against the board and the
//! manifest of its export, then read for the nets it leaves open in that export.
#![no_main]

use copperpour_fuzz::{BOARD, BOARD_PATH, snapshot};
use copperpour_routing::specctra::{ExportBundle, open_nets};
use copperpour_routing::specctra_ses::parse_import_plan;
use libfuzzer_sys::fuzz_target;
use std::path::Path;
use std::sync::LazyLock;

static EXPORT: LazyLock<ExportBundle> =
    LazyLock::new(|| snapshot().export_rust().expect("the fixture exports"));

fuzz_target!(|ses: &str| {
    let _ = parse_import_plan(Path::new(BOARD_PATH), BOARD, &EXPORT.manifest, ses);
    let _ = open_nets(&EXPORT.dsn, ses, &[]);
});
