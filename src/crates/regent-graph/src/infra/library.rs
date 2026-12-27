//! The Library folder: `sources/` holds the originals, `pages/` what Regent
//! wrote from them, `index.md` every page and source, `log.md` what was added
//! when. Obsidian opens the folder as it is.

use crate::application::library::best;
use crate::domain::library::{Claim, Draft, Source};
use crate::domain::library::{
    claims, links, merge, page_link, plain, same, source_link, unescaped,
};
use files::{names_in, read, write_all};
use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

mod check;
mod files;

#[derive(Clone)]
pub struct Library {
    root: PathBuf,
}

/// What adding a source did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Added {
    /// The original's name in the Library.
    pub source: String,
    /// The pages it wrote on, new or not.
    pub pages: Vec<String>,
}

/// The pages and the links between them, as one picture.
#[derive(Debug, Clone, Default)]
pub struct Graph {
    /// Each title with its claims, without Markdown.
    pub pages: Vec<(String, Vec<Claim>)>,
    /// Two titles whose pages name each other or one the other, once.
    pub links: BTreeSet<(String, String)>,
}

impl Library {
    /// The Library of the Regent home `home`. Nothing is made until the first
    /// source is added.
    #[must_use]
    pub fn at(home: &Path) -> Self {
        Self {
            root: home.join("library"),
        }
    }

    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Every page's title, in order.
    pub fn titles(&self) -> io::Result<Vec<String>> {
        let files = names_in(&self.root.join("pages"))?;
        let title = |file: &String| file.strip_suffix(".md").map(str::to_owned);
        Ok(files.iter().filter_map(title).collect())
    }

    /// Every original's file name, in order.
    pub fn sources(&self) -> io::Result<Vec<String>> {
        names_in(&self.root.join("sources"))
    }

    /// The page called `title`, found among the pages there are.
    pub fn page(&self, title: &str) -> io::Result<Option<String>> {
        let found = self.titles()?.into_iter().find(|t| same(t, title));
        match found {
            Some(title) => read(&self.page_file(&title)),
            None => Ok(None),
        }
    }

    /// The source with exactly these `bytes`, if it was added before.
    pub fn holds(&self, bytes: &[u8]) -> io::Result<Option<String>> {
        for name in self.sources()? {
            let path = self.root.join("sources").join(&name);
            if fs::metadata(&path)?.len() == bytes.len() as u64 && fs::read(&path)? == bytes {
                return Ok(Some(name));
            }
        }
        Ok(None)
    }

    /// The claims that answer `question` best, from every page.
    pub fn search(&self, question: &str) -> io::Result<Vec<Claim>> {
        let mut all = Vec::new();
        for (title, text) in self.texts()? {
            all.extend(claims(&title, &text));
        }
        Ok(best(all, question))
    }

    /// Every page with what it says, and which ones are linked.
    pub fn graph(&self) -> io::Result<Graph> {
        let titles = self.titles()?;
        let mut graph = Graph::default();
        for title in &titles {
            let text = read(&self.page_file(title))?.unwrap_or_default();
            for link in links(&text) {
                let there = titles.iter().find(|t| same(t, link) && *t != title);
                if let Some(other) = there {
                    let (one, two) = (title.min(other), title.max(other));
                    graph.links.insert((one.clone(), two.clone()));
                }
            }
            let mut said = claims(title, &text);
            for claim in &mut said {
                claim.claim = unescaped(&claim.claim);
            }
            graph.pages.push((title.clone(), said));
        }
        Ok(graph)
    }

    /// Keeps `source` and writes what it says on its pages, all of it or
    /// nothing. The source goes last: while it isn't there, adding it again
    /// does the whole thing over.
    pub fn add(&self, source: &Source, drafts: &[Draft], today: &str) -> io::Result<Added> {
        fs::create_dir_all(self.root.join("pages"))?;
        fs::create_dir_all(self.root.join("sources"))?;
        // Two `regent library add` at once take turns.
        let turn = fs::File::create(self.root.join(".lock"))?;
        turn.lock()?;

        let name = self.free_name(&source.name)?;
        let mut titles = self.titles()?;
        let mut pages = Vec::new();
        for draft in drafts {
            // A page that is there keeps its name, however the model spelled it.
            let known = titles.iter().find(|t| same(t, &draft.title)).cloned();
            pages.push(known.unwrap_or_else(|| {
                titles.push(draft.title.clone());
                draft.title.clone()
            }));
        }
        titles.sort();

        let mut files = Vec::new();
        for (draft, title) in drafts.iter().zip(&pages) {
            let mut links: Vec<&str> = titles
                .iter()
                .filter(|t| *t != title && draft.links.iter().any(|link| same(link.trim(), t)))
                .map(String::as_str)
                .collect();
            links.dedup();
            let path = self.page_file(title);
            let page = merge(read(&path)?.as_deref(), title, &name, &draft.claims, &links);
            files.push((path, page.into_bytes()));
        }
        files.push((
            self.root.join("index.md"),
            self.index(&titles, &files, &name)?,
        ));
        let log = self.root.join("log.md");
        let mut entries = read(&log)?.unwrap_or_else(|| "# Library log\n\n".to_owned());
        let links: Vec<_> = pages.iter().map(|title| page_link(title)).collect();
        entries.push_str(&format!(
            "- {today}: {} ({}) on {}\n",
            source_link(&name),
            plain(&source.from),
            links.join(", ")
        ));
        files.push((log, entries.into_bytes()));
        files.push((self.root.join("sources").join(&name), source.bytes.clone()));
        write_all(&files)?;
        Ok(Added {
            source: name,
            pages,
        })
    }

    /// Every page's title and text.
    fn texts(&self) -> io::Result<Vec<(String, String)>> {
        let text = |title: String| -> io::Result<_> {
            let text = read(&self.page_file(&title))?.unwrap_or_default();
            Ok((title, text))
        };
        self.titles()?.into_iter().map(text).collect()
    }

    fn page_file(&self, title: &str) -> PathBuf {
        self.root.join("pages").join(format!("{title}.md"))
    }

    /// `name`, or `name (2)` when another source has it.
    fn free_name(&self, name: &str) -> io::Result<String> {
        let taken = self.sources()?;
        let (stem, ext) = name.rsplit_once('.').unwrap_or((name, "txt"));
        let numbered = (2..).map(|n| format!("{stem} ({n}).{ext}"));
        Ok(std::iter::once(name.to_owned())
            .chain(numbered)
            .find(|name| !taken.iter().any(|t| same(t, name)))
            .unwrap_or_default())
    }

    /// The index over `titles`, the pages in `written` as they are about to be.
    fn index(
        &self,
        titles: &[String],
        written: &[(PathBuf, Vec<u8>)],
        source: &str,
    ) -> io::Result<Vec<u8>> {
        let mut index =
            "# Library index\n\nRegent writes this file anew with every source.\n\n## Pages\n\n"
                .to_owned();
        for title in titles {
            let path = self.page_file(title);
            let new = written.iter().find(|(p, _)| *p == path);
            let text = match new {
                Some((_, page)) => String::from_utf8_lossy(page).into_owned(),
                None => read(&path)?.unwrap_or_default(),
            };
            let first = text.lines().find_map(|line| line.strip_prefix("- "));
            let first = first.map_or(String::new(), |claim| format!(": {claim}"));
            index.push_str(&format!("- {}{first}\n", page_link(title)));
        }
        index.push_str("\n## Sources\n\n");
        let mut sources = self.sources()?;
        sources.push(source.to_owned());
        sources.sort();
        for name in sources {
            index.push_str(&format!("- {}\n", source_link(&name)));
        }
        Ok(index.into_bytes())
    }
}
