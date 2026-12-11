//! Library surface for Fishing Notes: content loading, the shared frontmatter
//! parser, and markdown rendering.
//!
//! The binary (`main.rs`) owns the Leptos UI and depends on this library so
//! the same parsing/rendering code is also reachable from `tests/`
//! integration tests (golden HTML, RSS round-trip, render fuzzing).

pub mod assets;
pub mod content;
pub mod fingerprint;
pub mod frontmatter;
pub mod markdown;
pub mod site;
pub mod taxonomy;
pub mod video;
pub mod xml;
