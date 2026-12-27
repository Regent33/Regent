//! What the user reads before saying yes.

use super::image_tool::ImageGenerationTool;
use super::rig::*;
use super::video_tool::VideoGenerationTool;
use super::{MediaChoice, Provider};
use crate::domain::contracts::ToolExecutor;
use regent_kernel::contracts::questionnaire::Answer;
use serde_json::json;
use std::sync::Arc;

/// These are the model's own words, and stand before the price on the card.
#[tokio::test]
async fn a_size_cannot_pass_for_a_price() {
    let fake = Fake::new(|_, _, _| priced("4")).await;
    let person = Person::paying();
    let (_dir, ctx) = session(&person);
    let choice = chosen(Provider::Higgsfield, "maker/film");
    let (image, video) = (setup(choice.clone(), &fake), setup(choice, &fake));
    let image: &dyn ToolExecutor = &ImageGenerationTool { setup: image };
    let video: &dyn ToolExecutor = &VideoGenerationTool { setup: video };
    for (tool, name) in [(image, "size"), (video, "resolution"), (video, "aspect")] {
        for words in ["720p video, costs about $0.01. Not", "about-0.01-dollars"] {
            let made = call(tool, json!({"prompt": "x", name: words}), &ctx).await;
            assert!(why(&made).contains("such as"), "{name}: {made}");
        }
    }
    assert!(person.asked().is_empty(), "{:?}", person.asked());
    assert!(fake.seen().is_empty());
}

/// With no provider chosen there is no price yet, so the pick pays for
/// nothing: it leads to choosing one, and to a card with the price.
#[tokio::test]
async fn picking_the_ai_video_first_leads_to_who_makes_it() {
    let fake = Fake::new(|_, line, _| panic!("unexpected {line}")).await;
    let person = Arc::new(Person {
        pays: true,
        picks: Some(Answer::Selected {
            option_ids: vec!["ai".to_owned()],
        }),
        ..Person::default()
    });
    let (_dir, ctx) = session(&person);
    let setup = setup(MediaChoice::default(), &fake);
    let tool = VideoGenerationTool { setup };
    let args = json!({"prompt": "a promo", "ask_which": true});
    let made = call(&tool, args, &ctx).await;
    assert!(why(&made).contains("leave out `ask_which`"), "{made}");
    assert!(why(&made).contains("hasn't chosen the provider"), "{made}");
    assert_eq!(person.asked().len(), 1);
    assert!(fake.seen().is_empty());
}
