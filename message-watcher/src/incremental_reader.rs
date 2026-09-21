//! Incremental JSONL file reading
//!
//! Provides utilities to read JSONL files from a specific byte offset,
//! enabling efficient incremental parsing without re-reading entire files.

use crate::types::FileOffset;
use std::io::{self, SeekFrom};
use std::path::Path;
use tokio::fs::File;
use tokio::io::{AsyncBufReadExt, AsyncSeekExt, BufReader};

/// Read JSONL lines from a file starting at the given byte offset
///
/// This function seeks to the specified offset and reads only the new lines,
/// avoiding the need to re-parse the entire file. This provides significant
/// performance benefits for large files with frequent updates.
///
/// # Arguments
///
/// * `path` - Path to the JSONL file
/// * `offset` - Byte offset to start reading from (0 = beginning of file)
///
/// # Returns
///
/// A vector of string lines read from the offset to the end of the file.
///
/// # Errors
///
/// Returns an error if:
/// - The file cannot be opened
/// - Seeking to the offset fails
/// - Reading lines fails
///
/// # Examples
///
/// ```no_run
/// use message_watcher::{read_jsonl_from_offset, FileOffset};
/// use std::path::Path;
///
/// # async fn example() -> std::io::Result<()> {
/// // Read only new lines since last offset
/// let offset = FileOffset::new(1024);
/// let new_lines = read_jsonl_from_offset(Path::new("session.jsonl"), offset).await?;
/// println!("Read {} new lines", new_lines.len());
/// # Ok(())
/// # }
/// ```
/// Strip a trailing `\n` (and optional preceding `\r`) from a string in place.
fn strip_line_ending(line: &mut String) {
    if line.ends_with('\n') {
        line.pop();
        if line.ends_with('\r') {
            line.pop();
        }
    }
}

/// Collect non-empty lines from a buffered reader into a `Vec<String>`.
async fn collect_lines(reader: &mut BufReader<File>) -> io::Result<Vec<String>> {
    let mut lines = Vec::new();
    let mut line = String::new();

    while reader.read_line(&mut line).await? > 0 {
        strip_line_ending(&mut line);
        if !line.is_empty() {
            lines.push(line.clone());
        }
        line.clear();
    }

    Ok(lines)
}

/// Reads non-empty JSONL lines from `offset` through the end of `path`.
pub async fn read_jsonl_from_offset(path: &Path, offset: FileOffset) -> io::Result<Vec<String>> {
    let file = File::open(path).await?;
    let mut reader = BufReader::new(file);

    if !offset.is_zero() {
        reader.seek(SeekFrom::Start(offset.as_u64())).await?;
    }

    collect_lines(&mut reader).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

    #[tokio::test]
    async fn test_read_from_beginning() {
        let mut temp_file = NamedTempFile::new().unwrap();
        writeln!(temp_file, "line1").unwrap();
        writeln!(temp_file, "line2").unwrap();
        writeln!(temp_file, "line3").unwrap();

        let lines = read_jsonl_from_offset(temp_file.path(), FileOffset::zero())
            .await
            .unwrap();

        assert_eq!(lines.len(), 3);
        assert_eq!(lines[0], "line1");
        assert_eq!(lines[1], "line2");
        assert_eq!(lines[2], "line3");
    }

    #[tokio::test]
    async fn test_read_from_offset() {
        let mut temp_file = NamedTempFile::new().unwrap();
        writeln!(temp_file, "line1").unwrap();
        writeln!(temp_file, "line2").unwrap();

        // Get offset after first 2 lines
        let offset = FileOffset::new(temp_file.as_file().metadata().unwrap().len());

        // Append more lines
        writeln!(temp_file, "line3").unwrap();
        writeln!(temp_file, "line4").unwrap();

        // Read only from offset (should get line3 and line4)
        let lines = read_jsonl_from_offset(temp_file.path(), offset)
            .await
            .unwrap();

        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0], "line3");
        assert_eq!(lines[1], "line4");
    }

    #[tokio::test]
    async fn test_read_from_end_returns_empty() {
        let mut temp_file = NamedTempFile::new().unwrap();
        writeln!(temp_file, "line1").unwrap();
        writeln!(temp_file, "line2").unwrap();

        let offset = FileOffset::new(temp_file.as_file().metadata().unwrap().len());

        // Read from end (no new lines)
        let lines = read_jsonl_from_offset(temp_file.path(), offset)
            .await
            .unwrap();

        assert!(lines.is_empty());
    }
}
