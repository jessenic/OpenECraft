use super::*;

fn mark(request: &mut ehttp::Request) {
    request.headers.insert("X-Prepared", "1");
}

#[test]
fn every_request_is_prepared_as_the_page_set() {
    set_prepare(mark);
    let request = prepared(ehttp::Request::get("http://127.0.0.1:1/"));
    assert_eq!(request.headers.get("X-Prepared"), Some("1"));
}
