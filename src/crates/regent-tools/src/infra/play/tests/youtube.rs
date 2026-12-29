use super::*;

#[test]
fn extracts_and_ranks_embedded_search_rows() {
    let html = r#"<script>var ytInitialData = {"contents":[
      {"videoRenderer":{"videoId":"studio_id","title":{"runs":[{"text":"Song (Official Video)"}]},"ownerText":{"runs":[{"text":"ArtistVEVO"}]},"viewCountText":{"simpleText":"1,200,000 views"}}},
      {"videoRenderer":{"videoId":"cover_id","title":{"runs":[{"text":"Song cover by Platinum Blues"}]},"ownerText":{"runs":[{"text":"Platinum Blues"}]},"viewCountText":{"simpleText":"15,000 views"}}}
    ]};</script>"#;
    assert_eq!(
        pick(&initial_data(html).unwrap(), "song cover Platinum Blues")
            .unwrap()
            .0,
        "cover_id"
    );
}

/// Serves these pages in order, one per request, then stops.
async fn pages(pages: Vec<&'static str>) -> String {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let server = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/results", server.local_addr().unwrap());
    tokio::spawn(async move {
        for page in pages {
            let (mut socket, _) = server.accept().await.unwrap();
            let _ = socket.read(&mut [0; 4096]).await;
            let head = "HTTP/1.1 200 OK\r\nconnection: close\r\ncontent-length:";
            let reply = format!("{head} {}\r\n\r\n{page}", page.len());
            socket.write_all(reply.as_bytes()).await.unwrap();
        }
    });
    url
}

const GOOD: &str =
    r#"var ytInitialData = {"videoRenderer":{"videoId":"abc","title":{"simpleText":"Engine"}}};"#;
const EMPTY: &str = "var ytInitialData = {};";
const ODD: &str = "<html>the results are not in this page</html>";

#[tokio::test]
async fn a_page_without_its_results_is_asked_for_again() {
    let found = search(&pages(vec![ODD, GOOD]).await, "engine").await;
    assert_eq!(found.unwrap().unwrap().0, "abc");
}

#[tokio::test]
async fn an_unreadable_search_is_a_failure_and_an_empty_one_is_not() {
    assert!(
        search(&pages(vec![ODD, ODD]).await, "engine")
            .await
            .is_err()
    );
    assert_eq!(search(&pages(vec![EMPTY]).await, "engine").await, Ok(None));
}

#[test]
fn balanced_json_ignores_braces_inside_strings() {
    assert_eq!(
        balanced_object(r#"{"title":"a } b","ok":true}; tail"#),
        Some(r#"{"title":"a } b","ok":true}"#)
    );
}

#[test]
fn rejects_non_video_ids() {
    let renderer = serde_json::json!({
        "videoId": "bad&id",
        "title": {"simpleText": "Song"}
    });
    assert!(video_row(&renderer).is_none());
}

#[tokio::test]
#[ignore = "requires live YouTube access"]
async fn resolves_public_search_live() {
    let (id, title) = resolve("Don't Matter cover by Platinum Blues")
        .await
        .expect("YouTube should answer")
        .expect("public YouTube search should return a playable video");
    assert!(!id.is_empty());
    assert!(!title.is_empty());
    println!("resolved {id}: {title}");
}
