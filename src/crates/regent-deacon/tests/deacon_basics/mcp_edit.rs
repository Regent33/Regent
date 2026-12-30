#[tokio::test]
async fn edit_is_atomic_disables_access_and_refuses_stale_revisions() {
    let mut r = Rig::new();
    for name in ["work", "other"] {
        r.send(
            "mcp.add",
            json!({"name":name,"url":"https://example.com/mcp","allow_chat":true}),
        )
        .await
        .unwrap();
    }
    let list = r.send("mcp.list", json!({})).await.unwrap();
    let rev = &list["servers"][1]["revision"];
    for patch in [
        json!({"name":"work","revision":"stale","new_name":"new"}),
        json!({"name":"work","revision":rev,"new_name":"other"}),
        json!({"name":"work","revision":rev,"url":"http://example.com/"}),
        json!({"name":"work","revision":rev,"allow_chat":true}),
    ] {
        assert!(r.send("mcp.edit", patch).await.is_err())
    }
    r.send(
        "mcp.edit",
        json!({"name":"work","revision":rev,"url":"https://new.example/mcp","new_name":"working"}),
    )
    .await
    .unwrap();
    let list = r.send("mcp.list", json!({})).await.unwrap();
    let updated = &list["servers"][1];
    assert_eq!(updated["name"], "working");
    assert_eq!(updated["url"], "https://new.example/mcp");
    assert_eq!(updated["enabled"], false);
    assert_eq!(updated["allow_chat"], false);
    assert_ne!(updated["revision"], *rev);
    assert!(
        r.send(
            "mcp.set",
            json!({"name":"working","revision":rev,"allow_chat":true})
        )
        .await
        .is_err()
    );
}
