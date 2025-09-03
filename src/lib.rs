#[derive(Debug)]
pub enum MiniGrepError {
    NotEnoughArgs,
    InvalidFilePath,
    EmptyFilePath,
    InvalidSearchQuery,
    EmptySearchQuery,
    FSError,
}

pub struct MiniGrepConfig {
    pub search_query: String,
    pub file_path: String,
    pub ignore_case: bool,
}

impl MiniGrepConfig {
    pub fn new(search_query: &str, file_path: &str, ignore_case: bool) -> Self {
        MiniGrepConfig {
            search_query: String::from(search_query),
            file_path: String::from(file_path),
            ignore_case,
        }
    }
}

pub fn search_case_sensitive<'a>(query: &'a str, content: &'a str) -> Vec<(usize, &'a str)> {
    content
        .lines()
        .enumerate()
        .filter(|(_i, line)| line.contains(query))
        .collect()
}

pub fn search_case_insensitive<'a>(query: &'a str, content: &'a str) -> Vec<(usize, &'a str)> {
    let query = query.to_lowercase();
    content
        .lines()
        .enumerate()
        .filter(|(_i, line)| line.to_lowercase().contains(&query))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_sensitive() {
        let query = "duct";
        let contents = "\
Rust:
safe, fast, productive.
Pick three.";

        assert_eq!(
            vec![(1, "safe, fast, productive.")],
            search_case_sensitive(query, contents)
        );
    }

    #[test]
    fn case_insensitive() {
        let query = "rUsT";
        let contents = "\
Rust:
safe, fast, productive.
Trust
Pick three.";

        assert_eq!(
            vec![(0, "Rust:"), (2, "Trust")],
            search_case_insensitive(query, contents)
        );
    }
}
