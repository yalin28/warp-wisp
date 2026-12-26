use std::fmt::Display;
use std::ops::Range;

use warp_util::local_or_remote_path::LocalOrRemotePath;

mod conversion;
mod listed_skill;
#[cfg(feature = "skill_loading")]
mod parse_skill;
#[cfg(feature = "skill_loading")]
mod parser;
#[cfg(feature = "skill_loading")]
mod read_skills;
mod skill_provider;
mod skill_reference;
pub use conversion::{
    SkillConversionError, SkillPathOrigin, skill_reference_from_api_skill_ref,
    skill_reference_from_read_skill_ref,
};
pub use listed_skill::SkillDescriptor;
#[cfg(feature = "skill_loading")]
pub use parse_skill::{parse_bundled_skill, parse_skill, parse_skill_content_at_location};
#[cfg(feature = "skill_loading")]
pub use read_skills::{
    WARP_SKILL_DIRS_ENV, parse_skills_dirs_env, read_skills, read_skills_for_skills_dirs,
    resolve_skills_dirs,
};
pub use skill_provider::{
    SKILL_PROVIDER_DEFINITIONS, SkillProvider, SkillProviderDefinition, SkillScope,
    get_provider_for_path, home_skills_path, provider_parent_directory_for_skills_root,
    provider_rank,
};
pub use skill_reference::SkillReference;

/// Represents a parsed skill with validated fields
#[derive(Debug, Clone, PartialEq)]
pub struct ParsedSkill {
    pub path: LocalOrRemotePath,
    pub name: String,
    pub description: String,
    /// The entire content of the file (including front matter)
    pub content: String,
    /// The line range where the markdown content (without front matter) is located (1-indexed)
    /// None if there is no front matter (content is the entire file)
    pub line_range: Option<Range<usize>>,
    /// The provider of the skill (Agents, Claude, Codex, or Warp), determined from the path.
    pub provider: SkillProvider,
    /// The scope of the skill (home directory vs project directory).
    pub scope: SkillScope,
}

impl ParsedSkill {
    /// Returns true if this skill is bundled with Warp (not a user-editable file).
    pub fn is_bundled(&self) -> bool {
        self.scope == SkillScope::Bundled
    }
}

impl Display for ParsedSkill {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Skill: {}", self.path.display_path())
    }
}
