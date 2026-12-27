//! Speed of the individual building blocks.
#![allow(missing_docs, clippy::unwrap_used)]

#[path = "../tests/support/mod.rs"]
mod support;

use std::{collections::BTreeMap, hint::black_box, time::Duration};

use criterion::{Criterion, criterion_group, criterion_main};
use support::{find_candidates_simple, portrait};
use wordportrait_core::{
    Font,
    canvas::Canvas,
    layout::{Layout, Offer},
    raster::{Channels, Grey},
    search::{Criteria, find_candidates},
    text::SizedWord,
};

const WIDTH: usize = 1200;
const HEIGHT: usize = 800;

fn components(criterion: &mut Criterion) {
    let source = Grey::read(&portrait(WIDTH as u32, HEIGHT as u32), [0; 3]);
    let words = [SizedWord::new(&Font::default(), "Genius", 16.0)];
    let empty = Layout::new(WIDTH, HEIGHT);
    let criteria = Criteria {
        width: words[0].box_width(),
        height: words[0].box_height(),
        max_variance: 200.0,
        background: [0],
        min_contrast: 13.0,
    };

    let mut group = criterion.benchmark_group("components");
    group.sample_size(10).warm_up_time(Duration::from_millis(500));
    group.measurement_time(Duration::from_secs(2));

    let single = rayon::ThreadPoolBuilder::new().num_threads(1).build().unwrap();
    group.bench_function("search/every pixel, 1 thread", |bencher| {
        bencher.iter(|| find_candidates_simple(&source, empty.occupied(), black_box(&criteria)));
    });
    group.bench_function("search/sliding window, 1 thread", |bencher| {
        single.install(|| {
            bencher.iter(|| find_candidates(&source, empty.occupied(), black_box(&criteria)));
        });
    });
    group.bench_function("search/sliding window, all threads", |bencher| {
        bencher.iter(|| find_candidates(&source, empty.occupied(), black_box(&criteria)));
    });

    let found = find_candidates(&source, empty.occupied(), &criteria);
    let offers = || [Some(Offer { word: &words[0], candidates: &found })];
    group.bench_function("layout/one pass", |bencher| {
        bencher.iter(|| Layout::new(WIDTH, HEIGHT).place_pass(&source, &offers()));
    });

    let placements = Layout::new(WIDTH, HEIGHT).place_pass(&source, &offers());
    let masks = BTreeMap::from([(0, words[0].mask.clone())]);
    group.bench_function("canvas/one pass", |bencher| {
        let mut canvas = Canvas::new(WIDTH, HEIGHT, 1.0, [0]);
        bencher.iter(|| canvas.draw(black_box(&placements), &masks));
    });

    group.finish();
}

criterion_group!(benches, components);
criterion_main!(benches);
