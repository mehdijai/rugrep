mod cli;

use std::{error::Error, fs};

use self::cli::read_args;

fn main() {
    match app() {
        Err(error) => {
            eprintln!("Error occurred: {:#?}", error);
        }
        _ => {}
    }
}

fn app() -> Result<(), minigrep::MiniGrepError> {
    let minigrep_config: minigrep::MiniGrepConfig = read_args()?;

    let content =
        read_file(&minigrep_config.file_path).map_err(|_e| minigrep::MiniGrepError::FSError)?;

    let search_results = if minigrep_config.ignore_case {
        minigrep::search_case_insensitive(&minigrep_config.search_query, &content)
    } else {
        minigrep::search_case_sensitive(&minigrep_config.search_query, &content)
    };

    println!("Matches found ({}):", search_results.len());
    println!("");
    for (i, line) in search_results {
        println!("🟩 Line {}: {}", i + 1, line)
    }

    Ok(())
}

fn read_file(file_path: &str) -> Result<String, Box<dyn Error>> {
    let file_content = fs::read_to_string(file_path)?;

    Ok(file_content)
}
