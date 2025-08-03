use clap::Parser;
use anyhow::Result;

mod chess_api;
mod downloader;

#[derive(Parser)]
#[command(name = "chess-archiver")]
#[command(about = "Download Chess.com user game archives")]
#[command(version)]
pub struct Args {
    /// Chess.com username
    #[arg(short, long)]
    username: String,

    /// Output directory for downloaded archives
    #[arg(short, long, default_value = "./archives")]
    output_dir: String,

    /// Download PGN format instead of JSON
    #[arg(short, long)]
    pgn: bool,

    /// Specific year to download (optional)
    #[arg(short, long)]
    year: Option<u32>,

    /// Specific month to download (optional, 1-12)
    #[arg(short, long)]
    month: Option<u8>,

    /// Download all available archives
    #[arg(short, long)]
    all: bool,
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();
    
    println!("Chess.com Game Archive Downloader");
    println!("Username: {}", args.username);
    println!("Output directory: {}", args.output_dir);
    
    let downloader = downloader::ChessArchiveDownloader::new(&args.username, &args.output_dir);
    
    if let (Some(year), Some(month)) = (args.year, args.month) {
        // Download specific month
        downloader.download_month(year, month, args.pgn).await?;
    } else if args.all {
        // Download all available archives
        downloader.download_all_archives(args.pgn).await?;
    } else {
        // List available archives
        downloader.list_archives().await?;
    }
    
    Ok(())
} 