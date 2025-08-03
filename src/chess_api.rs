use serde::{Deserialize, Serialize};
use anyhow::Result;
use reqwest::Client;

const BASE_URL: &str = "https://api.chess.com/pub";

#[derive(Debug, Deserialize)]
pub struct PlayerArchives {
    pub archives: Vec<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Game {
    pub url: String,
    pub pgn: String,
    pub time_control: String,
    pub end_time: u64,
    pub rated: bool,
    pub fen: String,
    pub time_class: String,
    pub rules: String,
    pub white: Player,
    pub black: Player,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Player {
    pub rating: u32,
    pub result: String,
    pub username: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct MonthlyGames {
    pub games: Vec<Game>,
}

pub struct ChessApi {
    client: Client,
}

impl ChessApi {
    pub fn new() -> Self {
        let client = Client::builder()
            .user_agent("chess-archiver/0.1.0")
            .build()
            .unwrap_or_else(|_| Client::new());
        
        Self { client }
    }

    pub async fn get_player_archives(&self, username: &str) -> Result<PlayerArchives> {
        let url = format!("{}/player/{}/games/archives", BASE_URL, username);
        let response = self.client.get(&url).send().await?;
        
        if !response.status().is_success() {
            anyhow::bail!("Failed to fetch archives: {}", response.status());
        }
        
        let archives: PlayerArchives = response.json().await?;
        Ok(archives)
    }

    pub async fn get_monthly_games(&self, username: &str, year: u32, month: u8) -> Result<MonthlyGames> {
        let url = format!("{}/player/{}/games/{:04}/{:02}", BASE_URL, username, year, month);
        let response = self.client.get(&url).send().await?;
        
        if !response.status().is_success() {
            anyhow::bail!("Failed to fetch monthly games: {}", response.status());
        }
        
        let games: MonthlyGames = response.json().await?;
        Ok(games)
    }

    pub async fn get_monthly_pgn(&self, username: &str, year: u32, month: u8) -> Result<String> {
        let url = format!("{}/player/{}/games/{:04}/{:02}/pgn", BASE_URL, username, year, month);
        let response = self.client.get(&url).send().await?;
        
        if !response.status().is_success() {
            anyhow::bail!("Failed to fetch PGN: {}", response.status());
        }
        
        let pgn = response.text().await?;
        Ok(pgn)
    }

    pub fn parse_archive_url(&self, archive_url: &str) -> Option<(u32, u8)> {
        // URL format: https://api.chess.com/pub/player/username/games/YYYY/MM
        let parts: Vec<&str> = archive_url.split('/').collect();
        if parts.len() >= 2 {
            let month = parts.last()?.parse::<u8>().ok()?;
            let year = parts[parts.len() - 2].parse::<u32>().ok()?;
            return Some((year, month));
        }
        None
    }
} 

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_archive_url_valid() {
        let api = ChessApi::new();
        let url = "https://api.chess.com/pub/player/erik/games/2024/12";
        let result = api.parse_archive_url(url);
        assert_eq!(result, Some((2024, 12)));
    }

    #[test]
    fn test_parse_archive_url_invalid() {
        let api = ChessApi::new();
        let url = "https://api.chess.com/pub/player/erik/games/invalid";
        let result = api.parse_archive_url(url);
        assert_eq!(result, None);
    }

    #[test]
    fn test_parse_archive_url_malformed() {
        let api = ChessApi::new();
        let url = "not-a-url";
        let result = api.parse_archive_url(url);
        assert_eq!(result, None);
    }

    #[test]
    fn test_parse_archive_url_with_trailing_slash() {
        let api = ChessApi::new();
        let url = "https://api.chess.com/pub/player/erik/games/2024/12/";
        let result = api.parse_archive_url(url);
        // With trailing slash, the last part is empty, so it should fail
        assert_eq!(result, None);
    }

    #[test]
    fn test_parse_archive_url_single_digit_month() {
        let api = ChessApi::new();
        let url = "https://api.chess.com/pub/player/erik/games/2024/1";
        let result = api.parse_archive_url(url);
        assert_eq!(result, Some((2024, 1)));
    }
} 