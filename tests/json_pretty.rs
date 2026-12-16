#![cfg(feature = "json")]

use omnifile::desktop::json::pretty_json;

#[test]
fn pretty_print_keeps_lexemes_and_member_order() {
    let source = br#"{"z":1E+2,"b":[{},{"x":"a b \" c","y":[]}],"a":-0}"#;
    let expected = r#"{
  "z": 1E+2,
  "b": [
    {},
    {
      "x": "a b \" c",
      "y": []
    }
  ],
  "a": -0
}"#;
    assert_eq!(pretty_json(source).unwrap(), expected.as_bytes());
    assert!(pretty_json(br#"{"a":1,}"#).is_err());
}
