use super::*;

#[test]
fn a_chat_is_told_the_common_kinds_and_where_the_rest_are() {
    let told = told();
    assert!(told.contains("\nflow {"));
    assert!(told.contains("\nPhysics: forces wave circuit"));
    assert!(told.contains("skill_view with name \"diagrams\""));
    // Every App chat carries this, so it stays small.
    assert!(told.len() < 7_500, "{} bytes", told.len());
}

#[test]
fn only_a_chat_in_the_app_hears_of_it() {
    // The test process has no REGENT_DRAWS, like the terminal and the gateway.
    assert_eq!(drawing_line(None), "");
    assert_eq!(drawing_line(Some("telegram:1")), "");
}
