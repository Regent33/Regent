//! The Library through the real dispatcher (second brain): from files on disk
//! to linked pages, and what it costs and leaves behind on the way.

use crate::library_rig::Rig;
use serde_json::json;

#[path = "../../../regent-tools/tests/fixtures/pdf.rs"]
mod pdf;

fn html(text: &str) -> Vec<u8> {
    format!("<html><head><style>p{{}}</style></head><body><p>{text}</p></body></html>").into_bytes()
}

/// Notes, web pages and PDFs, and what each says about which topic.
fn ten_sources() -> Vec<(&'static str, Vec<u8>, &'static str)> {
    let says = [
        (
            "ferry.md",
            "Ferry = The ferry leaves at nine.; Cebu = Cebu is an island.",
        ),
        (
            "prices.pdf",
            "Ferry = A ferry ticket costs 500 pesos.; Tickets = Tickets are sold at pier 1.",
        ),
        (
            "cebu.html",
            "Cebu = Cebu has a bridge.; Lapu-Lapu = Lapu-Lapu is a city.",
        ),
        (
            "hotel.txt",
            "Hotel = The hotel has 12 rooms.; Cebu = The hotel is in Cebu.",
        ),
        (
            "food.md",
            "Lechon = Lechon is roast pig.; Cebu = Cebu is known for lechon.",
        ),
        (
            "weather.htm",
            "Weather = It rains in July.; Ferry = Storms stop the ferry.",
        ),
        (
            "bus.txt",
            "Bus = The bus runs all night.; Tickets = Bus tickets cost 20 pesos.",
        ),
        (
            "dive.pdf",
            "Diving = Moalboal has sardines.; Cebu = Moalboal is in the south.",
        ),
        (
            "notes.csv",
            "Budget = The trip may cost 9000 pesos.; Hotel = A room is 1500.",
        ),
        (
            "history.markdown",
            "Lapu-Lapu = He won at Mactan in 1521.; Mactan = Mactan is an island.",
        ),
    ];
    says.map(|(name, text)| {
        let bytes = match name.rsplit('.').next().unwrap() {
            "pdf" => pdf::pdf(text),
            "html" | "htm" => html(text),
            _ => text.as_bytes().to_vec(),
        };
        (name, bytes, text)
    })
    .into()
}

#[tokio::test]
async fn ten_mixed_sources_give_linked_pages_and_each_claim_leads_to_its_source() {
    let mut rig = Rig::new();
    for (name, bytes, _) in ten_sources() {
        rig.add(name, &bytes).await.unwrap();
    }
    for (name, bytes, says) in ten_sources() {
        for (topic, claim) in says.split(';').map(|part| part.split_once('=').unwrap()) {
            let line = format!("- {} ([[sources/{name}|{name}]])", claim.trim());
            let page = rig.page(topic.trim());
            assert!(page.lines().any(|l| l == line), "{line}\n---\n{page}");
        }
        let kept = rig.dir.path().join("library/sources").join(name);
        assert_eq!(std::fs::read(kept).unwrap(), bytes, "{name} is unchanged");
    }
    // Every link, in every file, is a path to a file that is there.
    let library = rig.dir.path().join("library");
    let mut links = 0;
    for (path, bytes) in rig.files() {
        let text = String::from_utf8_lossy(&bytes).into_owned();
        for link in text.split("[[").skip(1) {
            let target = link.split('|').next().unwrap();
            let page = library.join(format!("{target}.md"));
            assert!(
                page.is_file() || library.join(target).is_file(),
                "{path:?}: {target}"
            );
            links += 1;
        }
    }
    assert!(links > 60, "{links}");
    let listed = rig.send("library.list", json!({})).await.unwrap();
    assert_eq!(listed["sources"].as_array().unwrap().len(), 10, "{listed}");
    assert_eq!(listed["pages"].as_array().unwrap().len(), 11, "{listed}");
    let shown = rig
        .send("library.show", json!({"page": "ferry"}))
        .await
        .unwrap();
    for source in ["ferry.md", "prices.pdf", "weather.htm"] {
        assert!(shown["text"].as_str().unwrap().contains(source), "{shown}");
    }
}

#[tokio::test]
async fn nothing_is_sent_or_written_before_the_owner_says_yes() {
    let mut rig = Rig::new();
    let path = rig.file("ferry.md", b"Ferry = The ferry leaves at nine.");
    let told = rig
        .send("library.add", json!({"path": path}))
        .await
        .unwrap();
    assert_eq!(
        (&told["name"], &told["bytes"]),
        (&json!("ferry.md"), &json!(33))
    );
    assert!(told["reads"].as_u64().unwrap() > 200, "{told}");
    assert_eq!(
        (&told["writes"], &told["model"]),
        (&json!(16_000), &json!("reader"))
    );
    assert!(rig.model.asked.lock().unwrap().is_empty());
    assert!(!rig.dir.path().join("library").exists());

    rig.send("library.add", json!({"path": path, "yes": true}))
        .await
        .unwrap();
    let asked = rig.model.asked.lock().unwrap()[0].clone();
    assert!(asked.tools.is_empty(), "whoever reads a source can't act");
    assert_eq!(
        asked.messages.len(),
        1,
        "it is told nothing about the owner"
    );
    assert_eq!(asked.max_tokens, Some(16_000));
}

#[tokio::test]
async fn the_same_source_twice_costs_nothing_the_second_time() {
    let mut rig = Rig::new();
    let text = b"Ferry = The ferry leaves at nine.";
    rig.add("ferry.md", text).await.unwrap();
    let before = rig.files();
    let again = rig.add("copy of ferry.txt", text).await.unwrap();
    assert_eq!(again, json!({"already": "ferry.md"}));
    assert_eq!(rig.model.asked.lock().unwrap().len(), 1);
    assert_eq!(rig.files(), before);
}

#[tokio::test]
async fn a_broken_or_cut_off_answer_leaves_the_library_as_it_was() {
    let mut rig = Rig::new();
    rig.add("ferry.md", b"Ferry = The ferry leaves at nine.")
        .await
        .unwrap();
    let before = rig.files();
    let text = b"Ferry = A ticket costs 500 pesos.";
    for answer in [
        r#"{"pages":[{"title":"Ferry","claims":["A ticket costs 500 pesos."]},{"title":"Ti"#,
        r#"<think>{"pages":[{"title":"Ferry","claims":["Half a thought."]}]}"#,
        "I can't read that.",
        "",
    ] {
        *rig.model.says.lock().unwrap() = Some(answer.to_owned());
        let error = rig.add("prices.md", text).await.unwrap_err();
        assert!(error.starts_with("Nothing was added"), "{error}");
        assert_eq!(rig.files(), before, "{answer}");
    }
    // The next try works, as if nothing had happened.
    rig.add("prices.md", text).await.unwrap();
    assert!(
        rig.page("Ferry")
            .contains("[[sources/prices.md|prices.md]]")
    );
}

/// A model on the owner's own PC may hold no more than 8,000 tokens.
#[tokio::test]
async fn a_small_model_reads_a_note_and_refuses_a_book() {
    let mut rig = Rig::new();
    *rig.model.window.lock().unwrap() = Some(8_000);
    let note = rig.file("ferry.md", b"Ferry = The ferry leaves at nine.");
    let told = rig.send("library.add", json!({"path": note})).await;
    assert_eq!(told.unwrap()["writes"], 4_000);
    let book = "Ferry = The ferry leaves at nine. ".repeat(600);
    let error = rig.add("book.md", book.as_bytes()).await.unwrap_err();
    assert!(error.contains("too much for reader"), "{error}");
    assert!(rig.model.asked.lock().unwrap().is_empty());
}

/// What the App draws: pages as dots, "See also" as lines, plain words.
#[tokio::test]
async fn the_graph_shows_pages_their_claims_and_each_link_once() {
    let mut rig = Rig::new();
    let folder = rig.dir.path().join("library");
    let empty = rig.send("library.graph", json!({})).await.unwrap();
    let nothing = json!({"folder": folder, "sources": 0, "nodes": [], "edges": []});
    assert_eq!(empty, nothing);

    let ferry =
        br"Ferry = It [leaves] at <nine> \o/ `sharp`.; Cebu = Cebu is an island.; Gone = X.";
    rig.add("ferry.md", ferry).await.unwrap();
    rig.add("fares.txt", b"Ferry = A ticket costs 500 pesos.")
        .await
        .unwrap();
    std::fs::remove_file(folder.join("pages/Gone.md")).unwrap();
    let cebu = rig.page("Cebu") + "My own note.\n";
    std::fs::write(folder.join("pages/Cebu.md"), cebu).unwrap();

    let ferry = [
        json!({"claim": r"It [leaves] at <nine> \o/ `sharp`.", "source": "ferry.md"}),
        json!({"claim": "A ticket costs 500 pesos.", "source": "fares.txt"}),
    ];
    let cebu = [
        json!({"claim": "Cebu is an island.", "source": "ferry.md"}),
        json!({"claim": "My own note.", "source": null}),
    ];
    let expected = json!({
        "folder": folder,
        "sources": 2,
        "nodes": [
            {"id": "Cebu", "kind": "page", "name": "Cebu", "claims": cebu},
            {"id": "Ferry", "kind": "page", "name": "Ferry", "claims": ferry},
        ],
        "edges": [{"src": "Cebu", "dst": "Ferry", "relation": "see_also", "weight": 1}],
    });
    assert_eq!(
        rig.send("library.graph", json!({})).await.unwrap(),
        expected
    );
}
