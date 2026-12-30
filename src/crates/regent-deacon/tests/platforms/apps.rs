//! The messaging apps as they really write: each one's body, and the signature
//! its own documentation asks for, made with a key that opens nothing.

pub mod google;
mod keys;
mod signed;
mod wechat;

pub use keys::KEYS;
use serde_json::json;
pub use signed::AGO;
use signed::{base64, form, hmac1, hmac256, moment, now};
use std::sync::atomic::{AtomicU64, Ordering};
pub use wechat::{SEALED_NUMBER, wecom_query};
use wechat::{wechat, wecom};

/// A request as a platform sends it.
#[derive(Default)]
pub struct Sent {
    pub query: String,
    pub headers: Vec<(&'static str, String)>,
    pub body: String,
}

pub struct App {
    pub name: &'static str,
    /// What its requests are signed with.
    pub key: &'static str,
    /// Somebody writes these words, signed with this key.
    pub writes: fn(&str, &str) -> Sent,
    pub chat: &'static str,
    /// Where an answer goes, and how Regent shows who he is.
    pub to: &'static str,
    pub auth: &'static str,
    pub longest: usize,
}

const fn app(
    (name, key): (&'static str, &'static str),
    writes: fn(&str, &str) -> Sent,
    (chat, to, auth): (&'static str, &'static str, &'static str),
    longest: usize,
) -> App {
    App {
        name,
        key,
        writes,
        chat,
        to,
        auth,
        longest,
    }
}

/// The apps Regent answers with a request of his own.
#[rustfmt::skip]
pub const APPS: &[App] = &[
    app(("slack", "made-up-slack"), slack, ("D1", "slack.com/api/chat.postMessage", "Bearer made-up-slack-bot"), 4096),
    app(("whatsapp", "made-up-whatsapp"), whatsapp, ("15550001", "graph.facebook.com/v21.0/555/messages", "Bearer made-up-whatsapp-bot"), 4096),
    app(("messenger", "made-up-messenger"), messenger, ("PS1", "graph.facebook.com/v21.0/me/messages", "Bearer made-up-messenger-bot"), 2000),
    app(("line", "made-up-line"), line, ("U1", "api.line.me/v2/bot/message/push", "Bearer made-up-line-bot"), 5000),
    app(("mattermost", "made-up-mattermost"), mattermost, ("CH1", "chat.example/api/v4/posts", "Bearer made-up-mattermost-bot"), 16_000),
    app(("twilio_sms", "made-up-twilio"), twilio_sms, ("+15550001", "api.twilio.com/2010-04-01/Accounts/AC1/Messages.json", "Basic AC1:made-up-twilio"), 1600),
    app(("feishu", "made-up-feishu"), feishu, ("oc_1", "open.feishu.cn/open-apis/im/v1/messages?receive_id_type=chat_id", "Bearer made-up-feishu-bot"), 10_000),
    app(("wechat", "made-up-wechat"), wechat, ("openid1", "api.weixin.qq.com/cgi-bin/message/custom/send?access_token=made-up-wechat-bot", ""), 680),
    app(("wecom", "made-up-wecom"), wecom, ("w1", "qyapi.weixin.qq.com/cgi-bin/message/send?access_token=made-up-wecom-bot", ""), 680),
    app(("email", "made-up-email"), email, ("ana@example.com", "api.mailgun.net/v3/mg.example/messages", "Basic api:made-up-email-bot"), 500_000),
    app(("jira", "made-up-jira"), jira, ("KEY-1", "jira.example/rest/api/3/issue/KEY-1/comment", "Basic regent@example.com:made-up-jira-bot"), 30_000),
    app(("azure_devops", "hook:made-up-azure"), azure_devops, ("42", "dev.example/org/_apis/wit/workItems/42/comments?api-version=7.0-preview.3", "Basic :made-up-azure-bot"), 100_000),
    app(("trello", "made-up-trello"), trello, ("card1", "api.trello.com/1/cards/card1/actions/comments", ""), 16_000),
];

/// Those that take one answer, in the reply to their own request.
pub const ONE_ANSWER: &[App] = &[
    app(
        ("teams", "bWFkZS11cC10ZWFtcw=="),
        teams,
        ("19:a", "", ""),
        0,
    ),
    app(
        ("google_chat", "1234567890"),
        google::chat,
        ("spaces/1", "", ""),
        0,
    ),
    app(
        ("twilio_voice", "made-up-twilio"),
        twilio_voice,
        ("CA1", "", ""),
        0,
    ),
];

/// Platforms number their messages; a repeat has the number of the first.
fn number() -> String {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    format!("m{}", NEXT.fetch_add(1, Ordering::Relaxed))
}

fn sent(headers: Vec<(&'static str, String)>, body: String) -> Sent {
    Sent {
        query: String::new(),
        headers,
        body,
    }
}

fn slack(words: &str, key: &str) -> Sent {
    let body = json!({"type": "event_callback", "authorizations": [{"user_id": "UREGENT"}],
        "event": {"type": "message", "channel_type": "im", "channel": "D1", "user": "U1",
            "text": words, "ts": number()}})
    .to_string();
    slack_signed(body, key)
}

pub fn slack_signed(body: String, key: &str) -> Sent {
    let sum = hmac256(key.as_bytes(), &format!("v0:{}:{body}", now()));
    let signed = ("x-slack-signature", format!("v0={}", hex::encode(sum)));
    sent(vec![signed, ("x-slack-request-timestamp", now())], body)
}

fn meta(body: String, key: &str) -> Sent {
    let sum = hex::encode(hmac256(key.as_bytes(), &body));
    sent(vec![("x-hub-signature-256", format!("sha256={sum}"))], body)
}

fn whatsapp(words: &str, key: &str) -> Sent {
    let message = json!({"from": "15550001", "id": number(), "timestamp": now(), "type": "text", "text": {"body": words}});
    let change = json!({"field": "messages", "value": {"messages": [message]}});
    meta(json!({"entry": [{"changes": [change]}]}).to_string(), key)
}

fn messenger(words: &str, key: &str) -> Sent {
    let message = json!({"sender": {"id": "PS1"}, "timestamp": moment().timestamp_millis(),
        "message": {"mid": number(), "text": words}});
    let body = json!({"object": "page", "entry": [{"messaging": [message]}]});
    meta(body.to_string(), key)
}

fn line(words: &str, key: &str) -> Sent {
    let body = json!({"events": [{"type": "message", "timestamp": moment().timestamp_millis(),
        "source": {"type": "user", "userId": "U1"},
        "message": {"type": "text", "id": number(), "text": words}}]})
    .to_string();
    let sum = base64(hmac256(key.as_bytes(), &body));
    sent(vec![("x-line-signature", sum)], body)
}

fn mattermost(words: &str, key: &str) -> Sent {
    let body = json!({"token": key, "post_id": number(), "channel_id": "CH1", "user_id": "u1",
        "text": words});
    sent(vec![], body.to_string())
}

/// Twilio signs the address and every field, sorted by name.
fn twilio(to: &str, mut fields: Vec<(&str, &str)>, key: &str) -> Sent {
    fields.sort_unstable();
    let all: String = fields.iter().map(|(k, v)| format!("{k}{v}")).collect();
    let address = format!("https://regent.example/webhook/{to}{all}");
    let sum = hmac1(key.as_bytes(), &address);
    Sent {
        query: to.find('?').map_or("", |at| &to[at..]).to_owned(),
        headers: vec![("x-twilio-signature", base64(sum))],
        body: form(&fields),
    }
}

fn twilio_sms(words: &str, key: &str) -> Sent {
    let id = number();
    let mut fields = vec![("From", "+15550001"), ("Body", words), ("To", "+15550009")];
    fields.push(("MessageSid", &id));
    twilio("twilio_sms", fields, key)
}

fn twilio_voice(words: &str, key: &str) -> Sent {
    let mut fields = vec![("CallSid", "CA1"), ("From", "+15550001")];
    if words.is_empty() {
        return twilio("twilio_voice", fields, key);
    }
    // What somebody says goes where Regent's last answer sent it.
    fields.push(("SpeechResult", words));
    let to = format!("twilio_voice?asked={}", moment().timestamp_millis());
    twilio(&to, fields, key)
}

fn feishu(words: &str, key: &str) -> Sent {
    let message = json!({"message_id": number(), "chat_id": "oc_1", "message_type": "text",
        "content": json!({"text": words}).to_string()});
    let body = json!({"schema": "2.0",
        "header": {"token": key, "event_type": "im.message.receive_v1"},
        "event": {"sender": {"sender_id": {"open_id": "ou_1"}}, "message": message}});
    sent(vec![], body.to_string())
}

fn email(words: &str, key: &str) -> Sent {
    let (time, token, from) = (now(), number(), "ana@example.com");
    let sum = hex::encode(hmac256(key.as_bytes(), &format!("{time}{token}")));
    let proof = [
        ("timestamp", &*time),
        ("token", &token),
        ("signature", &sum),
    ];
    let mail = [("sender", from), ("subject", "Hi"), ("body-plain", words)];
    sent(vec![], form(&[&proof[..], &mail].concat()))
}

fn jira(words: &str, key: &str) -> Sent {
    let body = json!({"webhookEvent": "comment_created", "timestamp": moment().timestamp_millis(),
        "issue": {"key": "KEY-1"}, "user": {"accountId": "a1"},
        "comment": {"id": number(), "body": words}})
    .to_string();
    let sum = hex::encode(hmac256(key.as_bytes(), &body));
    sent(vec![("x-hub-signature", format!("sha256={sum}"))], body)
}

fn azure_devops(words: &str, key: &str) -> Sent {
    let body = json!({"id": number(), "eventType": "workitem.commented",
        "message": {"text": "Bug 42 commented on"},
        "resource": {"id": 42, "fields": {"System.History": format!("<div>{words}</div>")}}});
    let who = ("authorization", format!("Basic {}", base64(key)));
    sent(vec![who], body.to_string())
}

fn trello(words: &str, key: &str) -> Sent {
    let body = json!({"action": {"id": number(), "date": moment().to_rfc3339(),
        "type": "commentCard", "memberCreator": {"id": "ana"},
        "data": {"text": words, "card": {"id": "card1"}}}})
    .to_string();
    let signed = format!("{body}https://regent.example/webhook/trello");
    let sum = base64(hmac1(key.as_bytes(), &signed));
    sent(vec![("x-trello-webhook", sum)], body)
}

fn teams(words: &str, key: &str) -> Sent {
    let body = json!({"type": "message", "id": number(), "timestamp": moment().to_rfc3339(),
        "text": format!("<at>Regent</at> {words}"),
        "from": {"id": "29:u1"}, "conversation": {"id": "19:a"}})
    .to_string();
    let sum = base64(hmac256(&signed::unbase64(key), &body));
    sent(vec![("authorization", format!("HMAC {sum}"))], body)
}
