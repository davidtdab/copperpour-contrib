//! The S-expression parser, and the one-pass name scan that must agree with it.
#![no_main]

use copperpour_sexp::parser::{SexpNode, direct_child_names, parse_sexp};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|input: &str| {
    let parsed = parse_sexp(input);
    if let Some(names) = direct_child_names(input, "symbol") {
        let root = parsed.expect("the scan decided, so the input parses");
        let expected: Vec<&str> = root
            .find_all("symbol")
            .into_iter()
            .filter_map(|symbol| symbol.get(1).and_then(SexpNode::as_str))
            .collect();
        assert_eq!(names, expected);
    }
});
