use std::fmt::{self, Display};
use std::ops::Range;
use std::path::PathBuf;

use derivative::Derivative;
use serde::{Deserialize, Serialize};
use serde_json::json;

#[cfg(any(test, feature = "diff_matching"))]
mod matching;
#[cfg(any(test, feature = "diff_matching"))]
pub use matching::*;

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub enum ParsedDiff {
    /// An edit to a file using
    StrReplaceEdit {
        file: Option<String>,
        search: Option<String>,
        replace: Option<String>,
    },
    /// An edit to a file based on the V4A diff format:
    /// https://cookbook.openai.com/examples/gpt4-1_prompting_guide#apply-patch.
    V4AEdit {
        file: Option<String>,
        move_to: Option<String>,
        hunks: Vec<V4AHunk>,
    },
}

impl ParsedDiff {
    pub fn file(&self) -> Option<&String> {
        match self {
            ParsedDiff::StrReplaceEdit { file, .. } => file.as_ref(),
            ParsedDiff::V4AEdit { file, .. } => file.as_ref(),
        }
    }
}

impl Display for ParsedDiff {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ParsedDiff::StrReplaceEdit {
                file,
                search,
                replace,
            } => {
                write!(
                    f,
                    "{}",
                    json!({ "file": file, "search": search, "replace": replace})
                )
            }
            ParsedDiff::V4AEdit {
                file,
                move_to,
                hunks,
            } => {
                write!(
                    f,
                    "{}",
                    json!({
                        "file": file,
                        "move_to": move_to,
                        "hunks": hunks
                    })
                )
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DiffType {
    Create {
        /// The delta representing the creation.
        /// A delta for a file creation has an empty replacement line range.
        delta: DiffDelta,
    },
    Update {
        deltas: Vec<DiffDelta>,
        /// If set, the file should be renamed to this path when applying the diff.
        /// This path should also be a non-existing filepath.
        rename: Option<PathBuf>,
    },
    Delete {
        /// The delta representing the deletion.
        /// A delta for a file deletion has a replacement line range
        /// that spans the entire file and an empty insertion.
        delta: DiffDelta,
    },
}

impl DiffType {
    pub fn creation(content: String) -> Self {
        DiffType::Create {
            delta: DiffDelta {
                replacement_line_range: 0..0,
                insertion: content,
            },
        }
    }

    pub fn deletion(num_lines: usize) -> Self {
        DiffType::Delete {
            delta: DiffDelta {
                replacement_line_range: 1..num_lines.saturating_add(1),
                insertion: String::new(),
            },
        }
    }

    pub fn update(deltas: Vec<DiffDelta>, rename_to: Option<String>) -> Self {
        DiffType::Update {
            deltas,
            rename: rename_to.map(Into::into),
        }
    }
}

#[derive(Debug, Clone, Derivative)]
#[derivative(Eq, PartialEq)]
pub struct AIRequestedCodeDiff {
    pub file_name: String,
    pub diff_type: DiffType,
    /// Types of failures to create the diff that we want to capture via telemetry.
    #[derivative(PartialEq = "ignore")]
    pub failures: Option<DiffMatchFailures>,
    /// Original file content read during diff matching.
    /// Populated for edits and deletes; empty for new file creation.
    #[derivative(PartialEq = "ignore")]
    pub original_content: String,
}

impl AIRequestedCodeDiff {
    /// Determines if the failures are severe enough to warrant some logging/remediation.
    pub fn warrants_failure(&self) -> bool {
        match &self.failures {
            // NOTE: Avoid `..` rest patterns here so that devs adding new fields for failure types
            // must make a choice how their new field affects retries.
            Some(DiffMatchFailures {
                fuzzy_match_failures,
                noop_deltas,
                missing_line_numbers: _,
                fuzzy_match_failure_details: _,
            }) => {
                let update_deltas_empty = match &self.diff_type {
                    DiffType::Update { deltas, .. } => deltas.is_empty(),
                    DiffType::Create { .. } | DiffType::Delete { .. } => false,
                };

                *fuzzy_match_failures > 0 || (*noop_deltas > 0 && update_deltas_empty)
            }
            None => false,
        }
    }
}

/// Visual representation of a single diff hunk.
#[derive(Clone, PartialEq, Eq)]
pub struct DiffDelta {
    pub replacement_line_range: Range<usize>,
    pub insertion: String,
}

impl fmt::Debug for DiffDelta {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if cfg!(debug_assertions) {
            write!(
                f,
                "DiffDelta {{\nreplacement_line_range: {:?},",
                &self.replacement_line_range
            )?;
            f.write_str("\n--insertion--\n")?;
            f.write_str(&self.insertion)?;
            f.write_str("\n}")
        } else {
            Ok(())
        }
    }
}

// See https://cookbook.openai.com/examples/gpt4-1_prompting_guide#apply-patch
// for the semantic meaning of these fields.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct V4AHunk {
    /// Context to quickly identify the location of the change (i.e. the `@@` statements).
    pub change_context: Vec<String>,
    /// The context lines right before the change.
    pub pre_context: String,
    /// The old content that is being replaced.
    /// Empty if lines are only being added.
    pub old: String,
    /// The new content that replaces the old content.
    /// Empty if lines are only being deleted.
    pub new: String,
    /// The context lines right after the change.
    pub post_context: String,
}

#[derive(Debug, Default, Clone, PartialEq, Serialize)]
pub struct DiffMatchFailures {
    /// Failures to perform a fuzzy match with content.
    pub fuzzy_match_failures: u8,
    /// The <search> and <replace> content was identical.
    pub noop_deltas: u8,
    /// Search blocks that are missing line numbers.
    pub missing_line_numbers: u8,
    /// Identifiers for blocks that failed to fuzzy match. Skipped for telemetry.
    #[serde(skip)]
    pub fuzzy_match_failure_details: Vec<DiffMatchFailure>,
}

/// Identifies a search/hunk block that failed to match, without carrying file content.
///
/// `block_number` is 1-based and refers to the block's position among all blocks for the file in
/// the original tool call (not merely among failures).
#[derive(Debug, Clone, PartialEq)]
pub struct DiffMatchFailure {
    pub block_number: usize,
}
