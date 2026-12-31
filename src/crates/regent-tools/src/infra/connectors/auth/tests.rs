//! The provider is synthetic. The PKCE flow and loopback socket are real.
use super::*;
use rmcp::transport::auth::{OAuthHttpClient, OAuthHttpClientFuture, OAuthHttpRequest};
use serde_json::json;
use std::sync::Arc;

/// Whether it registers programs, and then only those it can send back to `localhost`.
struct Provider {
    registers: bool,
}
impl OAuthHttpClient for Provider {
    fn execute(&self, req: OAuthHttpRequest) -> OAuthHttpClientFuture<'_> {
        let registers = self.registers;
        Box::pin(async move {
            let path = req.request.uri().path();
            if path == "/register" {
                let asked = String::from_utf8_lossy(req.request.body()).into_owned();
                let (status, said) = match asked.contains("http://localhost:") {
                    true => (
                        201,
                        json!({"client_id":"by-name","redirect_uris":serde_json::from_str::<serde_json::Value>(&asked)?["redirect_uris"]}),
                    ),
                    false => (400, json!({"error":"invalid_client_metadata"})),
                };
                return Ok(http::Response::builder()
                    .status(status)
                    .header("content-type", "application/json")
                    .body(serde_json::to_vec(&said)?)?);
            }
            let data = if path.contains("oauth-protected-resource") {
                json!({"resource":"https://mock.example/mcp","authorization_servers":["https://mock.example"]})
            } else if path.contains("oauth-authorization-server")
                || path.contains("openid-configuration")
            {
                let mut about = json!({"issuer":"https://mock.example","authorization_endpoint":"https://mock.example/login",
                    "token_endpoint":"https://mock.example/token","code_challenge_methods_supported":["S256"],
                    "response_types_supported":["code"],"grant_types_supported":["authorization_code","refresh_token"],
                    "client_id_metadata_document_supported":true,
                    "token_endpoint_auth_methods_supported":["none"]});
                if registers {
                    about["registration_endpoint"] = json!("https://mock.example/register");
                }
                about
            } else if path == "/token" {
                let body = String::from_utf8_lossy(req.request.body());
                if body.contains("grant_type=refresh_token") {
                    json!({"token_type":"Bearer","access_token":"second","expires_in":3600})
                } else {
                    assert!(body.contains("code_verifier="));
                    assert!(body.contains("code=sample"));
                    json!({"token_type":"Bearer","access_token":"first","refresh_token":"synthetic","expires_in":0})
                }
            } else {
                return Ok(http::Response::builder().status(401).header("www-authenticate","Bearer resource_metadata=\"https://mock.example/.well-known/oauth-protected-resource/mcp\"").body(vec![])?);
            };
            Ok(http::Response::builder()
                .status(200)
                .header("content-type", "application/json")
                .body(serde_json::to_vec(&data)?)?)
        })
    }
}

async fn manager() -> AuthorizationManager {
    of(Provider { registers: false }).await
}
async fn of(provider: Provider) -> AuthorizationManager {
    AuthorizationManager::new_with_oauth_http_client("https://mock.example/mcp", Arc::new(provider))
        .await
        .unwrap()
}

/// The first has no address where programs register, like ElevenLabs. The second
/// registers only a way back by name, like Calendly and Epidemic Sound (which also
/// says it reads who somebody is), and the browser finds it.
/// One test: only one sign-in can be on its way.
#[tokio::test]
async fn every_service_is_asked_in_the_way_it_takes() {
    let temp = tempfile::tempdir().unwrap();
    let config = Server {
        url: Some("https://mock.example/mcp".into()),
        ..Default::default()
    };
    let begun = begin(temp.path(), "voices", &config, None, manager().await).await;
    let url = Url::parse(&begun.unwrap().0).unwrap();
    let id = url.query_pairs().find(|(k, _)| k == "client_id").unwrap();
    assert_eq!(id.1, WHO);

    let by_name = of(Provider { registers: true }).await;
    let begun = begin(temp.path(), "dates", &config, None, by_name).await;
    let url = Url::parse(&begun.unwrap().0).unwrap();
    let asked = |key: &str| url.query_pairs().find(|(k, _)| k == key).unwrap().1;
    let mut back = Url::parse(&asked("redirect_uri")).unwrap();
    assert_eq!(back.host_str(), Some("localhost"));
    back.query_pairs_mut()
        .append_pair("state", &asked("state"))
        .append_pair("code", "sample");
    let browser = reqwest::Client::builder().no_proxy().build().unwrap();
    let shown = browser.get(back).send().await.unwrap().text().await;
    assert!(shown.unwrap().contains("<h1>Connected</h1>"));
}

#[tokio::test]
#[ignore = "requires an unlocked native credential store for the synthetic grant"]
async fn oauth_roundtrip() {
    let temp = tempfile::tempdir().unwrap();
    let home = temp.path();
    let mut config = Server {
        url: Some("https://mock.example/mcp".into()),
        ..Default::default()
    };
    let (url, ticket) = begin(home, "demo", &config, Some("desktop"), manager().await)
        .await
        .unwrap();
    let parsed = Url::parse(&url).unwrap();
    let query = |key: &str| {
        parsed
            .query_pairs()
            .find(|(k, _)| k == key)
            .unwrap()
            .1
            .into_owned()
    };
    assert_eq!(query("code_challenge_method"), "S256");
    assert!(finish(home, "other", &config, &ticket).await.is_err());
    assert!(
        finish(home, "demo", &config, &ticket)
            .await
            .unwrap()
            .is_none()
    );
    let mut target = Url::parse(&query("redirect_uri")).unwrap();
    assert_eq!(target.host_str(), Some("127.0.0.1"));
    target
        .query_pairs_mut()
        .append_pair("state", &query("state"))
        .append_pair("code", "sample");
    reqwest::Client::builder()
        .no_proxy()
        .build()
        .unwrap()
        .get(target)
        .send()
        .await
        .unwrap();
    for _ in 0..50 {
        tokio::time::sleep(Duration::from_millis(20)).await;
        if let Some(id) = finish(home, "demo", &config, &ticket).await.unwrap() {
            config.credential = Some(id);
            break;
        }
    }
    assert!(finish(home, "demo", &config, &ticket).await.is_err());
    let vault = Vault::open(
        home,
        "demo",
        endpoint(&config).unwrap(),
        config.credential.as_ref().unwrap(),
    )
    .await
    .unwrap();
    let token = restore(vault, manager().await).await.unwrap().unwrap();
    assert_eq!(token, "Bearer second");
    assert!(token.is_sensitive());
    assert!(
        !serde_json::to_string(&config)
            .unwrap()
            .contains("synthetic")
    );
    clear(home, "demo", &config).await.unwrap();
    assert!(header(home, "demo", &config).await.is_err());
}
