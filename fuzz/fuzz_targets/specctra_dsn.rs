//! A DSN as KiCad's native exporter hands it over: validated, normalized and
//! correlated with the board, then read for its unrouted classes, and for the nets a
//! finished session leaves open.
#![no_main]

use copperpour_fuzz::snapshot;
use copperpour_routing::specctra::{RoutingSnapshot, open_nets, unrouted_classes_in_dsn};
use libfuzzer_sys::fuzz_target;
use std::sync::LazyLock;

const SES: &str = include_str!(
    "../../crates/copperpour-core/tests/fixtures/specctra_stock_roundrect.native-kicad-10.freerouting-2.3.0.ses"
);
static SNAPSHOT: LazyLock<RoutingSnapshot> = LazyLock::new(snapshot);

fuzz_target!(|dsn: &str| {
    let _ = SNAPSHOT.adopt_native(dsn.to_string());
    let _ = unrouted_classes_in_dsn(dsn);
    let _ = open_nets(dsn, SES, &[]);
});
