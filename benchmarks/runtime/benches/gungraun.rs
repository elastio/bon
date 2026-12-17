#![allow(missing_docs)]
// https://github.com/gungraun/gungraun/issues/828
#![cfg_attr(
    target_os = "linux",
    expect(
        clippy::significant_drop_tightening,
        reason = "`#[library_benchmark]` holds a perf control lock until the end of the benchmark"
    )
)]
use gungraun::{library_benchmark, library_benchmark_group, main};

#[library_benchmark]
fn regular_bench() {
    runtime_benchmarks::regular_bench();
}

#[library_benchmark]
fn builder_bench() {
    runtime_benchmarks::builder_bench();
}

library_benchmark_group!(
    name = bench_builder_group;
    benchmarks = regular_bench, builder_bench
);

main!(library_benchmark_groups = bench_builder_group);
