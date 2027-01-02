//! How a project is checked: its own tests, started the way its language does
//! it. Pure: the names of the files in its folder in, one command line out.

/// The kinds of project that are known, each with what marks it and how its
/// tests run. The first that fits and has something to check is taken: what
/// belongs to one language says more than a `Makefile`, which mostly calls it.
const LANES: &[(BuildTool, &[&str], &[&str])] = &[
    (BuildTool::Cargo, &["Cargo.toml"], &["cargo", "test"]),
    (BuildTool::Npm, &["package.json"], &["npm", "test"]),
    (
        BuildTool::Deno,
        &["deno.json", "deno.jsonc"],
        &["deno", "test"],
    ),
    (BuildTool::Go, &["go.mod"], &["go", "test", "./..."]),
    (
        BuildTool::Pytest,
        &["pyproject.toml", "setup.py", "pytest.ini", "tox.ini"],
        &["pytest"],
    ),
    (
        BuildTool::Dotnet,
        &["*.sln", "*.slnx", "*.csproj", "*.fsproj"],
        &["dotnet", "test"],
    ),
    (BuildTool::Maven, &["pom.xml"], &["mvn", "-q", "test"]),
    (
        BuildTool::Gradle,
        &["build.gradle", "build.gradle.kts"],
        &["gradle", "test"],
    ),
    (BuildTool::Swift, &["Package.swift"], &["swift", "test"]),
    (BuildTool::Mix, &["mix.exs"], &["mix", "test"]),
    (BuildTool::Dart, &["pubspec.yaml"], &["dart", "test"]),
    (
        BuildTool::Composer,
        &["composer.json"],
        &["composer", "test"],
    ),
    (BuildTool::Rspec, &[".rspec"], &["bundle", "exec rspec"]),
    (
        BuildTool::Rake,
        &["Rakefile"],
        &["bundle", "exec rake test"],
    ),
    (BuildTool::Make, &["Makefile"], &["make", "test"]),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuildTool {
    Cargo,
    Npm,
    Deno,
    Go,
    Pytest,
    Dotnet,
    Maven,
    Gradle,
    Swift,
    Mix,
    Dart,
    Composer,
    Rspec,
    Rake,
    Make,
}

/// One check: a program and its arguments, as one shell line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lane {
    pub tool: BuildTool,
    pub program: String,
    pub args: String,
}

/// Returns the file name of `path` (after the last `/` or `\`).
fn basename(path: &str) -> &str {
    path.rsplit(['/', '\\']).next().unwrap_or(path)
}

fn has(files: &[String], mark: &str) -> bool {
    files.iter().any(|file| match mark.strip_prefix('*') {
        Some(end) => basename(file).ends_with(end),
        None => basename(file) == mark,
    })
}

fn all_in(
    files: &[String],
) -> impl Iterator<Item = &'static (BuildTool, &'static [&'static str], &'static [&'static str])> {
    let fits = move |marks: &[&str]| marks.iter().any(|mark| has(files, mark));
    LANES.iter().filter(move |(_, marks, _)| fits(marks))
}

/// The kind of project a folder with these files is. `None`: no known one.
#[must_use]
pub fn detect_build_tool(files: &[String]) -> Option<BuildTool> {
    all_in(files).next().map(|(tool, ..)| *tool)
}

/// How a folder with these files is checked; `read` gives a file's text.
/// `None`: there is nothing in it that could be run yet.
#[must_use]
pub fn lane_for(files: &[String], read: &dyn Fn(&str) -> String) -> Option<Lane> {
    all_in(files).find_map(|(tool, _, command)| {
        let (program, args) = command.split_first()?;
        let (mut program, mut args) = ((*program).to_owned(), args.join(" "));
        // A project that brings its own tools is run with those.
        let first = |known: &[(&str, &str)]| {
            let found = known.iter().find(|(mark, _)| has(files, mark));
            found.map(|(_, with)| (*with).to_owned())
        };
        let wrapper = |name: &str| {
            has(files, name).then(|| match cfg!(windows) {
                true => format!(r".\{name}"),
                false => format!("sh {name}"),
            })
        };
        match tool {
            BuildTool::Npm => {
                args = npm_check(&read("package.json"))?.to_owned();
                let locks = [
                    ("pnpm-lock.yaml", "pnpm"),
                    ("yarn.lock", "yarn"),
                    ("bun.lock", "bun"),
                    ("bun.lockb", "bun"),
                ];
                if let Some(runner) = first(&locks) {
                    program = runner;
                    // `bun test` is a test runner of its own.
                    args = format!("run {}", args.trim_start_matches("run "));
                }
            }
            BuildTool::Pytest => {
                if let Some(runner) = first(&[("uv.lock", "uv"), ("poetry.lock", "poetry")]) {
                    (program, args) = (runner, "run pytest".to_owned());
                }
            }
            BuildTool::Maven => program = wrapper("mvnw").unwrap_or(program),
            BuildTool::Gradle => program = wrapper("gradlew").unwrap_or(program),
            BuildTool::Dart if read("pubspec.yaml").contains("sdk: flutter") => {
                program = "flutter".to_owned()
            }
            BuildTool::Composer => script(&read("composer.json"), "test").then_some(())?,
            _ => {}
        }
        Some(Lane {
            tool: *tool,
            program,
            args,
        })
    })
}

/// Whether a manifest in JSON has a script of this name. One that can't be read
/// is broken, and its own tool says how.
fn script(manifest: &str, name: &str) -> bool {
    let manifest =
        serde_json::from_str::<serde_json::Value>(manifest.trim_start_matches('\u{feff}'));
    manifest.map_or(true, |manifest| !manifest["scripts"][name].is_null())
}

/// What `npm` can check in a project with this `package.json`: its tests, else its
/// types, else its build. `None`: nothing yet. The `test` that `npm init` writes
/// only ever fails.
#[must_use]
pub fn npm_check(package_json: &str) -> Option<&'static str> {
    let text = package_json.trim_start_matches('\u{feff}');
    // One that can't be read is broken, and npm says how.
    let Ok(manifest) = serde_json::from_str::<serde_json::Value>(text) else {
        return Some("test");
    };
    let real = |name: &str| {
        let script = manifest["scripts"][name].as_str();
        script.is_some_and(|script| !script.contains("no test specified"))
    };
    let checks = [
        ("test", "test"),
        ("typecheck", "run typecheck"),
        ("build", "run build"),
    ];
    (checks.into_iter().find(|(name, _)| real(name))).map(|(_, args)| args)
}
