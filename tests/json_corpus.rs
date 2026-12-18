//! Parity proof: every corpus file goes through parse and write.
//!
//! * `response.json` was written by the Java service (Jackson, compact, no final newline):
//!   the compact writer must reproduce it byte for byte.
//! * `request.json` was written by hand, indented with 2 spaces (52 files) or 4 spaces (1 file, validacoes__Teste_validacao_88), `"k": v`, and with or
//!   without a final line feed (33 of 53 have it): the pretty writer must reproduce it
//!   byte for byte after dropping that one optional final `\n`.

use calculadora_rtc_rs::json::parse;
use std::fs;
use std::path::Path;

fn dirs() -> Vec<std::path::PathBuf> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("corpus/regular");
    let mut v: Vec<_> = fs::read_dir(root).unwrap().map(|e| e.unwrap().path()).filter(|p| p.is_dir()).collect();
    v.sort();
    v
}

#[test]
fn responses_roundtrip_byte_for_byte() {
    let mut n = 0;
    for d in dirs() {
        let f = d.join("response.json");
        if !f.exists() {
            continue;
        }
        let text = fs::read_to_string(&f).unwrap();
        let j = parse(&text).unwrap_or_else(|e| panic!("{}: {}", f.display(), e));
        assert!(j.to_string_compact() == text, "not identical: {}", f.display());
        n += 1;
    }
    assert!(n >= 50, "corpus too small: {}", n);
    println!("responses identical: {}", n);
}

#[test]
fn requests_roundtrip_byte_for_byte() {
    let mut n = 0;
    for d in dirs() {
        let f = d.join("request.json");
        if !f.exists() {
            continue;
        }
        let text = fs::read_to_string(&f).unwrap();
        let body = text.strip_suffix('\n').unwrap_or(&text);
        let j = parse(&text).unwrap_or_else(|e| panic!("{}: {}", f.display(), e));
        let width = body.lines().nth(1).map_or(2, |l| l.len() - l.trim_start().len());
        assert!(j.to_string_indented(width) == body, "not identical (pretty): {}", f.display());
        // The compact form must reparse to the same tree.
        assert_eq!(parse(&j.to_string_compact()).unwrap(), j);
        n += 1;
    }
    assert!(n >= 50, "corpus too small: {}", n);
    println!("requests identical: {}", n);
}
