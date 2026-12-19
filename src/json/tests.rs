use super::*;

fn rt(s: &str) -> String {
    parse(s).unwrap().to_string_compact()
}

#[test]
fn roundtrip_compact_identity() {
    for s in [
        "{}", "[]", "null", "true", "false", "0", "-0", "0.10", "1E-8", "1e+5", "-12.50E3",
        r#"{"a":[],"b":{},"c":[{"d":null}],"e":[1,2.0,"x"]}"#,
    ] {
        assert_eq!(rt(s), s);
    }
}

#[test]
fn numbers_keep_text() {
    let j = parse("[0.10,-0,1E-8,100,2.50]").unwrap();
    let a = j.as_arr().unwrap();
    assert_eq!(a[0].as_num_text(), Some("0.10"));
    assert_eq!(a[0].as_decimal().unwrap().scale(), 2);
    assert_eq!(a[1].as_num_text(), Some("-0"));
    assert_eq!(a[1].as_i64(), Some(0));
    assert_eq!(a[2].as_decimal().unwrap().scale(), 8);
    assert_eq!(a[3].as_i64(), Some(100));
    assert_eq!(a[4].as_i64(), None);
}

#[test]
fn bad_numbers() {
    for s in ["01", "-", "1.", ".5", "+1", "1e", "1e+", "--1", "0x10", "1.2.3", "NaN"] {
        assert!(parse(s).is_err(), "{}", s);
    }
}

#[test]
fn decimal_writes_java_to_string() {
    let z = Decimal::parse("0E-8").unwrap();
    assert_eq!(Json::dec(&z).to_string_compact(), "0E-8");
    let a = Decimal::parse("0.01000000").unwrap();
    assert_eq!(Json::dec(&a).to_string_compact(), "0.01000000");
    let b = Decimal::parse("0.00000001").unwrap();
    assert_eq!(Json::dec(&b).to_string_compact(), "1E-8");
    assert_eq!(Json::int(-5).to_string_compact(), "-5");
}

#[test]
fn string_escapes_like_jackson() {
    let j = Json::str("a\"b\\c/d\n\t\u{8}\u{c}\r\u{1}\u{1f}\u{7f}é€😀\u{2028}");
    assert_eq!(
        j.to_string_compact(),
        "\"a\\\"b\\\\c/d\\n\\t\\b\\f\\r\\u0001\\u001F\u{7f}é€😀\u{2028}\""
    );
}

#[test]
fn string_parse_escapes_and_unicode() {
    let j = parse(r#""\u00e9\u20AC\ud83d\ude00\/\n\"\\ \b\f\r\t""#).unwrap();
    assert_eq!(j.as_str(), Some("é€😀/\n\"\\ \u{8}\u{c}\r\t"));
    assert!(parse(r#""\ud83d""#).is_err());
    assert!(parse(r#""\ud83dx""#).is_err());
    assert!(parse(r#""\ude00""#).is_err());
    assert!(parse(r#""\ud83d\u0041""#).is_err());
    assert!(parse(r#""\u12""#).is_err());
    assert!(parse(r#""\x""#).is_err());
    assert!(parse("\"a\nb\"").is_err());
    assert!(parse("\"abc").is_err());
    // non-ASCII passes through and is written back raw
    assert_eq!(rt("\"Operação 😀\""), "\"Operação 😀\"");
}

#[test]
fn order_and_duplicates_preserved() {
    let j = parse(r#"{"z":1,"a":2,"z":3}"#).unwrap();
    assert_eq!(j.to_string_compact(), r#"{"z":1,"a":2,"z":3}"#);
    assert_eq!(j.get("z").unwrap().as_i64(), Some(1));
    assert_eq!(j.as_obj().unwrap().len(), 3);
}

#[test]
fn whitespace_and_structure_errors() {
    assert_eq!(rt(" \t\r\n{ \"a\" : [ 1 , 2 ] }\n"), r#"{"a":[1,2]}"#);
    for s in ["", " ", "{", "[1,", "[1 2]", "{\"a\"}", "{\"a\":}", "{a:1}", "[1,]", "{\"a\":1,}", "1 2", "nul", "tru", "[}", "\u{feff}1"] {
        assert!(parse(s).is_err(), "{:?}", s);
    }
}

#[test]
fn error_position() {
    let e = parse("{\n  \"a\": x\n}").unwrap_err();
    assert_eq!((e.line, e.col, e.pos), (2, 8, 9));
    assert!(e.to_string().contains("line 2, column 8"));
}

#[test]
fn depth_limit() {
    let ok = "[".repeat(512) + &"]".repeat(512);
    assert!(parse(&ok).is_ok());
    let bad = "[".repeat(513) + &"]".repeat(513);
    assert_eq!(parse(&bad).unwrap_err().msg, "nesting too deep");
    let obj = "{\"a\":".repeat(513) + "1" + &"}".repeat(513);
    assert!(parse(&obj).is_err());
    let huge = "[".repeat(1_000_000);
    assert!(parse(&huge).is_err());
}

#[test]
fn builder_null_modes() {
    let o = Json::obj().put("a", Json::int(1)).opt("b", None).opt("c", Some(Json::Bool(true))).build();
    assert_eq!(o.to_string_compact(), r#"{"a":1,"c":true}"#);
    let o = Json::obj_with(NullMode::Write).opt("b", None).put("n", Json::Null).build();
    assert_eq!(o.to_string_compact(), r#"{"b":null,"n":null}"#);
}

#[test]
fn getters() {
    let j = parse(r#"{"s":"x","b":true,"n":null,"a":[1],"o":{}}"#).unwrap();
    assert_eq!(j.get("s").unwrap().as_str(), Some("x"));
    assert_eq!(j.get("b").unwrap().as_bool(), Some(true));
    assert!(j.get("n").unwrap().is_null());
    assert_eq!(j.get("a").unwrap().as_arr().unwrap().len(), 1);
    assert!(j.get("o").unwrap().as_obj().unwrap().is_empty());
    assert!(j.get("zz").is_none());
    assert!(j.get("s").unwrap().as_bool().is_none());
}

#[test]
fn pretty_format() {
    let j = parse(r#"{"a":[],"b":{},"c":[{"d":null,"e":1}]}"#).unwrap();
    assert_eq!(
        j.to_string_pretty(),
        "{\n  \"a\": [],\n  \"b\": {},\n  \"c\": [\n    {\n      \"d\": null,\n      \"e\": 1\n    }\n  ]\n}"
    );
}
