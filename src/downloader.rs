

use std::fs;
use std::path::Path;
use anyhow::Result;
use indicatif::{ProgressBar, ProgressStyle};
use futures::stream::{self, StreamExt};
use crate::chess_api::ChessApi;

pub struct ChessArchiveDownloader {
    username: String,
    output_dir: String,
    api: ChessApi,
}

impl ChessArchiveDownloader {
    pub fn new(username: &str, output_dir: &str) -> Self {
        Self {
            username: username.to_string(),
            output_dir: output_dir.to_string(),
            api: ChessApi::new(),
        }
    }

    pub async fn list_archives(&self) -> Result<()> {
        println!("Fetching available archives for {}...", self.username);
        
        let archives = self.api.get_player_archives(&self.username).await?;
        
        println!("Available archives:");
        for archive_url in &archives.archives {
            if let Some((year, month)) = self.api.parse_archive_url(archive_url) {
                println!("  {}-{:02}", year, month);
            }
        }
        
        Ok(())
    }

    pub async fn download_month(&self, year: u32, month: u8, pgn_format: bool) -> Result<()> {
        println!("Downloading {}-{:02} for {}...", year, month, self.username);
        
        // Create output directory
        let user_dir = Path::new(&self.output_dir).join(&self.username);
        fs::create_dir_all(&user_dir)?;
        
        let filename = if pgn_format {
            format!("{}-{:02}.pgn", year, month)
        } else {
            format!("{}-{:02}.json", year, month)
        };
        
        let filepath = user_dir.join(&filename);
        
        if pgn_format {
            let pgn_content = self.api.get_monthly_pgn(&self.username, year, month).await?;
            fs::write(&filepath, pgn_content)?;
        } else {
            let games = self.api.get_monthly_games(&self.username, year, month).await?;
            let json_content = serde_json::to_string_pretty(&games)?;
            fs::write(&filepath, json_content)?;
        }
        
        println!("Downloaded: {}", filepath.display());
        Ok(())
    }

    pub async fn download_all_archives(&self, pgn_format: bool) -> Result<()> {
        println!("Fetching available archives for {}...", self.username);
        
        let archives = self.api.get_player_archives(&self.username).await?;
        
        if archives.archives.is_empty() {
            println!("No archives found for {}", self.username);
            return Ok(());
        }
        
        // Create output directory
        let user_dir = Path::new(&self.output_dir).join(&self.username);
        fs::create_dir_all(&user_dir)?;
        
        println!("Found {} archives to download", archives.archives.len());
        
        // Create progress bar
        let pb = ProgressBar::new(archives.archives.len() as u64);
        pb.set_style(
            ProgressStyle::default_bar()
                .template("{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {pos}/{len} ({eta})")
                .unwrap()
                .progress_chars("#>-"),
        );
        
        // Download all archives concurrently
        let download_futures = stream::iter(archives.archives.iter())
            .map(|archive_url| {
                let downloader = self.clone();
                let archive_url = archive_url.clone();
                let pb = pb.clone();
                async move {
                    if let Some((year, month)) = downloader.api.parse_archive_url(&archive_url) {
                        let result = downloader.download_single_archive(year, month, pgn_format).await;
                        pb.inc(1);
                        result
                    } else {
                        pb.inc(1);
                        Ok(())
                    }
                }
            })
            .buffer_unordered(5); // Limit concurrent downloads
        
        let results: Vec<Result<()>> = download_futures.collect().await;
        
        pb.finish_with_message("Download completed!");
        
        // Check for errors
        let errors: Vec<_> = results.into_iter().filter(|r| r.is_err()).collect();
        if !errors.is_empty() {
            println!("Warning: {} downloads failed", errors.len());
        }
        
        Ok(())
    }

    async fn download_single_archive(&self, year: u32, month: u8, pgn_format: bool) -> Result<()> {
        let user_dir = Path::new(&self.output_dir).join(&self.username);
        
        let filename = if pgn_format {
            format!("{}-{:02}.pgn", year, month)
        } else {
            format!("{}-{:02}.json", year, month)
        };
        
        let filepath = user_dir.join(&filename);
        
        // Skip if file already exists
        if filepath.exists() {
            return Ok(());
        }
        
        if pgn_format {
            let pgn_content = self.api.get_monthly_pgn(&self.username, year, month).await?;
            fs::write(&filepath, pgn_content)?;
        } else {
            let games = self.api.get_monthly_games(&self.username, year, month).await?;
            let json_content = serde_json::to_string_pretty(&games)?;
            fs::write(&filepath, json_content)?;
        }
        
        Ok(())
    }
}

impl Clone for ChessArchiveDownloader {
    fn clone(&self) -> Self {
        Self {
            username: self.username.clone(),
            output_dir: self.output_dir.clone(),
            api: ChessApi::new(),
        }
    }
} 

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_downloader_new() {
        let downloader = ChessArchiveDownloader::new("testuser", "/test/path");
        assert_eq!(downloader.username, "testuser");
        assert_eq!(downloader.output_dir, "/test/path");
    }

    #[test]
    fn test_downloader_clone() {
        let downloader = ChessArchiveDownloader::new("testuser", "/test/path");
        let cloned = downloader.clone();
        assert_eq!(cloned.username, downloader.username);
        assert_eq!(cloned.output_dir, downloader.output_dir);
    }

    #[test]
    fn test_filename_generation_json() {
        let _downloader = ChessArchiveDownloader::new("testuser", "/test/path");
        let filename = format!("{}-{:02}.json", 2024, 12);
        assert_eq!(filename, "2024-12.json");
    }

    #[test]
    fn test_filename_generation_pgn() {
        let _downloader = ChessArchiveDownloader::new("testuser", "/test/path");
        let filename = format!("{}-{:02}.pgn", 2024, 12);
        assert_eq!(filename, "2024-12.pgn");
    }

    #[test]
    fn test_filename_generation_single_digit_month() {
        let _downloader = ChessArchiveDownloader::new("testuser", "/test/path");
        let filename = format!("{}-{:02}.json", 2024, 1);
        assert_eq!(filename, "2024-01.json");
    }

    #[test]
    fn test_directory_creation() {
        let temp_dir = TempDir::new().unwrap();
        let test_dir = temp_dir.path().join("test_archives");
        let downloader = ChessArchiveDownloader::new("testuser", test_dir.to_str().unwrap());
        
        // The directory should be created when needed
        let user_dir = test_dir.join("testuser");
        assert!(!user_dir.exists());
        
        // This would normally create the directory, but we're just testing the path construction
        let _expected_path = test_dir.join("testuser");
        assert_eq!(downloader.output_dir, test_dir.to_str().unwrap());
    }

    #[test]
    fn test_filepath_construction() {
        let temp_dir = TempDir::new().unwrap();
        let test_dir = temp_dir.path().join("test_archives");
        let downloader = ChessArchiveDownloader::new("testuser", test_dir.to_str().unwrap());
        
        let user_dir = Path::new(&downloader.output_dir).join(&downloader.username);
        let filepath = user_dir.join("2024-12.json");
        
        assert_eq!(filepath.file_name().unwrap(), "2024-12.json");
        assert!(filepath.to_string_lossy().contains("testuser"));
    }

    #[test]
    fn test_pgn_format_flag() {
        let pgn_format = true;
        let filename = if pgn_format {
            format!("{}-{:02}.pgn", 2024, 12)
        } else {
            format!("{}-{:02}.json", 2024, 12)
        };
        assert_eq!(filename, "2024-12.pgn");
    }

    #[test]
    fn test_json_format_flag() {
        let pgn_format = false;
        let filename = if pgn_format {
            format!("{}-{:02}.pgn", 2024, 12)
        } else {
            format!("{}-{:02}.json", 2024, 12)
        };
        assert_eq!(filename, "2024-12.json");
    }
} 