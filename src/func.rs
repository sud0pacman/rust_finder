use std::error::Error;
use crate::config::Config;
use std::io::{BufReader, prelude::*};
use std::fs::File;

pub fn run(config: Config) -> Result<(), Box<dyn Error>> {
    let file = File::open(config.file_name)?;
    let mut buf_reader = BufReader::new(file);

    let mut line = String::new();
    while buf_reader.read_line(&mut line)? > 0 {
        let res = if config.case_sensitive == "yes" {
            search_by_sensitivity(&config.query, &line)
        } else {
            search(&config.query, &line)
        };

        if res.len() > 0 {
            println!("bu yerdan topildi - {:?}", res);
        }

        line.clear();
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