//! The messaging apps, answered by the same engine as the App and the terminal:
//! a chat in Telegram or Slack is one of its sessions, so it has the same model,
//! keys, tools, memory and limits. The gateway used to build agents of its own
//! and fell behind the engine again and again.
//!
//! Telegram and Discord are asked for messages, which works from any computer.
//! The other apps send theirs to a web address (`/webhook/<app>`).

mod chats;
mod delivery;
mod schedule;
mod speech;

use crate::application::http_serve::{chat_service, listen, outside_routes, rest_routes};
use crate::application::session_manager::SessionManager;
use crate::domain::config::DeaconConfig;
use crate::infra::gateway_process::{Claim, State, Trouble};
use axum::Router;
use chats::Chats;
use delivery::Delivery;
use regent_cron::JobRepository;
use regent_gateway::{
    ApprovalRouter, AuthPolicy, DiscordGateway, GatewayError, GatewayRunner, PlatformAdapter,
    RateLimiter, TelegramAdapter, Watch,
};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use tokio::task::JoinSet;

/// How often the web address is asked for again while the App has it.
const PORT_EVERY: Duration = Duration::from_secs(15);

pub struct Setup {
    pub sessions: Arc<SessionManager>,
    pub config: DeaconConfig,
    pub home: PathBuf,
    pub jobs: Arc<dyn JobRepository>,
    /// Where the gateway says how it is doing.
    pub claim: Arc<Claim>,
}

fn var(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|v| !v.trim().is_empty())
}

/// Answers in every messaging app that is set up, until none is left to answer
/// in. What is returned is why.
pub async fn serve(setup: Setup) -> Trouble {
    let Setup {
        sessions,
        config,
        home,
        jobs,
        claim,
    } = setup;
    let auth = Arc::new(AuthPolicy::stored(&home));
    let service = chat_service(&sessions);
    let (routes, web) = outside_routes(&service, &auth, &home);
    let mut trouble = Trouble::new("nothing_set_up", None, "");

    let mut bots: Vec<Arc<dyn PlatformAdapter>> = Vec::new();
    if let Ok(token) = std::env::var("REGENT_TELEGRAM_TOKEN")
        && !token.trim().is_empty()
    {
        match telegram(token, &auth, &home, &config, &claim).await {
            Ok(bot) => bots.push(bot),
            Err(why) => trouble = why,
        }
    }
    if let Ok(token) = std::env::var("REGENT_DISCORD_TOKEN")
        && !token.trim().is_empty()
    {
        let discord = DiscordGateway::new(token, Some(watch(&claim, "discord")));
        bots.push(Arc::new(discord.with_auth(Arc::clone(&auth), home.clone())));
    }
    if bots.is_empty() && web.is_empty() {
        return trouble;
    }

    let approvals = Arc::new(ApprovalRouter::new());
    let delivery = Delivery::new(&bots, Arc::clone(&approvals), Arc::clone(&jobs));
    sessions.set_platform_delivery(Arc::new(delivery));
    let handler = Arc::new(Chats::new(Arc::clone(&service)));
    let rate = Arc::new(RateLimiter::from_env());

    let mut running = JoinSet::new();
    let mut apps = web.clone();
    for bot in bots {
        let app = bot.platform().to_owned();
        if app == "telegram" {
            schedule::spawn(&jobs, &handler, &bot, &auth, sessions.jobs());
        }
        let runner = GatewayRunner::new(
            bot,
            Arc::clone(&handler) as _,
            Arc::clone(&auth),
            Arc::clone(&rate),
            Arc::clone(&approvals),
        );
        if !apps.contains(&app) {
            apps.push(app.clone());
        }
        running.spawn(async move { (app, runner.run().await) });
    }
    claim.tell(|report| {
        report.state = State::Running;
        report.address = (!web.is_empty()).then(|| format!("http://{}", config.http.bind));
        report.apps = apps;
        if trouble.code != "nothing_set_up" {
            report.trouble = Some(trouble.clone());
        }
    });
    if !web.is_empty() {
        let routes = match config
            .http
            .enabled
            .then(|| rest_routes(&service, &config.http))
        {
            Some(Ok(rest)) => rest.merge(routes),
            _ => routes,
        };
        let shared = config.http.enabled;
        running.spawn(hold_address(
            config.http.bind.clone(),
            routes,
            shared,
            Arc::clone(&claim),
        ));
    }
    // An app that is lost for good leaves the others alone.
    while let Some(ended) = running.join_next().await {
        let Ok((app, Err(error))) = ended else {
            continue;
        };
        tracing::warn!(app, %error, "no longer answering there");
        trouble = trouble_of(&app, &error);
        claim.tell(|report| {
            report.apps.retain(|name| *name != app);
            report.trouble = Some(trouble.clone());
        });
    }
    trouble
}

async fn telegram(
    token: String,
    auth: &Arc<AuthPolicy>,
    home: &std::path::Path,
    config: &DeaconConfig,
    claim: &Arc<Claim>,
) -> Result<Arc<dyn PlatformAdapter>, Trouble> {
    let mut bot = TelegramAdapter::new(token)
        .with_auth(Arc::clone(auth), home.to_owned())
        .with_watch(watch(claim, "telegram"));
    if let Some(server) = var("REGENT_TELEGRAM_API_URL") {
        bot = bot.with_server(&server);
    }
    if let Some((asr, tts)) = speech::of(config) {
        bot = bot.with_speech(asr, tts);
    }
    match bot.hello().await {
        Ok(name) => tracing::info!(name, "answering in Telegram"),
        // Not now is not never: the network may be back in a minute.
        Err(error) if !matches!(error, GatewayError::Refused(_)) => {
            watch(claim, "telegram")(Some(&error));
        }
        Err(error) => return Err(trouble_of("telegram", &error)),
    }
    Ok(Arc::new(bot))
}

/// Keeps what the gateway says about itself true: trouble with `app` when there
/// is some, and none any more once it is over.
fn watch(claim: &Arc<Claim>, app: &'static str) -> Watch {
    let claim = Arc::clone(claim);
    Arc::new(move |error| {
        claim.tell(|report| match error {
            Some(error) => report.trouble = Some(trouble_of(app, error)),
            None => drop(report.trouble.take_if(|t| t.app.as_deref() == Some(app))),
        });
    })
}

fn trouble_of(app: &str, error: &GatewayError) -> Trouble {
    // Its own words where it refused: the App and the terminal say the rest.
    let said = match error {
        GatewayError::Refused(said) => said.clone(),
        other => other.to_string(),
    };
    let code = match error {
        GatewayError::Refused(_) => "refused",
        // Telegram hands each message to one program only.
        _ if said.contains("(409)") => "busy",
        _ => "offline",
    };
    Trouble::new(code, Some(app), said)
}

/// Has the web address for as long as the gateway lives. The App may have it
/// (`http.enabled`): then it answers there, and the gateway takes over when it
/// closes. Anybody else there is trouble (`shared` is false).
async fn hold_address(
    bind: String,
    routes: Router,
    shared: bool,
    claim: Arc<Claim>,
) -> (String, Result<(), GatewayError>) {
    let taken = |t: &Trouble| t.code == "address";
    while let Err(error) = listen(&bind, routes.clone()).await {
        tracing::debug!(%error, bind, "the web address is taken; asking again");
        if !shared {
            claim.tell(|report| {
                let why = || Trouble::new("address", None, bind.clone());
                report.trouble.get_or_insert_with(why);
            });
        }
        tokio::time::sleep(PORT_EVERY).await;
    }
    claim.tell(|report| drop(report.trouble.take_if(|t| taken(t))));
    std::future::pending().await
}

#[cfg(test)]
#[path = "../tests/chat_apps.rs"]
mod tests;
