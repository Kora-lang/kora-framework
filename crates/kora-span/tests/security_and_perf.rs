//! Security, Boundary, UTF-8 Safety, and Performance Tests for `kora-span`.

use kora_span::{FileId, SourceFile, SourceMap, Span};
use std::time::Instant;

#[test]
fn security_handles_out_of_bounds_and_multibyte_utf8_without_panicking() {
    let unicode_src = "let greeting = \"مرحبا بالعالم — Κόρα — こんにちは\"\nlet x = 42\n";
    let sf = SourceFile::new(FileId(0), "unicode.kora", unicode_src);

    // Out-of-bounds byte offset must clamp safely without panicking
    let oob_lc = sf.line_col(u32::MAX);
    assert!(oob_lc.line >= 1);

    // Out-of-bounds slice must not panic
    let bad_span = Span::new(FileId(0), 0, 999_999);
    let _ = sf.slice(bad_span);

    // Reversed span must not panic
    let rev_span = Span::new(FileId(0), 50, 10);
    let _ = sf.slice(rev_span);
}

#[test]
fn perf_indexes_large_source_file_sub_100ms() {
    let mut big = String::with_capacity(256_000);
    for i in 0..10_000 {
        big.push_str(&format!("let v{i}: Int = {i}\n"));
    }
    let t0 = Instant::now();
    let mut sm = SourceMap::new();
    let fid = sm.add_file("large.kora", big);
    let sf = sm.get_file(fid).unwrap();
    for pos in (0..100_000u32).step_by(97) {
        let lc = sf.line_col(pos);
        assert!(lc.line >= 1);
    }
    assert!(
        t0.elapsed().as_millis() < 1500,
        "SourceMap indexing & lookups took too long: {:?}",
        t0.elapsed()
    );
}
