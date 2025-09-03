use std::env;

use minigrep::{MiniGrepConfig, MiniGrepError};

pub fn read_args() -> Result<MiniGrepConfig, MiniGrepError> {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.len() < 2 {
        return Err(MiniGrepError::NotEnoughArgs);
    }
    let search_query = match args.get(1) {
        Some(query) => query,
        None => {
            return Err(MiniGrepError::InvalidSearchQuery);
        }
    };
    let file_path = match args.get(0) {
        Some(path) => path,
        None => {
            return Err(MiniGrepError::InvalidFilePath);
        }
    };

    let ignore_case = env::var("IGNORE_CASE").is_ok();

    if search_query.is_empty() {
        return Err(MiniGrepError::EmptySearchQuery);
    }

    if file_path.is_empty() {
        return Err(MiniGrepError::EmptyFilePath);
    }

    let mini_grep_args = MiniGrepConfig::new(search_query, file_path, ignore_case);

    Ok(mini_grep_args)
}
