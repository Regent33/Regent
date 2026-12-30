//! Who may say yes to spending, whose key is used, and what a price reads as.

use super::cost::{Cost, clip_cost, image_cost, openai_picture};
use super::image_tool::ImageGenerationTool;
use super::rig::*;
use super::route::{Kind, fits_a_url, route};
use super::video_tool::VideoGenerationTool;
use super::{GenerationConfig, MediaChoice, Provider};
use crate::domain::contracts::{
    AllowAll, ApprovalHandler, DenyAll, ToolExecutor, VoiceScopedApprover,
};
use crate::domain::entities::ToolContext;
use regent_kernel::contracts::questionnaire::Answer;
use serde_json::{Value, json};
use std::sync::Arc;

#[tokio::test]
async fn no_fixed_answer_says_yes_to_spending() {
    let fixed: [&dyn ApprovalHandler; 3] = [&AllowAll, &DenyAll, &VoiceScopedApprover];
    for approver in fixed {
        let answer = approver.request_spend("video_generation", "x", "y").await;
        assert!(answer.denied());
        assert!(answer.feedback().unwrap().contains("costs money"));
    }
}

fn both(choice: &MediaChoice, fake: &Fake) -> [Box<dyn ToolExecutor>; 2] {
    let (image, video) = (setup(choice.clone(), fake), setup(choice.clone(), fake));
    [
        Box::new(ImageGenerationTool { setup: image }),
        Box::new(VideoGenerationTool { setup: video }),
    ]
}

/// Nothing is asked and nothing is sent: not the user, not the provider.
#[tokio::test]
async fn a_chat_platform_or_an_empty_choice_stops_before_anything_happens() {
    let fake = Fake::new(|_, line, _| panic!("unexpected {line}")).await;
    let person = Person::paying();
    let on = |model: &str| chosen(Provider::Higgsfield, model);
    for (choice, chat, expected) in [
        (on("maker/film"), true, "the owner's money"),
        (
            MediaChoice::default(),
            false,
            "hasn't chosen the provider and model",
        ),
        (on(" "), false, "the Higgsfield model"),
        (on("../files"), false, "isn't a model name"),
    ] {
        for tool in both(&choice, &fake) {
            let (_dir, ctx) = session(&person);
            let ctx = if chat { ctx.untrusted() } else { ctx };
            let made = call(tool.as_ref(), json!({"prompt": "x"}), &ctx).await;
            assert!(why(&made).contains(expected), "{made}");
        }
    }
    assert!(person.asked().is_empty());
    assert!(fake.seen().is_empty());
}

/// A scheduled job, a board worker: not even a price is looked up.
#[tokio::test]
async fn with_nobody_to_ask_nothing_is_sent() {
    let fake = Fake::new(|_, line, _| panic!("unexpected {line}")).await;
    for tool in both(&chosen(Provider::Higgsfield, "maker/film"), &fake) {
        let dir = tempfile::tempdir().unwrap();
        let ctx = ToolContext::new(dir.path().to_path_buf(), Arc::new(AllowAll));
        let made = call(tool.as_ref(), json!({"prompt": "x"}), &ctx).await;
        assert!(why(&made).contains("nobody can be asked"), "{made}");
    }
    assert!(fake.seen().is_empty());
}

/// Providers repeat a wrong key in their answer. Neither half of it is shown.
#[tokio::test]
async fn a_key_the_provider_repeats_is_not_shown() {
    for provider in [Provider::Higgsfield, Provider::OpenRouter, Provider::OpenAi] {
        let said = "wrong key id-12345678:hush-12345678, or hush-12345678";
        let refusal = json!({"error": {"message": said}});
        let fake = Fake::new(move |_, _, _| Reply::Json(401, refusal.clone())).await;
        let (_dir, ctx) = session(&Person::paying());
        let mut setup = setup(chosen(provider, "maker/film"), &fake);
        setup.env = |_| Some("id-12345678:hush-12345678".to_owned());
        let tool = ImageGenerationTool { setup };
        let made = call(&tool, json!({"prompt": "x"}), &ctx).await;
        assert!(why(&made).contains("wrong key [key]"), "{made}");
        assert!(!made.to_string().contains("12345678"), "{made}");
    }
}

#[tokio::test]
async fn which_kind_of_video_is_the_users_pick() {
    let pick = |id: &str| Answer::Selected {
        option_ids: vec![id.to_owned()],
    };
    let typed = Answer::Text {
        text: "neither, a gif".into(),
    };
    for (picks, expected, starts) in [
        (Some(pick("create")), "Regent Create", 0),
        (Some(typed), "neither, a gif", 0),
        (None, "didn't pick", 0),
        (Some(pick("ai")), "couldn't make it: no", 1),
    ] {
        let fake = Fake::new(|_, line, _| match line {
            "POST /estimate/maker/film" => priced("0.5"),
            "POST /maker/film" => Reply::Json(200, json!({"request_id": "r1"})),
            _ => Reply::Json(200, json!({"status": "failed", "error": "no"})),
        })
        .await;
        // Not `pays`: picking the clip, with its price, is the only yes.
        let person = Arc::new(Person {
            picks,
            ..Person::default()
        });
        let (_dir, ctx) = session(&person);
        let setup = setup(chosen(Provider::Higgsfield, "maker/film"), &fake);
        let tool = VideoGenerationTool { setup };
        let args = json!({"prompt": "a promo", "ask_which": true});
        let made = call(&tool, args, &ctx).await;
        assert!(made.to_string().contains(expected), "{made}");
        let asked = person.asked();
        assert_eq!(asked.len(), 1, "one card, not two");
        assert!(asked[0].contains("maker/film on Higgsfield: 5-second video, costs about $0.50"));
        // A call reads out the question and the names of the options, no more.
        assert!(asked[0].contains("AI video or Regent Create?"));
        assert!(asked[0].contains("AI video, costs about $0.50"));
        let mut paid = fake.lines();
        paid.retain(|line| line == "POST /maker/film");
        assert_eq!(paid.len(), starts);
    }
}

#[test]
fn a_key_only_goes_to_the_host_it_is_for() {
    let has = |names: &'static [&'static str]| {
        move |name: &str| names.contains(&name).then(|| name.to_owned())
    };
    let go = |choice: &MediaChoice, names| {
        route(Kind::Image, (None, None), choice, has(names)).map(|to| (to.base, to.key))
    };
    let at = |base: &str, key: &str| Ok((base.to_owned(), key.to_owned()));
    let openai = chosen(Provider::OpenAi, "m");
    let to = go(&openai, &["REGENT_IMAGE_API_KEY", "OPENAI_API_KEY"]);
    assert_eq!(to, at("https://api.openai.com/v1", "OPENAI_API_KEY"));
    let none = go(&openai, &["REGENT_IMAGE_API_KEY", "OPENROUTER_API_KEY"]);
    assert!(none.unwrap_err().contains("set OPENAI_API_KEY"));

    let mut own = chosen(Provider::Custom, "m");
    assert!(go(&own, &[]).unwrap_err().contains("no address"));
    own.base_url = "http://127.0.0.1:7860/v1/".into();
    assert_eq!(
        go(&own, &["OPENAI_API_KEY"]),
        at("http://127.0.0.1:7860/v1", "")
    );

    // Naming another provider never borrows the saved one's model.
    let named = route(Kind::Image, (Some("openrouter"), None), &openai, has(&[]));
    assert!(named.err().unwrap().contains("the OpenRouter model"));
    let sora = (Some("openai"), Some("sora-2"));
    let closed = route(Kind::Video, sora, &openai, has(&[]));
    assert!(closed.err().unwrap().contains("closed its video service"));
    assert!(fits_a_url("google/veo-3.1:fast", "/._:-"));
    for bad in ["", "/x", "a/../b", "a//b", "a?b", "a b", "a#b", "a%2e"] {
        assert!(!fits_a_url(bad, "/._:-"), "{bad}");
    }
}

/// The names OpenRouter's public list used on 2026-12-22.
#[test]
fn a_price_is_for_the_clip_asked_for_or_unknown() {
    let cases: [(Value, Option<&str>, &str); 9] = [
        (
            json!({"duration_seconds_720p": "0.14", "duration_seconds_4k": "0.51"}),
            Some("720p"),
            "costs about $1.40",
        ),
        (
            json!({"duration_seconds": "0.1", "duration_seconds_4k": "0.5"}),
            Some("720p"),
            "costs about $1.00",
        ),
        (
            json!({"duration_seconds_with_audio": "0.4", "duration_seconds_without_audio": "0.2"}),
            None,
            "costs up to about $4.00",
        ),
        (
            json!({"cents_per_second_output_low_2k": "26", "cents_per_second_output_high_2k": "28"}),
            Some("2K"),
            "costs up to about $2.80",
        ),
        (
            json!({"cents_per_video_output_second_768p": "2"}),
            None,
            "costs about $0.20",
        ),
        (
            json!({"video_input_seconds": "0.9", "video_output_seconds_720p": "0.08"}),
            Some("720p"),
            "costs about $0.80",
        ),
        (
            json!({"cents_per_second_output": "1", "minimum_cents_per_generation": "50"}),
            None,
            "costs about $0.50",
        ),
        (
            json!({"video_tokens": "0.0000117"}),
            None,
            "cost unknown (this model is charged by token)",
        ),
        (
            json!({}),
            None,
            "cost unknown (the provider publishes no price)",
        ),
    ];
    for (skus, size, expected) in cases {
        assert_eq!(clip_cost(&skus, 10, size).to_string(), expected, "{skus}");
    }
    let square = openai_picture("gpt-image-2", Some("1024x1024"));
    assert_eq!(square, Cost::UpTo(0.211));
    let new = openai_picture("gpt-image-2.6-flare", Some("1024x1024"));
    assert_eq!(new.to_string(), "cost unknown (OpenAI charges by token)");
    let line = |unit: &str, usd: f64| json!({"pricing": [{"billable": "output_image", "unit": unit, "cost_usd": usd}]});
    let two = json!([line("image", 0.04), line("image", 0.05)]);
    assert_eq!(image_cost(&two), Cost::UpTo(0.05));
    let mixed = json!([line("image", 0.04), line("token", 0.00003)]);
    assert!(image_cost(&mixed).to_string().contains("by token"));
}

#[test]
fn the_settings_read_as_plain_words() {
    let read = |v: Value| serde_json::from_value::<GenerationConfig>(v);
    let film = read(json!({"video": {"provider": "higgsfield", "model": "maker/film"}})).unwrap();
    assert_eq!(film.video, chosen(Provider::Higgsfield, "maker/film"));
    assert_eq!(film.image.provider, Provider::Unset);
    assert!(!film.is_unset());
    assert!(read(json!({"video": {"provider": "sora"}})).is_err());
    let cleared = read(json!({"image": {"provider": "", "model": ""}})).unwrap();
    assert!(cleared.is_unset());
}
