// Each test crate uses only some of these helpers.
#![allow(dead_code)]

#[track_caller]
pub fn assert_html(source: &str, expected: &str) {
    assert_eq!(b_html::convert(source), Ok(expected.to_owned()));
}

#[track_caller]
pub fn assert_error(source: &str, line_number: usize, column_number: usize, message: &str) {
    match b_html::convert(source) {
        Err(error) => assert_eq!(
            (
                error.line_number(),
                error.column_number(),
                error.to_string().as_str()
            ),
            (line_number, column_number, message)
        ),
        Ok(html) => panic!("expected an error, but converted to {html:?}"),
    }
}
