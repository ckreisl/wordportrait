//! Speed of complete renders.
#![allow(missing_docs, clippy::unwrap_used)]

#[path = "../tests/support/mod.rs"]
mod support;

use std::time::Duration;

use criterion::{BenchmarkId, Criterion, SamplingMode, criterion_group, criterion_main};
use support::portrait;
use wordportrait_core::{ColorMode, Font, RenderConfig, render};

fn renders(criterion: &mut Criterion) {
    let font = Font::default();
    let mut group = criterion.benchmark_group("render");
    group.sample_size(10).sampling_mode(SamplingMode::Flat);
    group.warm_up_time(Duration::from_millis(1)).measurement_time(Duration::from_secs(1));

    for (label, width, height) in [("1MP", 1200, 833), ("6MP", 3000, 2000), ("24MP", 6000, 4000)] {
        let image = portrait(width, height);

        for (name, color_mode, parallel) in [
            ("grey, threads on", ColorMode::Grey, true),
            ("grey, threads off", ColorMode::Grey, false),
            ("color, threads on", ColorMode::Color, true),
        ] {
            let config = RenderConfig { color_mode, parallel, ..Default::default() };

            group.bench_function(BenchmarkId::new(name, label), |bencher| {
                bencher.iter(|| render(&image, &config, &font, &mut ()).unwrap());
            });
        }
    }

    group.finish();
}

criterion_group!(benches, renders);
criterion_main!(benches);
