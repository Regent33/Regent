//! The public package stores. A command in the sandbox reaches only addresses
//! the owner allowed, and until 2027-01-01 `npm install` stood still until they
//! did that by hand, in Auto mode too.

use super::{SandboxHost, SandboxedBackend, lock};
use crate::domain::entities::ToolContext;
use std::sync::atomic::Ordering;

/// Where packages come from, and nothing a stranger writes a page on.
const STORES: &[&str] = &[
    "registry.npmjs.org",
    "registry.yarnpkg.com",
    "npm.jsr.io",
    "pypi.org",
    "files.pythonhosted.org",
    "index.crates.io",
    "static.crates.io",
    "proxy.golang.org",
    "sum.golang.org",
    "rubygems.org",
    "index.rubygems.org",
    "repo.maven.apache.org",
    "repo1.maven.org",
    "plugins.gradle.org",
    "services.gradle.org",
    "api.nuget.org",
    "repo.packagist.org",
    "pub.dev",
    "cdn.playwright.dev",
];

impl SandboxHost {
    /// Until Regent is closed or the settings are saved.
    fn let_fetch(&self, stores: Vec<String>) {
        let mut state = lock(&self.state);
        state.policy.allow_domains.extend(stores);
        state.proxy = None;
        state.generation += 1;
    }
}

impl SandboxedBackend {
    /// Opens the stores among the addresses a failed command was `refused`, if
    /// the owner lets it: then it is worth another try. After something from
    /// outside was read that takes a person, as every program does then.
    pub(super) async fn may_fetch(
        &self,
        refused: &[String],
        command: &str,
        ctx: &ToolContext,
    ) -> bool {
        let known = |host: &&String| STORES.contains(&host.as_str());
        let mut stores: Vec<String> = refused.iter().filter(known).cloned().collect();
        stores.sort();
        stores.dedup();
        if stores.is_empty() || ctx.is_untrusted() || self.no_stores.load(Ordering::Acquire) {
            return false;
        }
        let why = format!(
            "It needs packages from {}. Your yes lets commands in the sandbox download from there \
             until Regent is closed.",
            stores.join(" and ")
        );
        let answer = match ctx.outside().source() {
            Some(_) => ctx.ask_person("terminal", command, &why).await,
            None => ctx.approval.request("terminal", command, &why).await,
        };
        if answer.denied() {
            self.no_stores.store(true, Ordering::Release);
            return false;
        }
        self.host.let_fetch(stores);
        true
    }
}
