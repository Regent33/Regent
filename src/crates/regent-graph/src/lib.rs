//! regent-graph — the memory domain engine over `regent-store`'s graph
//! tables (canonical `agents/memory`, semantic + episodic tiers).
//!
//! Clean-architecture internal layout: `domain/` (entities, errors, the
//! pure write-policy rules), `application/` (the GraphMemory orchestrator,
//! bounded-store use cases, hybrid retrieval), `infra/` (the Library's
//! folder). Everything else is kept by `regent-store`, which is injected.
//!
//! Storage is write-through: there is no flush step to forget.

pub mod application;
pub mod domain;
pub mod infra;

pub use application::entries::BlockMetrics;
pub use application::evals;
pub use application::orchestrators::{GraphMemory, MemoryEdge, MemoryGraph, MemoryNode};
pub use application::retrieve::ShadowRecall;
pub use application::staging::ENTRY_KIND;
pub use domain::entities::{
    AddOutcome, Kept, MemoryTarget, PROJECT_KIND, Provenance, Recalled, Shelf,
};
pub use domain::errors::GraphError;
pub use domain::policy;

/// The Library (second brain): sources in, linked pages out.
pub mod library {
    pub use crate::application::library::{Ask, LONGEST_ANSWER, Lines};
    pub use crate::domain::library::{
        Claim, Draft, Finding, Source, parse_answer, safe_name, visible,
    };
    pub use crate::infra::library::{Added, Graph, Library};
}
