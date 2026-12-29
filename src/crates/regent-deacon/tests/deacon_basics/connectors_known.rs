// What the agent is told of connectors when it looks. Part of mcp.rs.
/// Asked "can you read my Gmail?", he could only say that he can't see it.
#[tokio::test]
async fn the_agent_knows_what_is_connected_and_what_could_be() {
    let mut r = Rig::new();
    let add = json!({"name":"notes","url":"https://example.com/mcp?a=1#x"});
    r.send(
        "mcp.add",
        json!({"name":"notes","url":"https://example.com/mcp"}),
    )
    .await
    .unwrap();
    assert!(r.send("mcp.add", add).await.is_err());
    let all = r.send("connectors.list", json!({})).await.unwrap();
    assert_eq!(
        all["connected"],
        json!([{"name":"notes","works":false,"tools":[]}])
    );
    let could = &all["could_be_connected"];
    let has = |kind: &str, name: &str| could[kind].as_array().unwrap().contains(&json!(name));
    assert!(has("needs a sign-in", "Notion"), "{could}");
    assert!(has(
        "needs an OAuth client of the user's own, then a sign-in",
        "Gmail"
    ));
    // Nothing to reach a server with, and not a page long.
    let told = all.to_string();
    assert!(
        !told.contains("https://") && told.len() < 2200,
        "{} letters",
        told.len()
    );

    let mail = r
        .send("connectors.list", json!({"name":"gmail"}))
        .await
        .unwrap();
    assert_eq!(mail["connected"], json!([]));
    assert_eq!(mail["could_be_connected"][0]["name"], "Gmail");
    assert!(mail["could_be_connected"][0]["hint"].is_string());
}
