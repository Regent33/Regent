//! The tidy-up. It reads the folder and changes nothing in it.

use super::Library;
use super::files::read;
use crate::application::library::Lines;
use crate::domain::library::{Finding, claims, faults};
use std::io;

impl Library {
    /// What is wrong with the pages, as far as that shows without a model.
    pub fn check(&self) -> io::Result<Vec<Finding>> {
        Ok(faults(&self.texts()?, &self.sources()?))
    }

    /// Every line of every page, for a model to find the ones that disagree.
    pub fn lines(&self) -> io::Result<Lines> {
        let pages = self.texts()?;
        let all = pages.iter().flat_map(|(title, text)| claims(title, text));
        let log = read(&self.root.join("log.md"))?.unwrap_or_default();
        Ok(Lines::new(all.collect(), &log))
    }
}
