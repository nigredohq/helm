//! End-to-end file IO with the same 10 MiB input as the cursor benchmarks.

use std::{env, fs, process};

use criterion::{Criterion, criterion_group, criterion_main};
use helm_project::{file, fixture};

const LINES: &str = concat!(
    "fn main() {\n",
    "    let café = \"crème brûlée\";\r\n",
    "    // 中文注释: 编辑器\n",
    "    println!(\"{café} 😀 done\");\r\n",
    "    let emoji = ['😀', '中', 'é'];\n",
    "}\r\n",
    "\n",
);

fn project(c: &mut Criterion) {
    const SIZE: usize = 10 << 20;
    let mut text = LINES.repeat(SIZE.div_ceil(LINES.len()));
    text.truncate(text.floor_char_boundary(SIZE));

    let dir = env::temp_dir().join(format!("helm-project-bench-{}", process::id()));
    fs::create_dir(&dir).expect("create benchmark directory");
    let path = dir.join("project.rs");
    fs::write(&path, &text).expect("write fixture");
    let format = file::load(&path).expect("load fixture").format;

    let mut group = c.benchmark_group("project");
    group.bench_function("load_10mb", |b| b.iter(|| file::load(&path).expect("load")));
    // Start the save workload with the shared Phase 2 document on disk.
    fs::write(&path, fixture::lines_10k()).expect("seed save target");
    group.bench_function("save_10mb", |b| {
        b.iter(|| file::save(&path, &text, format).expect("save"))
    });
    group.finish();
    fs::remove_file(path).expect("remove benchmark file");
    fs::remove_dir(dir).expect("remove benchmark directory");
}

criterion_group!(benches, project);
criterion_main!(benches);
