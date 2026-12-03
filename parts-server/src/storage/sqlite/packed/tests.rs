use super::*;

#[test]
fn long_texts_are_compressed_and_read_back() {
    let json = format!(r#"{{"eplan_variants": [{}]}}"#, vec![r#"{"x": 1.5, "y": 2.5, "layer": "EPLAN107"}"#; 200].join(", "));
    let Value::Blob(packed) = pack(json.clone()).unwrap() else { panic!("not compressed") };
    assert!(packed.len() * 10 < json.len(), "{} of {} bytes", packed.len(), json.len());
    assert_eq!(unpack(ValueRef::Blob(&packed)).unwrap(), json);
    // Short texts and the rows of earlier versions are plain text.
    assert_eq!(pack("{}".into()).unwrap(), Value::Text("{}".into()));
    assert_eq!(unpack(ValueRef::Text(b"{\"a\": 1}")).unwrap(), "{\"a\": 1}");
    assert_eq!(unpack_optional(ValueRef::Null).unwrap(), None);
    assert!(unpack(ValueRef::Integer(1)).is_err());
}

#[test]
fn files_are_compressed_only_when_it_pays() {
    let macro_text = "<O4 Build=\"1\"><O17 A1=\"0\" A2=\"1\"/></O4>\n".repeat(500).into_bytes();
    let packed = pack_file(&macro_text).unwrap().expect("text compresses");
    assert_eq!(unpack_file(packed, true).unwrap(), macro_text);
    // Data that is already compressed (images, archives) is stored as it is.
    let noise = crate::storage::sqlite::tests::noise(20_000);
    assert_eq!(pack_file(&noise).unwrap(), None);
    assert_eq!(pack_file(&[]).unwrap(), None);
    assert_eq!(unpack_file(noise.clone(), false).unwrap(), noise);
}
