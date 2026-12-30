//! The few words of the page after a sign-in, in Regent's nine languages.

use super::page::Outcome;

/// The titles are set in Chorus, which draws "é" as "e": in the languages it
/// is used for they have words without accents.
///
/// Signed in; the plan can be used. Connected; the service `{name}` can be used. Not
/// signed in; where to look.
type Words = [(&'static str, &'static str); 3];

pub(super) const WORDS: [(&str, Words); 9] = [
    (
        "en",
        [
            (
                "Signed in",
                "Regent can use your ChatGPT plan now. You can close this page.",
            ),
            (
                "Connected",
                "Regent can use {name} now. You can close this page.",
            ),
            (
                "Not signed in",
                "Go back to Regent. It says there what went wrong.",
            ),
        ],
    ),
    (
        "fil",
        [
            (
                "Naka-sign in ka na",
                "Magagamit na ni Regent ang ChatGPT plan mo. Puwede mo nang isara ang page na ito.",
            ),
            (
                "Nakakonekta na",
                "Magagamit na ni Regent ang {name}. Puwede mo nang isara ang page na ito.",
            ),
            (
                "Hindi naka-sign in",
                "Bumalik sa Regent. Nakasulat doon kung ano ang nangyari.",
            ),
        ],
    ),
    (
        "es",
        [
            (
                "Todo listo",
                "Regent ya puede usar tu plan de ChatGPT. Puedes cerrar esta página.",
            ),
            (
                "Conectado",
                "Regent ya puede usar {name}. Puedes cerrar esta página.",
            ),
            (
                "No has entrado",
                "Vuelve a Regent. Allí se explica qué ha fallado.",
            ),
        ],
    ),
    (
        "zh-Hant",
        [
            (
                "已登入",
                "Regent 現在可以使用你的 ChatGPT 方案。你可以關閉此頁面。",
            ),
            ("已連接", "Regent 現在可以使用 {name}。你可以關閉此頁面。"),
            ("未登入", "請回到 Regent，那裡會說明問題所在。"),
        ],
    ),
    (
        "zh",
        [
            (
                "已登录",
                "Regent 现在可以使用你的 ChatGPT 套餐。你可以关闭此页面。",
            ),
            ("已连接", "Regent 现在可以使用 {name}。你可以关闭此页面。"),
            ("未登录", "请回到 Regent，那里会说明问题所在。"),
        ],
    ),
    (
        "ja",
        [
            (
                "サインイン完了",
                "Regent で ChatGPT のプランを使えるようになりました。このページは閉じてかまいません。",
            ),
            (
                "接続完了",
                "Regent で {name} を使えるようになりました。このページは閉じてかまいません。",
            ),
            (
                "サインイン失敗",
                "Regent に戻ってください。原因はそちらに表示されています。",
            ),
        ],
    ),
    (
        "de",
        [
            (
                "Angemeldet",
                "Regent kann jetzt deinen ChatGPT-Plan nutzen. Du kannst diese Seite schließen.",
            ),
            (
                "Verbunden",
                "Regent kann {name} jetzt nutzen. Du kannst diese Seite schließen.",
            ),
            (
                "Nicht angemeldet",
                "Geh zurück zu Regent. Dort steht, woran es lag.",
            ),
        ],
    ),
    (
        "fr",
        [
            (
                "C'est fait",
                "Regent peut maintenant utiliser ton forfait ChatGPT. Tu peux fermer cette page.",
            ),
            (
                "C'est bon",
                "Regent peut maintenant utiliser {name}. Tu peux fermer cette page.",
            ),
            (
                "Pas de connexion",
                "Retourne dans Regent. Tu y trouveras ce qui n'a pas marché.",
            ),
        ],
    ),
    (
        "ru",
        [
            (
                "Вход выполнен",
                "Теперь Regent может использовать ваш план ChatGPT. Эту страницу можно закрыть.",
            ),
            (
                "Подключено",
                "Теперь Regent может использовать {name}. Эту страницу можно закрыть.",
            ),
            (
                "Вход не выполнен",
                "Вернитесь в Regent. Там написано, что пошло не так.",
            ),
        ],
    ),
];

/// The first of the browser's languages that Regent speaks, else English, and
/// the title and the sentence in it.
pub(super) fn words(asked: &str, outcome: &Outcome) -> (&'static str, &'static str, &'static str) {
    let speaks = |tag: &str| {
        let tag = tag.split(';').next()?.trim().to_ascii_lowercase();
        let tag = match tag.as_str() {
            "tl" => "fil",
            "zh-tw" | "zh-hk" | "zh-mo" => "zh-hant",
            other => other,
        };
        WORDS.iter().find(|(lang, _)| {
            let rest = tag.strip_prefix(&lang.to_ascii_lowercase());
            rest.is_some_and(|rest| rest.is_empty() || rest.starts_with('-'))
        })
    };
    let (lang, words) = asked.split(',').find_map(speaks).unwrap_or(&WORDS[0]);
    let (title, text) = words[match outcome {
        Outcome::Plan => 0,
        Outcome::Service(_) => 1,
        Outcome::Failed => 2,
    }];
    (lang, title, text)
}
