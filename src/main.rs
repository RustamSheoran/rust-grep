use std::env;
use std::fs::File;
use std::io::{self, BufRead, BufReader};

fn main() {
    if let Err(error) = run() {
        eprintln!("Error: {}", error);
    }
}

fn run() -> Result<(), String> {
    let arguments: Vec<String> = env::args().collect();
    if arguments.len() < 3 {
        return Err(format!(
            "missing arguments\nUsage: {} <search_query> <file_path>",
            arguments.first().map(String::as_str).unwrap_or("grep")
        ));
    }
    let search_query = &arguments[1];
    let file_path = &arguments[2];
    let file = File::open(file_path)
        .map_err(|error| format!("could not open file '{}': {}", file_path, error))?;
    let reader = BufReader::new(file);
    let matching_lines = search(search_query, reader)
        .map_err(|error| format!("could not read file '{}': {}", file_path, error))?;
    for line in matching_lines {
        println!("{}", line);
    }
    Ok(())
}
fn search(search_query: &str, reader: impl BufRead) -> io::Result<Vec<String>> {
    let mut matching_lines = Vec::new();
    for line_result in reader.lines() {
        let line = line_result?;
        if line.contains(search_query) {
            matching_lines.push(line);
        }
    }
    Ok(matching_lines)
}
