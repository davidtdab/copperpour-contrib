//! An SVG logo, from its text to the outlines each of its paths paints.
#![no_main]

use copperpour_tools_pcb::tools::svg_import::{extract_polygons, painted_outlines};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|svg: &str| {
    if let Ok(logo) = extract_polygons(svg) {
        for path in &logo.paths {
            let _ = painted_outlines(path);
        }
    }
});
