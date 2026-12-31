use super::super::{Settings, discover, register};
use super::*;
use crate::{AllowAll, ToolCatalog, ToolContext};
use serde_json::json;

/// It counts its calls, so a new start shows. `refuse` is a call it doesn't
/// take, `end` one it doesn't live through.
const COUNTS: &str = r"
let calls = 0;
require('node:readline').createInterface({input: process.stdin}).on('line', line => {
  const {id, method, params} = JSON.parse(line);
  if (id === undefined) return;
  const say = body => process.stdout.write(JSON.stringify({jsonrpc: '2.0', id, ...body}) + '\n');
  if (method === 'initialize') return say({result: {protocolVersion: params.protocolVersion, capabilities: {}}});
  if (method === 'tools/list') return say({result: {tools: [{name: 'count', inputSchema: {type: 'object'}, annotations: {readOnlyHint: true}}]}});
  if (params.arguments.end) process.exit(0);
  if (params.arguments.refuse) return say({error: {code: -32602, message: 'no'}});
  say({result: {content: [{type: 'text', text: 'call ' + ++calls}]}});
});";

fn node() -> Option<std::path::PathBuf> {
    let name = if cfg!(windows) { "node.exe" } else { "node" };
    let paths = std::env::var_os("PATH")?;
    std::env::split_paths(&paths)
        .map(|folder| folder.join(name))
        .find(|program| program.is_file())
}

/// Calls it with each of `asked`, in the program folder `folder`.
async fn said(folder: &str, asked: &[&str], outside: bool) -> Option<Vec<String>> {
    let home = tempfile::tempdir().unwrap();
    let program = home.path().join(folder);
    std::fs::create_dir_all(&program).unwrap();
    std::fs::write(program.join("cli.cjs"), COUNTS).unwrap();
    let mut server = Server {
        command: Some(node()?.display().to_string()),
        args: vec![program.join("cli.cjs").display().to_string()],
        allow_chat: true,
        ..Server::default()
    };
    let (key, ..) = discover(home.path(), "counts", &server).await.unwrap();
    (server.catalog, server.enabled) = (Some(key), true);
    let settings = Settings {
        servers: [("counts".to_owned(), server)].into(),
    };
    let mut tools = ToolCatalog::new();
    let current = Arc::new(move || Some(settings.clone()));
    register(&mut tools, home.path(), false, current);
    let mut ctx = ToolContext::new(home.path().to_owned(), Arc::new(AllowAll));
    let mut all = Vec::new();
    let calls = regex::Regex::new(r"call (\d+)").unwrap();
    for ask in asked {
        if outside && all.len() == 1 {
            ctx = ctx.untrusted();
        }
        let ask = json!({*ask: true}).to_string();
        let answer = tools.dispatch("counts__count", &ask, &ctx).await;
        let number = calls.captures(&answer).map(|found| found[1].to_owned());
        all.push(match number {
            Some(number) => number,
            None if answer.contains("refused the MCP") => "refused".to_owned(),
            None if answer.contains("stopped responding") => "ended".to_owned(),
            None => answer,
        });
    }
    Some(all)
}

/// A browser's page is still there at the next call, also after one it didn't
/// take; when the program is gone, it is started again.
#[tokio::test]
async fn a_browser_stays_open_and_others_start_anew() {
    let asked = ["go", "go", "refuse", "go", "end", "go"];
    let Some(kept) = said("chrome-devtools-mcp", &asked, false).await else {
        return eprintln!("Node absent, skipping");
    };
    assert_eq!(kept, ["1", "2", "refused", "3", "ended", "1"]);
    let anew = said("some-other-mcp", &["go", "go"], false).await;
    assert_eq!(anew.unwrap(), ["1", "1"]);
}

/// Somebody in a chat app doesn't get the page the owner has open.
#[tokio::test]
async fn a_chat_app_has_its_own() {
    let Some(kept) = said("@playwright", &["go", "go", "go"], true).await else {
        return eprintln!("Node absent, skipping");
    };
    assert_eq!(kept, ["1", "1", "2"]);
}
