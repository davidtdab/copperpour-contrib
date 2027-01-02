//! `score_placement` on a saved board, and an `apply_copper` dry run, which checks the
//! planned copper against what the board holds. Each is timed as its tool: reading and
//! parsing the board count in the first, the reads from an in-process KiCad double in
//! the second.

use copperpour_ipc::builders::{build_track, build_via, pack_any};
use copperpour_ipc::proto::kiapi::common::types::Kiid;
use copperpour_tool_api::mcp::protocol::ToolContent;
use copperpour_tool_api::test_support::board_mock::{
    ItemStore, copper_check_reads, spawn_kicad_holding_items,
};
use copperpour_tool_api::test_support::{ctx_talking_to, test_ctx_arc};
use copperpour_tool_api::tools::{ToolContext, ToolDef};
use copperpour_tools_pcb::tools::{pcb_copper, placement};
use criterion::{BenchmarkId, Criterion, Throughput, criterion_group, criterion_main};
use serde_json::{Value, json};
use std::path::Path;
use std::sync::{Arc, Mutex};
use tokio::runtime::{Builder, Runtime};

fn runtime() -> Runtime {
    Builder::new_current_thread().enable_all().build().unwrap()
}

fn tool(tools: Vec<ToolDef>, name: &str) -> ToolDef {
    tools.into_iter().find(|tool| tool.name == name).unwrap()
}

/// The tool's JSON answer; a refusal would be a benchmark of nothing.
async fn call(tool: &ToolDef, args: &Value, ctx: &Arc<ToolContext>) -> Value {
    let result = (tool.handler)(args, ctx.clone()).await.unwrap();
    let ToolContent::Text { text } = &result.content[0] else {
        panic!("{} answered no text", tool.name);
    };
    assert!(!result.is_error, "{text}");
    serde_json::from_str(text).unwrap()
}

fn score_placement(c: &mut Criterion) {
    let runtime = runtime();
    let tool = tool(placement::tools(), "score_placement");
    let ctx = test_ctx_arc();
    let board = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../copperpour-sexp/tests/fixtures/pic_programmer.kicad_pcb");
    let args = json!({"board": board, "board_source": "saved"});
    c.bench_function("score_placement/pic_programmer", |b| {
        b.iter(|| runtime.block_on(call(&tool, &args, &ctx)))
    });
}

/// `count` tracks and a tenth as many vias in rows 1 mm apart, on `GND`.
fn held_copper(count: usize) -> Vec<prost_types::Any> {
    let id = |kind: &str, index: usize| {
        Some(Kiid {
            value: format!("{kind}-{index}"),
        })
    };
    let place = |index: usize| ((index % 100) as f64 * 2.0, (index / 100) as f64);
    let tracks = (0..count).map(|index| {
        let (x, y) = place(index);
        let mut track = build_track("GND", 1, "F.Cu", 0.2, x, y, x + 1.5, y);
        track.id = id("track", index);
        pack_any(&track, "kiapi.board.types.Track")
    });
    let vias = (0..count / 10).map(|index| {
        let (x, y) = place(index * 10);
        let mut via = build_via("GND", 1, x, y, 0.3, 0.6);
        via.id = id("via", index);
        pack_any(&via, "kiapi.board.types.Via")
    });
    tracks.chain(vias).collect()
}

fn check_copper(c: &mut Criterion) {
    let runtime = runtime();
    let tool = tool(pcb_copper::tools(), "apply_copper");
    let dir = tempfile::tempdir().unwrap();
    let board = dir.path().join("board.kicad_pcb");
    std::fs::write(&board, "(kicad_pcb (version 20260206))").unwrap();
    // 200 tracks between the held rows, the last one turned to end on a held track.
    let mut planned: Vec<Value> = (0..200)
        .map(|index| {
            let (x, y) = ((index % 20) as f64 * 10.0, (index / 20) as f64 + 0.5);
            json!({
                "start": {"x": x, "y": y}, "end": {"x": x + 8.0, "y": y},
                "width": 0.2, "layer": "F.Cu", "net": "VCC"
            })
        })
        .collect();
    planned[199]["end"] = json!({"x": 190.0, "y": 9.0});
    let args = json!({"board": board, "tracks": planned});

    let mut group = c.benchmark_group("apply_copper_dry_run");
    group.sample_size(20);
    for held in [1_000, 10_000] {
        let store = Arc::new(Mutex::new(ItemStore {
            items: held_copper(held),
            ..Default::default()
        }));
        let kicad = spawn_kicad_holding_items(
            &board,
            vec!["", "GND", "VCC"],
            store,
            |_| {},
            |command, _| copper_check_reads(command),
        );
        let ctx = Arc::new(ctx_talking_to(kicad.address()));
        let answer = runtime.block_on(call(&tool, &args, &ctx));
        assert_eq!(answer["copper_check"]["conflict_count"], 1, "{answer}");
        group.throughput(Throughput::Elements(held as u64));
        group.bench_function(BenchmarkId::from_parameter(held), |b| {
            b.iter(|| runtime.block_on(call(&tool, &args, &ctx)))
        });
    }
    group.finish();
}

criterion_group!(benches, score_placement, check_copper);
criterion_main!(benches);
