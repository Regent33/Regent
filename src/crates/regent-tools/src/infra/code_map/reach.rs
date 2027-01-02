//! How far a change goes, and what lies between two parts of a project. The
//! idea of a path comes from Graphify, that of the reach from SpannerCG.

use super::files::Source;
use super::ties::owners;
use std::collections::{HashMap, VecDeque};

/// Who leans on whom, each tie with one of the names that make it.
pub(super) struct Web<'a> {
    files: &'a [Source],
    /// From a file to those it leans on.
    down: Vec<HashMap<usize, &'a str>>,
    /// From a file to those that lean on it.
    up: Vec<HashMap<usize, &'a str>>,
}

impl<'a> Web<'a> {
    pub fn of(files: &'a [Source]) -> Self {
        let empty = || files.iter().map(|_| HashMap::new()).collect::<Vec<_>>();
        let (mut down, mut up) = (empty(), empty());
        let owners = owners(files);
        for (at, file) in files.iter().enumerate() {
            for word in file.words() {
                let owner = owners.get(&(file.code.language, *word));
                let Some((owner, name)) = owner.filter(|(owner, _)| *owner != at) else {
                    continue;
                };
                down[at].entry(*owner).or_insert(*name);
                up[*owner].entry(at).or_insert(*name);
            }
        }
        Self { files, down, up }
    }

    /// How many files a change in `start` can reach: those that lean on it, and
    /// all that lean on those in turn.
    pub fn reached(&self, start: &[usize]) -> (usize, usize) {
        let mut seen = vec![false; self.files.len()];
        let mut todo: VecDeque<(usize, usize)> = start.iter().map(|at| (*at, 0)).collect();
        let (mut direct, mut all) = (0, 0);
        while let Some((at, far)) = todo.pop_front() {
            if std::mem::replace(&mut seen[at], true) {
                continue;
            }
            direct += usize::from(far == 1);
            all += usize::from(far > 0);
            todo.extend(self.up[at].keys().map(|next| (*next, far + 1)));
        }
        (direct, all)
    }

    /// The shortest way from `from` to `to` along what leans on what, in words:
    /// down from the first, else up. `None`: they have nothing to do with each
    /// other.
    pub fn way(&self, from: &[usize], to: &[usize]) -> Option<Vec<String>> {
        let down = self.walk(from, to, &self.down, "uses");
        down.or_else(|| self.walk(from, to, &self.up, "gives"))
    }

    fn walk(
        &self,
        from: &[usize],
        to: &[usize],
        ties: &[HashMap<usize, &str>],
        verb: &str,
    ) -> Option<Vec<String>> {
        let mut came: HashMap<usize, Option<usize>> = from.iter().map(|at| (*at, None)).collect();
        let mut todo: VecDeque<usize> = from.iter().copied().collect();
        while let Some(at) = todo.pop_front() {
            if to.contains(&at) {
                return Some(self.said(at, &came, ties, verb));
            }
            // In order, so that the same question has the same answer.
            let mut next: Vec<usize> = ties[at].keys().copied().collect();
            next.sort_unstable();
            for next in next {
                came.entry(next).or_insert_with(|| {
                    todo.push_back(next);
                    Some(at)
                });
            }
        }
        None
    }

    fn said(
        &self,
        end: usize,
        came: &HashMap<usize, Option<usize>>,
        ties: &[HashMap<usize, &str>],
        verb: &str,
    ) -> Vec<String> {
        let (mut way, mut at) = (vec![self.files[end].file.clone()], end);
        while let Some(Some(before)) = came.get(&at) {
            let name = ties[*before].get(&at).copied().unwrap_or_default();
            way.push(format!("{} —{verb} {name}→", self.files[*before].file));
            at = *before;
        }
        way.reverse();
        way
    }
}
