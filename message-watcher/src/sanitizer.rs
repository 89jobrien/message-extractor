//! Path sanitization to prevent PII leakage in logs and SSE streams
//!
//! This module provides utilities to sanitize file paths before they are logged
//! or sent via Server-Sent Events, preventing exposure of usernames, project names,
//! and other potentially sensitive directory information.

use std::path::Path;

/// Utility for sanitizing file paths to prevent PII exposure
#[derive(Debug, Clone, Copy)]
pub struct PathSanitizer;

impl PathSanitizer {
    /// Extract only the filename from a path, removing all directory components
    ///
    /// # Examples
    ///
    /// ```
    /// use std::path::Path;
    /// use message_watcher::sanitizer::PathSanitizer;
    ///
    /// let path = Path::new("/Users/alice/.claude/projects/secret-project.jsonl");
    /// assert_eq!(PathSanitizer::sanitize(path), "secret-project.jsonl");
    ///
    /// let path = Path::new("relative/path/file.json");
    /// assert_eq!(PathSanitizer::sanitize(path), "file.json");
    /// ```
    pub fn sanitize(path: &Path) -> String {
        path.file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("unknown_file")
            .to_string()
    }

    /// Sanitize a path by showing only the relative portion from a base directory
    ///
    /// Falls back to `sanitize()` if the path is not under the base directory.
    ///
    /// # Examples
    ///
    /// ```
    /// use std::path::Path;
    /// use message_watcher::sanitizer::PathSanitizer;
    ///
    /// let base = Path::new("/Users/alice/.claude");
    /// let path = Path::new("/Users/alice/.claude/projects/secret.jsonl");
    ///
    /// assert_eq!(
    ///     PathSanitizer::sanitize_relative(path, base),
    ///     "projects/secret.jsonl"
    /// );
    /// ```
    pub fn sanitize_relative(path: &Path, base: &Path) -> String {
        path.strip_prefix(base)
            .ok()
            .and_then(|p| p.to_str())
            .map_or_else(|| Self::sanitize(path), String::from)
    }

    /// Check if a sanitized path contains no PII (for testing)
    ///
    /// Returns true if the path contains no common PII indicators like
    /// user directories, home paths, or absolute path separators.
    #[cfg(test)]
    pub fn is_safe(sanitized: &str) -> bool {
        !sanitized.contains("/Users/")
            && !sanitized.contains("/home/")
            && !sanitized.starts_with('/')
            && !sanitized.contains('\\')  // Windows paths
            && !sanitized.contains("C:\\")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_removes_user_directory() {
        let path = Path::new("/Users/alice/.claude/sessions/session.jsonl");
        let sanitized = PathSanitizer::sanitize(path);

        assert_eq!(sanitized, "session.jsonl");
        assert!(!sanitized.contains("alice"));
        assert!(!sanitized.contains("/Users"));
    }

    #[test]
    #[cfg(target_os = "windows")]
    fn sanitize_handles_windows_paths() {
        let path = Path::new(r"C:\Users\bob\AppData\claude\session.json");
        let sanitized = PathSanitizer::sanitize(&path);

        assert_eq!(sanitized, "session.json");
        assert!(!sanitized.contains("bob"));
        assert!(!sanitized.contains("C:\\"));
    }

    #[test]
    #[cfg(not(target_os = "windows"))]
    fn sanitize_handles_windows_path_strings_on_unix() {
        // On Unix, Windows paths are treated as single filename components
        // This is expected behavior - we're running on Unix
        let path = Path::new(r"C:\Users\bob\AppData\claude\session.json");
        let sanitized = PathSanitizer::sanitize(path);

        // On Unix, this whole string is the filename
        assert!(sanitized.contains("session.json"));
    }

    #[test]
    fn sanitize_relative_preserves_subdirectories() {
        let base = Path::new("/Users/alice/.claude");
        let path = Path::new("/Users/alice/.claude/projects/work/session.jsonl");

        let sanitized = PathSanitizer::sanitize_relative(path, base);

        assert_eq!(sanitized, "projects/work/session.jsonl");
        assert!(!sanitized.contains("alice"));
        assert!(!sanitized.starts_with('/'));
    }

    #[test]
    fn sanitize_relative_falls_back_outside_base() {
        let base = Path::new("/Users/alice/.claude");
        let path = Path::new("/tmp/other/session.jsonl");

        let sanitized = PathSanitizer::sanitize_relative(path, base);

        assert_eq!(sanitized, "session.jsonl");
    }

    #[test]
    fn is_safe_detects_pii() {
        assert!(PathSanitizer::is_safe("session.jsonl"));
        assert!(PathSanitizer::is_safe("projects/work/file.json"));

        assert!(!PathSanitizer::is_safe("/Users/alice/file.jsonl"));
        assert!(!PathSanitizer::is_safe("/home/bob/session.json"));
        assert!(!PathSanitizer::is_safe("C:\\Users\\carol\\file.json"));
    }

    #[test]
    fn handles_directory_path() {
        // Path with trailing slash - file_name() returns the directory name
        let path = Path::new("/Users/alice/.claude/");
        let sanitized = PathSanitizer::sanitize(path);

        // On most systems, this returns the last component
        assert_eq!(sanitized, ".claude");
        assert!(!sanitized.contains("/Users"));
        assert!(!sanitized.contains("alice"));
    }

    #[test]
    fn handles_truly_empty_path() {
        // Only truly pathological paths get the fallback
        let path = Path::new("");
        let sanitized = PathSanitizer::sanitize(path);

        assert_eq!(sanitized, "unknown_file");
    }

    #[test]
    fn handles_relative_paths() {
        let path = Path::new("relative/path/to/file.jsonl");
        let sanitized = PathSanitizer::sanitize(path);

        assert_eq!(sanitized, "file.jsonl");
    }
}
