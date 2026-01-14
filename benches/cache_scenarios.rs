//! Cache scenario benchmarks for testing shaping performance under different caching conditions.
//!
//! These benchmarks test scenarios with varying cache hit rates:
//! 1. Cold cache (first render) - shaping unique lines without cache benefit
//! 2. Typing simulation - editing text character by character
//! 3. Editing simulation - modifying existing text at different positions
//! 4. Scrolling simulation - rendering new content page by page
//! 5. Cache effectiveness - comparing high vs low cache hit scenarios
//!
//! Key difference from layout.rs: these benchmarks use `iter_batched_ref` with fresh
//! FontSystem instances per iteration to measure true cold-cache performance, rather
//! than benefiting from warm caches after the first iteration.

use cosmic_text::{Attrs, Buffer, FontSystem, Metrics, Shaping};
use criterion::{black_box, criterion_group, criterion_main, BatchSize, Criterion};

// ============================================================================
// Test Content from sample files
// ============================================================================

const RUST_CODE: &str = include_str!("../sample/rust_code.rs");
const ENGLISH_PROSE: &str = include_str!("../sample/english_prose.txt");
const LIGATURE_HEAVY: &str = include_str!("../sample/ligature_heavy.txt");

// ============================================================================
// Pre-generated test data (computed at compile time where possible)
// ============================================================================

/// Generate unique lines for cold cache testing
fn generate_unique_lines(count: usize) -> Vec<String> {
    let words = [
        "the",
        "quick",
        "brown",
        "fox",
        "jumps",
        "over",
        "lazy",
        "dog",
        "hello",
        "world",
        "rust",
        "code",
        "test",
        "bench",
        "fast",
        "slow",
        "alpha",
        "beta",
        "gamma",
        "delta",
        "epsilon",
        "zeta",
        "eta",
        "theta",
        "function",
        "variable",
        "constant",
        "struct",
        "enum",
        "trait",
        "impl",
        "async",
        "await",
        "future",
        "stream",
        "iterator",
        "closure",
        "lifetime",
        "borrow",
        "reference",
        "pointer",
        "slice",
        "vector",
        "string",
        "option",
        "result",
        "error",
        "panic",
        "unwrap",
        "expect",
        "match",
        "pattern",
    ];

    let mut lines = Vec::with_capacity(count);
    for i in 0..count {
        let word_count = 5 + (i % 10);
        let mut line = String::with_capacity(word_count * 8);
        for j in 0..word_count {
            if j > 0 {
                line.push(' ');
            }
            let word_idx = (i * 7 + j * 13) % words.len();
            line.push_str(words[word_idx]);
        }
        lines.push(line);
    }
    lines
}

/// Generate typing simulation: sequence of progressively longer strings
fn generate_typing_sequence(final_text: &str) -> Vec<String> {
    let mut sequences = Vec::with_capacity(final_text.len() + 1);
    for i in 0..=final_text.len() {
        if final_text.is_char_boundary(i) {
            sequences.push(final_text[..i].to_string());
        }
    }
    sequences
}

/// Generate editing simulation: insert text at a position
fn generate_edit_sequence(text: &str, edit_position: usize, insert_text: &str) -> Vec<String> {
    let mut sequences = Vec::new();
    sequences.push(text.to_string());

    let (before, after) = text.split_at(edit_position.min(text.len()));
    for i in 1..=insert_text.len() {
        if insert_text.is_char_boundary(i) {
            sequences.push(format!("{}{}{}", before, &insert_text[..i], after));
        }
    }
    sequences
}

// ============================================================================
// Benchmark Functions
// ============================================================================

/// Benchmark cold cache performance - shaping many unique lines with fresh FontSystem each iteration
fn bench_cold_cache(c: &mut Criterion) {
    let mut group = c.benchmark_group("cold_cache");
    group.sample_size(20);

    // Pre-generate all test data outside the benchmark loop
    let unique_lines_100 = generate_unique_lines(100);
    let unique_lines_500 = generate_unique_lines(500);
    let rust_lines: Vec<&str> = RUST_CODE.lines().collect();
    let prose_lines: Vec<&str> = ENGLISH_PROSE.lines().collect();

    group.bench_function("100_unique_lines", |b| {
        b.iter_batched_ref(
            || {
                let mut fs = FontSystem::new();
                let mut buffer = Buffer::new(&mut fs, Metrics::new(14.0, 18.0));
                buffer.set_size(&mut fs, Some(800.0), None);
                (fs, buffer)
            },
            |(fs, buffer)| {
                for line in &unique_lines_100 {
                    buffer.lines.clear();
                    buffer.set_text(fs, line, &Attrs::new(), Shaping::Advanced, None);
                    buffer.shape_until_scroll(fs, false);
                    black_box(&buffer);
                }
            },
            BatchSize::PerIteration,
        );
    });

    group.bench_function("500_unique_lines", |b| {
        b.iter_batched_ref(
            || {
                let mut fs = FontSystem::new();
                let mut buffer = Buffer::new(&mut fs, Metrics::new(14.0, 18.0));
                buffer.set_size(&mut fs, Some(800.0), None);
                (fs, buffer)
            },
            |(fs, buffer)| {
                for line in &unique_lines_500 {
                    buffer.lines.clear();
                    buffer.set_text(fs, line, &Attrs::new(), Shaping::Advanced, None);
                    buffer.shape_until_scroll(fs, false);
                    black_box(&buffer);
                }
            },
            BatchSize::PerIteration,
        );
    });

    group.bench_function("rust_code_file", |b| {
        b.iter_batched_ref(
            || {
                let mut fs = FontSystem::new();
                let mut buffer = Buffer::new(&mut fs, Metrics::new(14.0, 18.0));
                buffer.set_size(&mut fs, Some(800.0), None);
                (fs, buffer)
            },
            |(fs, buffer)| {
                for line in &rust_lines {
                    buffer.lines.clear();
                    buffer.set_text(fs, line, &Attrs::new(), Shaping::Advanced, None);
                    buffer.shape_until_scroll(fs, false);
                    black_box(&buffer);
                }
            },
            BatchSize::PerIteration,
        );
    });

    group.bench_function("english_prose", |b| {
        b.iter_batched_ref(
            || {
                let mut fs = FontSystem::new();
                let mut buffer = Buffer::new(&mut fs, Metrics::new(14.0, 18.0));
                buffer.set_size(&mut fs, Some(800.0), None);
                (fs, buffer)
            },
            |(fs, buffer)| {
                for line in &prose_lines {
                    buffer.lines.clear();
                    buffer.set_text(fs, line, &Attrs::new(), Shaping::Advanced, None);
                    buffer.shape_until_scroll(fs, false);
                    black_box(&buffer);
                }
            },
            BatchSize::PerIteration,
        );
    });

    group.finish();
}

/// Benchmark typing simulation - character by character input with fresh FontSystem
fn bench_typing(c: &mut Criterion) {
    let mut group = c.benchmark_group("typing_simulation");

    // Pre-generate typing sequences
    let short_seq = generate_typing_sequence("fn main() -> Result<(), Error> {");
    let medium_seq = generate_typing_sequence(
        "let result = items.iter().filter(|x| x.value > 0).map(|x| x.name).collect();",
    );
    let ligature_seq =
        generate_typing_sequence("data |> filter |> map |> x != y && a == b || c >= d");

    group.bench_function("type_short_line", |b| {
        b.iter_batched_ref(
            || {
                let mut fs = FontSystem::new();
                let mut buffer = Buffer::new(&mut fs, Metrics::new(14.0, 18.0));
                buffer.set_size(&mut fs, Some(800.0), None);
                (fs, buffer)
            },
            |(fs, buffer)| {
                for text in &short_seq {
                    buffer.lines.clear();
                    buffer.set_text(fs, text, &Attrs::new(), Shaping::Advanced, None);
                    buffer.shape_until_scroll(fs, false);
                    black_box(&buffer);
                }
            },
            BatchSize::PerIteration,
        );
    });

    group.bench_function("type_medium_line", |b| {
        b.iter_batched_ref(
            || {
                let mut fs = FontSystem::new();
                let mut buffer = Buffer::new(&mut fs, Metrics::new(14.0, 18.0));
                buffer.set_size(&mut fs, Some(800.0), None);
                (fs, buffer)
            },
            |(fs, buffer)| {
                for text in &medium_seq {
                    buffer.lines.clear();
                    buffer.set_text(fs, text, &Attrs::new(), Shaping::Advanced, None);
                    buffer.shape_until_scroll(fs, false);
                    black_box(&buffer);
                }
            },
            BatchSize::PerIteration,
        );
    });

    group.bench_function("type_ligature_heavy", |b| {
        b.iter_batched_ref(
            || {
                let mut fs = FontSystem::new();
                let mut buffer = Buffer::new(&mut fs, Metrics::new(14.0, 18.0));
                buffer.set_size(&mut fs, Some(800.0), None);
                (fs, buffer)
            },
            |(fs, buffer)| {
                for text in &ligature_seq {
                    buffer.lines.clear();
                    buffer.set_text(fs, text, &Attrs::new(), Shaping::Advanced, None);
                    buffer.shape_until_scroll(fs, false);
                    black_box(&buffer);
                }
            },
            BatchSize::PerIteration,
        );
    });

    group.finish();
}

/// Benchmark editing simulation - modifying existing text with fresh FontSystem
fn bench_editing(c: &mut Criterion) {
    let mut group = c.benchmark_group("editing_simulation");

    let base_line = "fn process(data: &[Item]) -> Vec<Result> {";

    // Pre-generate edit sequences
    let edit_start = generate_edit_sequence(base_line, 0, "pub async ");
    let edit_middle = generate_edit_sequence(base_line, 11, "mut ");
    let edit_end = generate_edit_sequence(base_line, base_line.len() - 1, " // TODO: refactor");

    group.bench_function("edit_at_start", |b| {
        b.iter_batched_ref(
            || {
                let mut fs = FontSystem::new();
                let mut buffer = Buffer::new(&mut fs, Metrics::new(14.0, 18.0));
                buffer.set_size(&mut fs, Some(800.0), None);
                (fs, buffer)
            },
            |(fs, buffer)| {
                for text in &edit_start {
                    buffer.lines.clear();
                    buffer.set_text(fs, text, &Attrs::new(), Shaping::Advanced, None);
                    buffer.shape_until_scroll(fs, false);
                    black_box(&buffer);
                }
            },
            BatchSize::PerIteration,
        );
    });

    group.bench_function("edit_at_middle", |b| {
        b.iter_batched_ref(
            || {
                let mut fs = FontSystem::new();
                let mut buffer = Buffer::new(&mut fs, Metrics::new(14.0, 18.0));
                buffer.set_size(&mut fs, Some(800.0), None);
                (fs, buffer)
            },
            |(fs, buffer)| {
                for text in &edit_middle {
                    buffer.lines.clear();
                    buffer.set_text(fs, text, &Attrs::new(), Shaping::Advanced, None);
                    buffer.shape_until_scroll(fs, false);
                    black_box(&buffer);
                }
            },
            BatchSize::PerIteration,
        );
    });

    group.bench_function("edit_at_end", |b| {
        b.iter_batched_ref(
            || {
                let mut fs = FontSystem::new();
                let mut buffer = Buffer::new(&mut fs, Metrics::new(14.0, 18.0));
                buffer.set_size(&mut fs, Some(800.0), None);
                (fs, buffer)
            },
            |(fs, buffer)| {
                for text in &edit_end {
                    buffer.lines.clear();
                    buffer.set_text(fs, text, &Attrs::new(), Shaping::Advanced, None);
                    buffer.shape_until_scroll(fs, false);
                    black_box(&buffer);
                }
            },
            BatchSize::PerIteration,
        );
    });

    group.finish();
}

/// Benchmark scrolling simulation - rendering pages of content with fresh FontSystem
fn bench_scrolling(c: &mut Criterion) {
    let mut group = c.benchmark_group("scrolling_simulation");
    group.sample_size(10);

    // Pre-generate a large document
    let large_document = generate_unique_lines(1000);
    let page_size = 50;

    // Pre-compute page contents
    let pages: Vec<String> = (0..large_document.len())
        .step_by(page_size)
        .map(|start| {
            let end = (start + page_size).min(large_document.len());
            large_document[start..end].join("\n")
        })
        .collect();

    group.bench_function("scroll_1000_lines_50_per_page", |b| {
        b.iter_batched_ref(
            || {
                let mut fs = FontSystem::new();
                let mut buffer = Buffer::new(&mut fs, Metrics::new(14.0, 18.0));
                buffer.set_size(&mut fs, Some(800.0), Some(900.0));
                (fs, buffer)
            },
            |(fs, buffer)| {
                for page in &pages {
                    buffer.lines.clear();
                    buffer.set_text(fs, page, &Attrs::new(), Shaping::Advanced, None);
                    buffer.shape_until_scroll(fs, false);
                    black_box(&buffer);
                }
            },
            BatchSize::PerIteration,
        );
    });

    group.finish();
}

/// Benchmark cache effectiveness with different content patterns (fresh FontSystem each iteration)
fn bench_cache_effectiveness(c: &mut Criterion) {
    let mut group = c.benchmark_group("cache_effectiveness");
    group.sample_size(20);

    // Lines with repeated patterns (best case for word-level caching)
    let repeated_pattern_lines: Vec<String> = (0..100)
        .map(|i| match i % 10 {
            0 => "fn main() {".to_string(),
            1 => "    let x = 42;".to_string(),
            2 => "    let y = x * 2;".to_string(),
            3 => "    println!(\"{}\", y);".to_string(),
            4 => "}".to_string(),
            5 => "".to_string(),
            6 => "fn helper() -> i32 {".to_string(),
            7 => "    return 0;".to_string(),
            8 => "    // comment".to_string(),
            _ => "use std::io;".to_string(),
        })
        .collect();

    // All unique lines (worst case for caching)
    let unique_lines = generate_unique_lines(100);

    // Lines with repeated common words
    let common_words = ["the", "return", "function", "let", "const", "if", "else"];
    let word_heavy_lines: Vec<String> = (0..100)
        .map(|i| {
            (0..10)
                .map(|j| common_words[(i + j) % common_words.len()])
                .collect::<Vec<_>>()
                .join(" ")
        })
        .collect();

    group.bench_function("100_lines_10_unique_patterns", |b| {
        b.iter_batched_ref(
            || {
                let mut fs = FontSystem::new();
                let mut buffer = Buffer::new(&mut fs, Metrics::new(14.0, 18.0));
                buffer.set_size(&mut fs, Some(800.0), None);
                (fs, buffer)
            },
            |(fs, buffer)| {
                for line in &repeated_pattern_lines {
                    buffer.lines.clear();
                    buffer.set_text(fs, line, &Attrs::new(), Shaping::Advanced, None);
                    buffer.shape_until_scroll(fs, false);
                    black_box(&buffer);
                }
            },
            BatchSize::PerIteration,
        );
    });

    group.bench_function("100_lines_all_unique", |b| {
        b.iter_batched_ref(
            || {
                let mut fs = FontSystem::new();
                let mut buffer = Buffer::new(&mut fs, Metrics::new(14.0, 18.0));
                buffer.set_size(&mut fs, Some(800.0), None);
                (fs, buffer)
            },
            |(fs, buffer)| {
                for line in &unique_lines {
                    buffer.lines.clear();
                    buffer.set_text(fs, line, &Attrs::new(), Shaping::Advanced, None);
                    buffer.shape_until_scroll(fs, false);
                    black_box(&buffer);
                }
            },
            BatchSize::PerIteration,
        );
    });

    group.bench_function("100_lines_repeated_common_words", |b| {
        b.iter_batched_ref(
            || {
                let mut fs = FontSystem::new();
                let mut buffer = Buffer::new(&mut fs, Metrics::new(14.0, 18.0));
                buffer.set_size(&mut fs, Some(800.0), None);
                (fs, buffer)
            },
            |(fs, buffer)| {
                for line in &word_heavy_lines {
                    buffer.lines.clear();
                    buffer.set_text(fs, line, &Attrs::new(), Shaping::Advanced, None);
                    buffer.shape_until_scroll(fs, false);
                    black_box(&buffer);
                }
            },
            BatchSize::PerIteration,
        );
    });

    group.finish();
}

/// Benchmark ligature-heavy code with fresh FontSystem
fn bench_ligatures(c: &mut Criterion) {
    let mut group = c.benchmark_group("ligature_code");

    let ligature_lines: Vec<&str> = LIGATURE_HEAVY.lines().collect();

    group.bench_function("ligature_heavy_file", |b| {
        b.iter_batched_ref(
            || {
                let mut fs = FontSystem::new();
                let mut buffer = Buffer::new(&mut fs, Metrics::new(14.0, 18.0));
                buffer.set_size(&mut fs, Some(800.0), None);
                (fs, buffer)
            },
            |(fs, buffer)| {
                for line in &ligature_lines {
                    buffer.lines.clear();
                    buffer.set_text(fs, line, &Attrs::new(), Shaping::Advanced, None);
                    buffer.shape_until_scroll(fs, false);
                    black_box(&buffer);
                }
            },
            BatchSize::PerIteration,
        );
    });

    group.finish();
}

criterion_group!(
    benches,
    bench_cold_cache,
    bench_typing,
    bench_editing,
    bench_scrolling,
    bench_cache_effectiveness,
    bench_ligatures,
);

criterion_main!(benches);
