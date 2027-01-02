//! A STEP model, read for its bounding box.
#![no_main]

use copperpour_tools_library::step_reader::read_step_info;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|step: &str| {
    let _ = read_step_info(step, [0.0; 3], [1.0; 3], [0.0; 3]);
});
