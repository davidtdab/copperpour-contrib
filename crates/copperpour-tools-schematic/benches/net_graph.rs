//! `NetGraph` construction over a schematic hierarchy. A graph covers one sheet, so
//! this builds one for each sheet instance, from sheets already parsed.

use copperpour_sexp::schematic::extract_wires;
use copperpour_tool_api::tools::saved_hierarchy::load_saved_hierarchy;
use copperpour_tools_schematic::tools::sch_connectivity::{net_graph_for, saved_net_labels};
use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;

/// The sheets under the names the hierarchy gives them.
const SHEETS: [(&str, &str); 2] = [
    (
        "multichannel_mixer.kicad_sch",
        include_str!("../../copperpour-core/tests/fixtures/multichannel_mixer.kicad_sch"),
    ),
    (
        "channel_strip.kicad_sch",
        include_str!("../../copperpour-core/tests/fixtures/multichannel_channel_strip.kicad_sch"),
    ),
];

fn net_graph(c: &mut Criterion) {
    let dir = tempfile::tempdir().unwrap();
    for (name, sheet) in SHEETS {
        std::fs::write(dir.path().join(name), sheet).unwrap();
    }
    let hierarchy = load_saved_hierarchy(&dir.path().join(SHEETS[0].0)).unwrap();
    // The mixer, and its channel strip four times.
    assert_eq!(hierarchy.instances.len(), 5);
    let sheets: Vec<_> = hierarchy
        .instances
        .iter()
        .map(|instance| {
            let tree = &hierarchy.files[instance.file].tree;
            (tree, extract_wires(tree), saved_net_labels(tree))
        })
        .collect();

    c.bench_function("net_graph/multichannel_mixer", |b| {
        b.iter(|| {
            for (tree, wires, labels) in &sheets {
                black_box(net_graph_for(tree, wires, labels));
            }
        })
    });
}

criterion_group!(benches, net_graph);
criterion_main!(benches);
