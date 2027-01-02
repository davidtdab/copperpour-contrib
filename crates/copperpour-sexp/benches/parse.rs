//! S-expression parsing of boards KiCad saved.

use copperpour_sexp::parse_sexp;
use criterion::{BenchmarkId, Criterion, Throughput, criterion_group, criterion_main};
use std::hint::black_box;

const BOARDS: [(&str, &str); 2] = [
    (
        "pic_programmer",
        include_str!("../tests/fixtures/pic_programmer.kicad_pcb"),
    ),
    (
        "royalblue",
        include_str!("../../copperpour-core/tests/fixtures/models-3d/royalblue.kicad_pcb"),
    ),
];

fn parse(c: &mut Criterion) {
    let mut group = c.benchmark_group("parse_sexp");
    for (name, board) in BOARDS {
        assert_eq!(parse_sexp(board).unwrap().head(), Some("kicad_pcb"));
        group.throughput(Throughput::Bytes(board.len() as u64));
        group.bench_with_input(BenchmarkId::from_parameter(name), board, |b, board| {
            b.iter(|| parse_sexp(black_box(board)))
        });
    }
    group.finish();
}

criterion_group!(benches, parse);
criterion_main!(benches);
