use std::{collections::HashMap, fs::File, io::{self, BufRead, BufReader}};

#[derive(Debug, Eq, PartialEq, Hash)]
enum LogLevel {
    Info,
    Warn,
    Error,
}

fn main() -> io::Result<()>{

    let file = File::open("test.log")?;
    let reader = BufReader::new(file);

    let counts = count_log_level(reader.lines().flatten());

    for (level, count) in counts {
        println!("{:?}: {}", level, count)
    }

    Ok(())
}

fn parse_log_level(line: &str) -> Option<LogLevel> {
    if line.starts_with("INFO") {
        Some(LogLevel::Info)
    } else if line.starts_with("WARN") {
        Some(LogLevel::Warn)
    } else if line.starts_with("ERROR") {
        Some(LogLevel::Error)
    } else {
        None
    }
}

fn count_log_level<I> (lines: I) -> HashMap<LogLevel, usize>
where 
I: IntoIterator,
I::Item: AsRef<str>
{
    let mut counts = HashMap::new();

    for line in lines {
        if let Some(level) = parse_log_level(line.as_ref()) {
            *counts.entry(level).or_insert(0) += 1;
        }
    }
    counts
}