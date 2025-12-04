use std::fs::read_to_string;
use std::error::Error;
use crate::config::Config;

pub fn run(config: Config) -> Result<(), Box<dyn Error>> {
    let contents = read_to_string(config.file_name)?;

    if contents.is_empty() {
        println!("fayl bo'sh");
    } else {
        let results = if config.case_sensitive == "yes" {
            search_by_sensitivity(&config.query, &contents)
        } else {
            search(&config.query, &contents)
        };

        if results.len() == 0 {
            println!("{} so'zi topilmadi", config.query);
        } else {
            println!("bu yerdan topildi - {:?}", results);
        }
    }

    

    return Ok(());
}

pub fn search<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    let mut results = Vec::new();

    for line in contents.lines() {
        if line.contains(query) {
            results.push(line);
        }
    }

    return  results;
}

pub fn search_by_sensitivity<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    let mut results: Vec<&str> = Vec::new();
    let query = &query.to_lowercase();

    for line in contents.lines() {
        if line.to_lowercase().contains(query) {
            results.push(line);
        }
    }

    return  results;
}