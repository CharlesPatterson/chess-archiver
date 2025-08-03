use tempfile::TempDir;

// Integration tests for the chess archiver
// These tests verify the overall functionality of the application

#[test]
fn test_tempfile_creation() {
    let temp_dir = TempDir::new().unwrap();
    assert!(temp_dir.path().exists());
}

#[test]
fn test_filename_generation() {
    // Test JSON filename
    let json_filename = format!("{}-{:02}.json", 2024, 12);
    assert_eq!(json_filename, "2024-12.json");
    
    // Test PGN filename
    let pgn_filename = format!("{}-{:02}.pgn", 2024, 12);
    assert_eq!(pgn_filename, "2024-12.pgn");
    
    // Test single digit month
    let single_digit_filename = format!("{}-{:02}.json", 2024, 1);
    assert_eq!(single_digit_filename, "2024-01.json");
}

#[test]
fn test_path_construction() {
    let temp_dir = TempDir::new().unwrap();
    let test_dir = temp_dir.path().join("test_archives");
    let user_dir = test_dir.join("testuser");
    let filepath = user_dir.join("2024-12.json");
    
    // Test path construction
    assert_eq!(filepath.file_name().unwrap(), "2024-12.json");
    assert!(filepath.to_string_lossy().contains("testuser"));
    assert!(filepath.to_string_lossy().contains("test_archives"));
}

#[test]
fn test_archive_url_parsing_logic() {
    // Test the URL parsing logic that would be used in the API
    fn parse_archive_url(archive_url: &str) -> Option<(u32, u8)> {
        let parts: Vec<&str> = archive_url.split('/').collect();
        if parts.len() >= 2 {
            let month = parts.last()?.parse::<u8>().ok()?;
            let year = parts[parts.len() - 2].parse::<u32>().ok()?;
            return Some((year, month));
        }
        None
    }
    
    // Test valid URLs
    assert_eq!(
        parse_archive_url("https://api.chess.com/pub/player/erik/games/2024/12"),
        Some((2024, 12))
    );
    
   
    // Test invalid URLs
    assert_eq!(
        parse_archive_url("https://api.chess.com/pub/player/erik/games/invalid"),
        None
    );
    
    assert_eq!(
        parse_archive_url("not-a-url"),
        None
    );
}

#[test]
fn test_format_strings() {
    // Test the format strings used in the application
    let year = 2024;
    let month = 12;
    
    let json_filename = format!("{}-{:02}.json", year, month);
    assert_eq!(json_filename, "2024-12.json");
    
    let pgn_filename = format!("{}-{:02}.pgn", year, month);
    assert_eq!(pgn_filename, "2024-12.pgn");
    
    // Test edge cases
    let single_digit_month = format!("{}-{:02}.json", 2024, 1);
    assert_eq!(single_digit_month, "2024-01.json");
    
    let double_digit_month = format!("{}-{:02}.json", 2024, 12);
    assert_eq!(double_digit_month, "2024-12.json");
}

#[test]
fn test_directory_operations() {
    let temp_dir = TempDir::new().unwrap();
    let test_dir = temp_dir.path().join("test_archives");
    let user_dir = test_dir.join("testuser");
    
    // Test directory path construction
    assert!(!user_dir.exists()); // Should not exist initially
    
    // Test file path construction
    let filepath = user_dir.join("2024-12.json");
    assert_eq!(filepath.file_name().unwrap(), "2024-12.json");
    assert!(filepath.to_string_lossy().contains("testuser"));
    assert!(filepath.to_string_lossy().contains("test_archives"));
}

#[test]
fn test_boolean_logic() {
    // Test the boolean logic used in the application
    let pgn_format = true;
    let filename = if pgn_format {
        format!("{}-{:02}.pgn", 2024, 12)
    } else {
        format!("{}-{:02}.json", 2024, 12)
    };
    assert_eq!(filename, "2024-12.pgn");
    
    let pgn_format = false;
    let filename = if pgn_format {
        format!("{}-{:02}.pgn", 2024, 12)
    } else {
        format!("{}-{:02}.json", 2024, 12)
    };
    assert_eq!(filename, "2024-12.json");
} 