# Chess.com Game Archive Downloader

A Rust command-line tool to download Chess.com user game archives using the official Chess.com API.

## Features

- Download all available game archives for a user
- Download specific month/year archives
- Support for both JSON and PGN formats
- Concurrent downloads with progress tracking
- Resume capability (skips existing files)
- List available archives without downloading

## Installation

1. Clone this repository
2. Build the project:
   ```bash
   cargo build --release
   ```
3. The binary will be available at `target/release/chess-archiver`

## Usage

### Basic Commands

List available archives for a user:
```bash
./chess-archiver --username "erik"
```

Download all archives for a user:
```bash
./chess-archiver --username "erik" --all
```

Download a specific month:
```bash
./chess-archiver --username "erik" --year 2023 --month 12
```

Download in PGN format:
```bash
./chess-archiver --username "erik" --all --pgn
```

### Command Line Options

- `-u, --username <USERNAME>`: Chess.com username (required)
- `-o, --output-dir <DIR>`: Output directory (default: `./archives`)
- `-p, --pgn`: Download in PGN format instead of JSON
- `-y, --year <YEAR>`: Specific year to download
- `-m, --month <MONTH>`: Specific month to download (1-12)
- `-a, --all`: Download all available archives
- `-h, --help`: Show help information
- `-V, --version`: Show version information

### Examples

Download all archives for user "erik" in JSON format:
```bash
./chess-archiver --username erik --all
```

Download all archives for user "erik" in PGN format:
```bash
./chess-archiver --username erik --all --pgn
```

Download only December 2023 for user "erik":
```bash
./chess-archiver --username erik --year 2023 --month 12
```

Download to a custom directory:
```bash
./chess-archiver --username erik --all --output-dir /path/to/chess/archives
```

## Output Structure

The tool creates the following directory structure:
```
output_dir/
└── username/
    ├── 2023-01.json
    ├── 2023-02.json
    ├── 2023-03.pgn
    └── ...
```

## API Endpoints Used

The tool uses the following Chess.com API endpoints:
- `GET /pub/player/{username}/games/archives` - Get available archive months
- `GET /pub/player/{username}/games/{year}/{month}` - Get games for specific month (JSON)
- `GET /pub/player/{username}/games/{year}/{month}/pgn` - Get games for specific month (PGN)

## Features

- **Concurrent Downloads**: Downloads multiple archives simultaneously (limited to 5 concurrent requests)
- **Progress Tracking**: Shows download progress with a progress bar
- **Resume Capability**: Skips files that already exist
- **Error Handling**: Continues downloading even if some archives fail
- **Rate Limiting**: Built-in concurrency limits to respect API limits

## Dependencies

- `reqwest`: HTTP client for API requests
- `tokio`: Async runtime
- `serde`: JSON serialization/deserialization
- `clap`: Command-line argument parsing
- `anyhow`: Error handling
- `futures`: Async stream processing
- `indicatif`: Progress bars
- `chrono`: Date/time handling

## License

This project is open source and available under the MIT License. 
