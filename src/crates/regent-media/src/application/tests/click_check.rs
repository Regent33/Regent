//! Browser-gated: small prototypes with controls that work, don't, throw, or
//! send a form nobody handles.

use super::*;
use crate::application::export_project::tests::browser;
use crate::application::timeline_check::poster_checked;

const COMP: &str = r#"{"kind":"prototype","width":390,"height":844}"#;

/// The warnings for `body` as a phone prototype, or `None` with no browser.
async fn warnings_for(body: &str) -> Option<Vec<String>> {
    let _env = crate::infra::test_support::env_read().await;
    if !browser() {
        return None;
    }
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("composition.json"), COMP).unwrap();
    std::fs::write(
        dir.path().join("index.html"),
        format!("<!doctype html><body>{body}</body>"),
    )
    .unwrap();
    let comp = Composition::load(dir.path()).unwrap();
    let checked = poster_checked(dir.path(), &comp).await.expect("a poster");
    assert!(image::load_from_memory(&checked.png).is_ok());
    Some(checked.warnings)
}

#[tokio::test(flavor = "multi_thread")]
async fn a_prototype_that_behaves_has_no_warnings() {
    // Links to screens, tabs drawn again at each click, a checked form, a
    // timer, a dialog and its closing button that shows only once it is open.
    let html = r##"
      <section data-screen="Home" id="home"><a href="#cart">Cart</a>
        <nav></nav><p id="out"></p>
        <form id="f"><input required name="mail" type="email"><button>Sign up</button></form>
        <button id="later">Save</button><button id="open">Terms</button>
        <dialog id="d"><button id="shut">Close</button></dialog></section>
      <section data-screen="Cart" id="cart"><a href="#home">Back</a></section>
      <script>
        let tab = 'Day';
        const draw = () => {
          document.querySelector('nav').innerHTML = ['Day', 'Week']
            .map((t) => `<button aria-pressed="${t === tab}" data-t="${t}">${t}</button>`).join('');
          document.getElementById('out').textContent = tab;
        };
        draw();
        document.querySelector('nav').onclick = (e) => { if (e.target.dataset.t) { tab = e.target.dataset.t; draw(); } };
        const at = (id) => document.getElementById(id);
        at('f').onsubmit = (e) => { e.preventDefault(); at('out').textContent = 'Thanks'; };
        at('later').onclick = () => setTimeout(() => (at('out').textContent = 'Saved'), 400);
        at('open').onclick = () => at('d').showModal();
        at('shut').onclick = () => at('d').close();
      </script>"##;
    let Some(warnings) = warnings_for(html).await else {
        return;
    };
    assert!(warnings.is_empty(), "{warnings:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn dead_buttons_and_links_throwing_ones_and_plain_forms_are_named() {
    let html = r##"
      <section data-screen="Home" id="home">
        <button>Buy now</button><a href="#nowhere">Help</a>
        <button onclick="missing()">Pay</button>
        <button onclick="confirm('Sure?')">Delete</button>
        <form><input name="q"><button>Search</button></form>
      </section>"##;
    let Some(warnings) = warnings_for(html).await else {
        return;
    };
    let all = warnings.join("\n");
    assert_eq!(warnings.len(), 4, "{all}");
    assert!(
        warnings[0].contains(r#"does nothing: "Buy now", "Help"."#),
        "{all}"
    );
    assert!(
        warnings[1].contains("Pay: ") && warnings[1].contains("missing"),
        "{all}"
    );
    assert!(warnings[2].contains(r#""Search""#), "{all}");
    assert!(warnings[3].contains("confirm()"), "{all}");
}

/// What the `create` skill shows a model has to pass the check itself.
#[tokio::test(flavor = "multi_thread")]
async fn the_example_in_the_skill_works() {
    let recipe = include_str!("../../../../regent-skills/skills/create/references/prototypes.md");
    let html = recipe
        .replace("\r\n", "\n")
        .split("```html\n")
        .nth(1)
        .and_then(|rest| rest.split("\n```").next().map(str::to_owned))
        .expect("the example");
    // The kit's style sheet is not beside this test's page.
    let html = html.replace(r#"<link rel="stylesheet" href="kit/regent.css">"#, "");
    let Some(warnings) = warnings_for(&html).await else {
        return;
    };
    assert!(warnings.is_empty(), "{warnings:?}");
}

#[test]
fn a_long_list_is_cut() {
    let dead = (0..11).map(|i| format!("b{i}")).collect();
    let said = warnings(Clicks {
        dead,
        ..Clicks::default()
    });
    assert!(said[0].contains("\"b7\" and 3 more."), "{said:?}");
}
