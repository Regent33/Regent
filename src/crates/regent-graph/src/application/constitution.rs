//! Keeps the constitution's sections in memory (ADR-028). Every prompt carries
//! the core; the rest is found with `memory_search`, so at start-up memory is
//! brought in line with the document the program ships.

use super::orchestrators::GraphMemory;
use crate::domain::entities::Provenance;
use crate::domain::errors::GraphError;
use regent_kernel::constitution::{constitution_chunks, owner_additions};

impl GraphMemory {
    /// Adds missing sections and removes any that aren't the shipped text.
    /// Safe to run at every start.
    pub fn sync_constitution(&self) -> Result<(), GraphError> {
        // Older versions kept the shipped core in the row. Blank it, or the
        // next edition would read those lines as the owner's own.
        let row = self.store.get_persona("constitution")?;
        if !row.is_empty() && owner_additions(&row).is_empty() {
            self.store.set_persona("constitution", "")?;
        }
        let shipped = constitution_chunks();
        for node in self.store.nodes_by_kind("constitution")? {
            let kept =
                |(name, text): &(String, String)| *name == node.name && *text == node.content;
            if !shipped.iter().any(kept) {
                self.store.delete_node(&node.id)?;
            } else if node.ttl_expires_at.is_some() {
                self.store.set_node_ttl(&node.id, None)?;
            }
        }
        for (name, text) in &shipped {
            // Written again at every start; a section already there stays as it is.
            self.add_node(
                "constitution",
                name,
                text,
                Provenance::UserStated,
                None,
                None,
            )?;
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "constitution_tests.rs"]
mod tests;
