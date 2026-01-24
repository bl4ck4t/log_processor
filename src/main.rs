use std::{collections::HashMap, fs::File, io::{self, BufRead, BufReader}, sync::{Arc, Mutex}, thread};

#[derive(Debug, Eq, PartialEq, Hash)]
enum LogLevel {
    Info,
    Warn,
    Error,
}

fn main() -> io::Result<()>{

    let file = File::open("test.log")?;
    let reader = BufReader::new(file);

    //let counts = count_log_level(reader.lines().flatten());
    let counts = count_log_levels_parallel(reader.lines().flatten());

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

fn count_log_levels_parallel<I> (lines: I) -> HashMap<LogLevel, usize>
where 
I:IntoIterator,
I::Item: AsRef<str>,
{
    let counts = Arc::new(Mutex::new(HashMap::new()));
    let mut handles = Vec::new();

    for line in lines {

        let counts = Arc::clone(&counts);
        let line = line.as_ref().to_owned();

        let handle = thread::spawn(move || {
            
            if let Some(level) = parse_log_level(&line) {
                let mut map = counts.lock().unwrap();
                *map.entry(level).or_insert(0) += 1;
            }
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }


    Arc::try_unwrap(counts)
        .expect("Arc reference count remained")
        .into_inner()
        .unwrap()
}
