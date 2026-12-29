use super::*;

#[test]
fn a_mail_with_a_bold_word_and_a_list() {
    let mail = rich(
        "Hi Ben,\n\nThe meeting moved to **Thursday** at three.\nPlease bring:\n- the budget\n- the photos\n\nThanks",
    );
    assert_eq!(
        mail.html,
        "<p>Hi Ben,</p><p>The meeting moved to <b>Thursday</b> at three.<br>Please bring:</p>\
         <ul><li>the budget</li><li>the photos</li></ul><p>Thanks</p>"
    );
    assert_eq!(
        mail.plain,
        "Hi Ben,\n\nThe meeting moved to Thursday at three.\nPlease bring:\n- the budget\n- the photos\n\nThanks"
    );
}

#[test]
fn headings_numbers_links_and_signs_that_mean_nothing() {
    let page = rich("## Plan\n1. *Buy* `rice`\n2. See [the list](https://example.com/a?b=1&c=2)");
    assert_eq!(
        page.html,
        "<h2>Plan</h2><ol><li><i>Buy</i> <code>rice</code></li><li>See \
         <a href=\"https://example.com/a?b=1&amp;c=2\">the list</a></li></ol>"
    );
    assert_eq!(
        page.plain,
        "Plan\n1. Buy rice\n2. See the list (https://example.com/a?b=1&c=2)"
    );
    assert_eq!(ending("Bring:\n- the budget\n"), "the budget");
    // What is no mark stays, and nothing in it becomes a tag or a script.
    for (text, html) in [
        ("2 * 3 * 4 = 24", "<p>2 * 3 * 4 = 24</p>"),
        ("a **b", "<p>a **b</p>"),
        ("#1 of 3", "<p>#1 of 3</p>"),
        ("<img src=x>", "<p>&lt;img src=x&gt;</p>"),
        ("[x](javascript:alert)", "<p>[x](javascript:alert)</p>"),
    ] {
        assert_eq!(rich(text).html, html);
        assert_eq!(rich(text).plain, text);
    }
}
