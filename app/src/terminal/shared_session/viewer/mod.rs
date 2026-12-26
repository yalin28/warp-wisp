//! The viewer is a client that joins a shared session.
#[cfg(any(test, feature = "session_transport"))]
mod event_loop;
pub(crate) mod history_model;
mod network;
#[cfg(feature = "agent_events")]
pub(crate) mod orchestration_viewer_model;
pub(crate) mod terminal_manager;
pub(crate) use terminal_manager::TerminalManager;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SharedSessionInitialLoadMode {
    /// Replace the viewer's placeholder block list with the scrollback snapshot from the session
    /// being joined.
    ReplaceFromSessionScrollback,
    /// Add only the new blocks from a follow-up session while preserving the existing shared
    /// ambient-agent transcript.
    AppendFollowupScrollback,
}

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
