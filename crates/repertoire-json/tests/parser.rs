//! The JSON parser is strict on purpose.

use repertoire_json::{parse, Json, MAX_DEPTH};

#[test]
fn parses_an_object() {
    let v = parse("{\"band\":0.05,\"yaw_ms\":300000,\"name\":\"x\"}").expect("parses");
    assert_eq!(v.get("band").and_then(Json::as_f64), Some(0.05));
    assert_eq!(v.get("yaw_ms").and_then(Json::as_i64), Some(300_000));
    assert_eq!(v.get("name").and_then(Json::as_str), Some("x"));
    assert_eq!(v.get("missing"), None);
}

#[test]
fn refuses_a_duplicate_key() {
    let err = parse("{\"a\":1,\"a\":2}").expect_err("must refuse");
    assert!(err.message.contains("appears twice"), "{}", err.message);
}

#[test]
fn refuses_trailing_characters() {
    let err = parse("{\"a\":1} {\"b\":2}").expect_err("must refuse");
    assert!(err.message.contains("trailing"), "{}", err.message);
}

#[test]
fn refuses_document_nested_past_the_depth_limit() {
    let deep = "[".repeat(MAX_DEPTH + 2) + &"]".repeat(MAX_DEPTH + 2);
    let err = parse(&deep).expect_err("must refuse");
    assert!(err.message.contains("depth limit"), "{}", err.message);
}

#[test]
fn reports_where_the_error_is() {
    let err = parse("{\n  \"a\": x\n}").expect_err("must refuse");
    assert_eq!(err.line, 2);
}

#[test]
fn keeps_unicode_escapes() {
    let v = parse("{\"s\":\"a\\u00e9\\n\"}").expect("parses");
    assert_eq!(v.get("s").and_then(Json::as_str), Some("a\u{e9}\n"));
}

#[test]
fn writes_a_float_back_the_same_way() {
    let v = parse("{\"b\":0.05}").expect("parses");
    assert_eq!(v.to_compact_string(), "{\"b\":0.05}");
}

#[test]
fn writes_a_whole_float_with_its_point() {
    let v = Json::Float(3.0);
    assert_eq!(v.to_compact_string(), "3.0");
    assert_eq!(parse("3.0").expect("parses").as_f64(), Some(3.0));
}

#[test]
fn writes_indented_json_that_reads_back() {
    let v = parse("{\"a\":[1,2],\"b\":{\"c\":true}}").expect("parses");
    let pretty = v.to_pretty_string();
    assert!(pretty.contains("\n"), "{pretty}");
    assert_eq!(parse(&pretty).expect("reads back"), v);
}

#[test]
fn refuses_an_unclosed_string() {
    let err = parse("{\"a\":\"b}").expect_err("must refuse");
    assert!(err.message.contains("not closed"), "{}", err.message);
}
