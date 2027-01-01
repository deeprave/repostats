//! Scan requirement flags shared between scanner and plugin code
//!
//! These bitflags express what scan data a plugin needs. Neither the scanner
//! nor the plugin module owns this type: both depend on it as a shared
//! contract, so it lives in `core`.

/// Bitflags for scanner requirements from plugins
///
/// These flags indicate what data the scanner needs to provide based on
/// plugin requirements. Flags automatically include their dependencies.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScanRequires(u64);

impl ScanRequires {
    /// No requirements
    pub const NONE: Self = Self(0);

    /// Commit information
    pub const COMMITS: Self = Self(1 << 1);

    /// File change information (includes commits)
    pub const FILE_CHANGES: Self = Self((1 << 2) | Self::COMMITS.0);

    /// File content at HEAD/tag/commit (includes file changes)
    pub const FILE_CONTENT: Self = Self((1 << 3) | Self::FILE_CHANGES.0);

    /// Full history traversal (includes commits)
    pub const HISTORY: Self = Self((1 << 4) | Self::COMMITS.0);

    /// Suppress progress indicators (e.g., spinner) when plugins produce their own stdout output
    pub const SUPPRESS_PROGRESS: Self = Self(1 << 5);

    /// File metadata / change info (explicit request; includes file changes and commits)
    pub const FILE_INFO: Self = Self((1 << 6) | Self::FILE_CHANGES.0);

    /// Create from raw bits
    pub const fn from_bits(bits: u64) -> Self {
        Self(bits)
    }

    /// Get raw bits
    pub const fn bits(&self) -> u64 {
        self.0
    }

    /// Check if no requirements are set
    pub const fn is_empty(&self) -> bool {
        self.0 == 0
    }

    /// Check if a specific requirement is set
    pub const fn contains(&self, other: Self) -> bool {
        (self.0 & other.0) == other.0
    }

    /// Combine requirements with bitwise OR
    pub const fn union(&self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    /// Get requirements that are in both sets
    pub const fn intersection(&self, other: Self) -> Self {
        Self(self.0 & other.0)
    }

    /// Remove requirements
    pub const fn difference(&self, other: Self) -> Self {
        Self(self.0 & !other.0)
    }

    /// Check if commits are required
    pub const fn requires_commits(&self) -> bool {
        self.contains(Self::COMMITS)
    }

    /// Check if file changes are required
    pub const fn requires_file_changes(&self) -> bool {
        self.contains(Self::FILE_CHANGES)
    }

    /// Check if file content is required
    pub const fn requires_file_content(&self) -> bool {
        self.contains(Self::FILE_CONTENT)
    }

    /// Check if history traversal is required
    pub const fn requires_history(&self) -> bool {
        self.contains(Self::HISTORY)
    }

    /// Check if progress indicators should be suppressed
    pub const fn suppresses_progress(&self) -> bool {
        self.contains(Self::SUPPRESS_PROGRESS)
    }

    /// Check if file info explicitly requested
    pub const fn requires_file_info(&self) -> bool {
        self.contains(Self::FILE_INFO)
    }
}

impl Default for ScanRequires {
    fn default() -> Self {
        Self::NONE
    }
}

impl std::ops::BitOr for ScanRequires {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self::Output {
        self.union(rhs)
    }
}

impl std::ops::BitOrAssign for ScanRequires {
    fn bitor_assign(&mut self, rhs: Self) {
        *self = self.union(rhs);
    }
}

impl std::ops::BitAnd for ScanRequires {
    type Output = Self;

    fn bitand(self, rhs: Self) -> Self::Output {
        self.intersection(rhs)
    }
}

impl std::ops::BitAndAssign for ScanRequires {
    fn bitand_assign(&mut self, rhs: Self) {
        *self = self.intersection(rhs);
    }
}

impl std::fmt::Display for ScanRequires {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut requirements = Vec::new();

        // Show all top-level requirements that were explicitly requested
        // Dependencies are automatically included but not separately displayed

        // Show the highest level in the file content hierarchy
        if self.requires_file_content() {
            requirements.push("FileContent");
        } else if self.requires_file_info() {
            requirements.push("FileInfo");
        } else if self.requires_file_changes() {
            requirements.push("FileChanges");
        }

        // History is independent of file content hierarchy
        if self.requires_history() {
            requirements.push("History");
        }

        // Only show commits if no higher-level requirement includes it
        if self.requires_commits()
            && !self.requires_file_changes()
            && !self.requires_file_content()
            && !self.requires_history()
        {
            requirements.push("Commits");
        }

        if self.suppresses_progress() {
            requirements.push("SuppressProgress");
        }

        if requirements.is_empty() {
            write!(f, "None")
        } else {
            write!(f, "{}", requirements.join(" | "))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn automatic_dependency_inclusion() {
        assert!(ScanRequires::FILE_CONTENT.requires_file_content());
        assert!(ScanRequires::FILE_CONTENT.requires_file_changes());
        assert!(ScanRequires::FILE_CONTENT.requires_commits());

        assert!(ScanRequires::FILE_CHANGES.requires_file_changes());
        assert!(ScanRequires::FILE_CHANGES.requires_commits());
        assert!(!ScanRequires::FILE_CHANGES.requires_file_content());

        assert!(ScanRequires::COMMITS.requires_commits());
        assert!(!ScanRequires::COMMITS.requires_file_changes());

        assert!(ScanRequires::HISTORY.requires_history());
        assert!(ScanRequires::HISTORY.requires_commits());
        assert!(!ScanRequires::HISTORY.requires_file_changes());
    }

    #[test]
    fn union_and_intersection() {
        let combined = ScanRequires::FILE_CONTENT | ScanRequires::HISTORY;
        assert!(combined.requires_file_content());
        assert!(combined.requires_history());

        let intersected = ScanRequires::FILE_CHANGES.intersection(ScanRequires::FILE_CONTENT);
        assert!(intersected.requires_file_changes());
        assert!(!intersected.requires_file_content());
    }

    #[test]
    fn bitand_operator_intersects() {
        let combined = ScanRequires::COMMITS | ScanRequires::HISTORY;
        let intersection = combined & ScanRequires::COMMITS;
        assert!(intersection.requires_commits());
        assert!(!intersection.requires_history());
    }

    #[test]
    fn difference_removes_requirements() {
        let reduced = ScanRequires::FILE_CONTENT.difference(ScanRequires::FILE_CHANGES);
        assert!(!reduced.requires_file_changes());
    }

    #[test]
    fn none_is_empty_and_default() {
        assert!(ScanRequires::NONE.is_empty());
        assert_eq!(ScanRequires::default(), ScanRequires::NONE);
    }

    #[test]
    fn display_formats_top_level_requirements() {
        assert_eq!(ScanRequires::NONE.to_string(), "None");
        assert_eq!(ScanRequires::FILE_CONTENT.to_string(), "FileContent");
        assert_eq!(ScanRequires::COMMITS.to_string(), "Commits");
        assert_eq!(
            (ScanRequires::COMMITS | ScanRequires::HISTORY).to_string(),
            "History"
        );
        assert_eq!(
            (ScanRequires::HISTORY | ScanRequires::FILE_CHANGES).to_string(),
            "FileChanges | History"
        );
    }

    #[test]
    fn bits_round_trip() {
        let value = ScanRequires::FILE_CONTENT | ScanRequires::SUPPRESS_PROGRESS;
        assert_eq!(ScanRequires::from_bits(value.bits()), value);
    }
}
