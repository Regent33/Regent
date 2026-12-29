//! SPL tool tiering: `defer` folds unpinned tools into the `load_tools`
//! index line; `load_tools` promotes them back. Split from `catalog.rs`
//! (file-size rule).

use super::*;

impl ToolCatalog {
    /// Replaces a tool's executor with a decorated one built from the
    /// original (definition untouched — the model sees no difference). The
    /// seam for per-surface decoration, e.g. the coding harness appending
    /// edit-time diagnostics to file-edit results. Returns false for unknown
    /// names (no-op).
    pub fn wrap_executor(
        &mut self,
        name: &str,
        wrap: impl FnOnce(Arc<dyn ToolExecutor>) -> Arc<dyn ToolExecutor>,
    ) -> bool {
        match self.tools.get_mut(name) {
            Some(entry) => {
                entry.executor = wrap(Arc::clone(&entry.executor));
                true
            }
            None => false,
        }
    }

    /// Removes tools by name (per-surface disable). Returns how many were
    /// removed; unknown names are ignored.
    pub fn disable(&mut self, names: &[String]) -> usize {
        let before = self.tools.len();
        self.tools
            .retain(|name, _| !names.iter().any(|n| n == name));
        before - self.tools.len()
    }

    /// Keeps only tools whose name is in `allowed` (a named agent's tool
    /// allow-list). Unknown names in `allowed` are ignored; an empty list keeps
    /// nothing. Returns how many were removed.
    ///
    /// Survivors are un-deferred: an allow-list is an explicit "these must
    /// work", and a restricted catalog rarely keeps `load_tools` — a tool
    /// left deferred here would be invisible AND unloadable, a silent
    /// capability hole (bit the CodePlan phase when a pinned-list override
    /// let auto-tiering defer a read-only tool).
    pub fn restrict_to(&mut self, allowed: &[String]) -> usize {
        let before = self.tools.len();
        self.tools
            .retain(|name, _| allowed.iter().any(|a| a == name));
        self.deferred.retain(|n| !self.tools.contains_key(n));
        before - self.tools.len()
    }

    /// Marks registered tools as deferred (schemas withheld until loaded) and
    /// registers the `load_tools` loader, whose description carries a one-line
    /// index of what's loadable. Unknown names are ignored. No-op for an
    /// empty effective list — no loader, zero prompt cost.
    pub fn defer(&mut self, names: &[String]) -> Result<usize, RegentError> {
        let mut known: Vec<String> = names
            .iter()
            .filter(|n| self.tools.contains_key(*n) && *n != "load_tools")
            .cloned()
            .collect();
        // Discovered connectors are always deferred, even on a new profile
        // with no explicit deferred list. Make one loader for all of them.
        for (name, entry) in &self.tools {
            if name.contains("__")
                && entry.definition.toolset.starts_with("mcp-")
                && !known.contains(name)
            {
                known.push(name.clone());
            }
        }
        if known.is_empty() {
            return Ok(0);
        }
        // Its own set from here on: a clone of a catalog that puts tools aside
        // for itself doesn't show what another one loaded.
        if self.deferred.is_empty() {
            self.activated = Arc::default();
        }
        self.deferred.extend(known.iter().cloned());
        // Repeating a truncated sentence per tool crowded out the schemas
        // of the pinned tools. The full descriptions are returned on load.
        let on = known.iter().filter(|name| !self.switches.is_off(name));
        let index = on.map(String::as_str).collect::<Vec<_>>().join(", ");
        // "Do I have mail?" ended in "I can't see that": no name here says it.
        let services = match known.iter().any(|name| name == "regent") {
            true => {
                ". Mail, calendar, Notion or the like, and no tool for it: regent's connectors.list"
            }
            false => "",
        };
        let deferred_defs: Vec<ToolDefinition> = known
            .iter()
            .map(|n| self.tools[n].definition.clone())
            .collect();
        self.register(
            ToolDefinition {
                name: "load_tools".into(),
                description: format!(
                    "Make more tools callable by loading their schemas. Load any whose name fits \
                     the task: {index}{services}"
                ),
                parameters: json!({
                    "type": "object",
                    "properties": {
                        "names": {"type": "array", "items": {"type": "string"},
                                  "description": "Names to load."}
                    },
                    "required": ["names"]
                }),
                toolset: "core".into(),
            },
            Arc::new(LoadToolsTool {
                deferred: deferred_defs,
                activated: Arc::clone(&self.activated),
                switches: self.switches.clone(),
            }),
        )?;
        Ok(self.deferred.len())
    }

    /// Puts what `register` adds in place of every connector's tools. The other
    /// tools stay as they are, those set aside and those loaded included
    /// (`defer` starts a new list of loaded ones).
    pub fn renew_connectors(
        &mut self,
        register: impl FnOnce(&mut Self),
    ) -> Result<(), RegentError> {
        self.tools.retain(|name, tool| {
            !(name.contains("__") && tool.definition.toolset.starts_with("mcp-"))
        });
        register(self);
        self.tools.remove("load_tools");
        let aside: Vec<String> = std::mem::take(&mut self.deferred).into_iter().collect();
        let loaded = Arc::clone(&self.activated);
        self.defer(&aside)?;
        let kept = loaded.read().expect("catalog lock poisoned").clone();
        *self.activated.write().expect("catalog lock poisoned") = kept;
        Ok(())
    }

    /// Activate every deferred tool at once, so the next `definitions()` lists
    /// all their schemas. The recovery hatch for a weak model that returns
    /// private reasoning instead of calling `load_tools`: the turn loop reveals
    /// the hidden tools and retries rather than dead-ending on "empty response".
    /// Returns how many were newly activated (0 if nothing was deferred, or all
    /// were already shown). Works through `&self` — `activated` is interior-
    /// mutable, so an `Arc<ToolCatalog>` can call it.
    #[must_use]
    pub fn reveal_all_deferred(&self) -> usize {
        let mut act = self
            .activated
            .write()
            .expect("catalog activated lock poisoned");
        let before = act.len();
        for name in &self.deferred {
            act.insert(name.clone());
        }
        act.len() - before
    }

    /// Activates the deferred tools of one group. Returns how many were newly shown. None when the session already
    /// uses one of them: it most likely needs that one again, and showing its
    /// neighbours would cost a model call for nothing.
    #[must_use]
    pub fn reveal(&self, names: &[String]) -> usize {
        let mut act = self
            .activated
            .write()
            .expect("catalog activated lock poisoned");
        if names.iter().any(|n| act.contains(n)) {
            return 0;
        }
        let hidden = names.iter().filter(|n| self.deferred.contains(*n));
        hidden.filter(|n| act.insert((*n).clone())).count()
    }
}

/// Executor for `load_tools`: returns the requested deferred definitions
/// (the model reads the schemas from the result) and activates them so they
/// also appear in the next request's tool list.
struct LoadToolsTool {
    deferred: Vec<ToolDefinition>,
    activated: Arc<RwLock<BTreeSet<String>>>,
    switches: Switches,
}

#[async_trait]
impl ToolExecutor for LoadToolsTool {
    async fn execute(&self, args: Value, _ctx: &ToolContext) -> Result<String, RegentError> {
        let requested: Vec<String> = args
            .get("names")
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default();
        if requested.is_empty() {
            return Ok(tool_error_json(
                "load_tools needs 'names' (a non-empty array)",
            ));
        }
        let mut loaded = Vec::new();
        let mut unknown = Vec::new();
        for name in &requested {
            let on = |d: &&ToolDefinition| !self.switches.is_off(&d.name);
            match self.deferred.iter().filter(on).find(|d| &d.name == name) {
                Some(def) => {
                    self.activated
                        .write()
                        .expect("catalog lock poisoned")
                        .insert(name.clone());
                    loaded.push(json!({
                        "name": def.name,
                        "description": def.description,
                        "parameters": def.parameters,
                    }));
                }
                // A near-miss self-corrects instead of dead-ending: suggest
                // deferred names that contain (or are contained by) the ask.
                None => {
                    let ask = name.trim().to_ascii_lowercase();
                    let close: Vec<&str> = if ask.is_empty() {
                        Vec::new() // "" substring-matches everything — no signal
                    } else {
                        self.deferred
                            .iter()
                            .map(|d| d.name.as_str())
                            .filter(|n| {
                                let cand = n.to_ascii_lowercase();
                                cand.contains(&ask) || ask.contains(&cand)
                            })
                            .collect()
                    };
                    unknown.push(json!({ "name": name, "did_you_mean": close }));
                }
            }
        }
        Ok(json!({
            "loaded": loaded,
            "unknown": unknown,
            "note": "loaded tools are callable now",
        })
        .to_string())
    }
}
