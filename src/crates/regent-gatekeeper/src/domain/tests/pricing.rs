//! Unit tests for `pricing`.

#[test]
fn a_million_input_tokens_cost_the_list_price() {
    assert!((super::cost_usd(1_000_000) - 0.042).abs() < 1e-12);
    assert_eq!(super::cost_usd(0), 0.0);
}
