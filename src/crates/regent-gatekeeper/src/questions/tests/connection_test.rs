//! Unit tests for the canned connection-test request.

#[test]
fn the_canned_request_is_valid_and_carries_no_user_fields() {
    assert!(super::questions().validate().is_ok());
    assert_eq!(super::state().fields(), ["sample_message"]);
}
