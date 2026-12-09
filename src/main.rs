
use reqwest::blocking::Client;
use std::env;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::time::Duration;
use url::Url;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();

    let mut domain = String::new();
    let mut wordlist = String::new();

    let mut i = 1;

    while i < args.len() {
        match args[i].as_str() {
            "-d" if i + 1 < args.len() => {
                domain = args[i + 1].clone();
                i += 2;
            }
            "-w" if i + 1 < args.len() => {
                wordlist = args[i + 1].clone();
                i += 2;
            }
            _ => {
                println!("Usage: pathfinder.exe -d <URL> -w <wordlist>");
                return Ok(());
            }
        }
    }

    if domain.is_empty() || wordlist.is_empty() {
        println!("Usage: pathfinder.exe -d <URL> -w <wordlist>");
        return Ok(());
    }

    let mut base = Url::parse(&domain)?;

    let host = base.host_str().unwrap_or("");

//    if !matches!(host, "localhost" | "127.0.0.1" | "[::1]" | "::1") {
//        eprintln!("Error: This demonstration only supports localhost.");
//        return Ok(());
//    }

    if !matches!(base.scheme(), "http" | "https") {
        eprintln!("Error: Only HTTP and HTTPS are supported.");
        return Ok(());
    }

    base.set_query(None);
    base.set_fragment(None);

    let client = Client::builder()
        .timeout(Duration::from_secs(5))
        .redirect(reqwest::redirect::Policy::none())
        .build()?;

    let file = File::open(&wordlist)?;
    let reader = BufReader::new(file);

    let mut checked = 0;
    let mut found = 0;

    println!("\nPathFinder - Local Demo");
    println!("Target: {}", base);
    println!("------------------------------");

    for line in reader.lines() {
        let path = line?;
        let path = path.trim();

        if path.is_empty() || path.starts_with('#') {
            continue;
        }

        // Accept relative paths only.
        let clean_path = path.trim_start_matches('/');

        if clean_path.contains("..")
            || clean_path.contains('\\')
            || clean_path.contains('?')
            || clean_path.contains('#')
            || clean_path.contains(':')
        {
            continue;
        }

        let mut target = base.clone();

        let joined = match target.join(clean_path) {
            Ok(url) => url,
            Err(_) => continue,
        };

        // Ensure the resulting URL remains on the original origin.
        if joined.origin() != base.origin() {
            continue;
        }

        checked += 1;

        match client.get(joined.clone()).send() {
            Ok(response) => {
                let status = response.status();

                println!("[{}] {}", status.as_u16(), joined.path());

                if status.is_success() {
                    found += 1;
                }
            }
            Err(error) => {
                println!("[ERROR] {} - {}", joined.path(), error);
            }
        }
    }

    println!("\n------------------------------");
    println!("Finished!");
    println!("Paths checked: {}", checked);
    println!("Successful responses: {}", found);

    Ok(())
}
