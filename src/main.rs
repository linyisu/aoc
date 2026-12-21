use std::{
    env,
    error::Error,
    fs,
    path::{Path, PathBuf},
    process::{Command, ExitCode},
};

use clap::{Parser, Subcommand};
use scraper::{Html, Selector};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

#[derive(Parser)]
#[command(version, about = "Advent of Code helper")]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Create today's solution module and download its input
    New { day: Option<u8> },
    /// Download the input and examples for a day
    Fetch { day: u8 },
    /// Run a day's solution with its input
    Run { day: u8 },
    /// Run tests for a day's solution
    Test { day: Option<u8> },
}

#[derive(Clone, Copy)]
struct Config {
    year: u16,
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn cargo_command() -> Command {
    let mut command = Command::new("cargo");
    // Build scripts such as ring track these variables. Inheriting the helper's
    // package metadata invalidates their cache on every nested Cargo invocation.
    for key in [
        "CARGO_MANIFEST_DIR",
        "CARGO_PKG_NAME",
        "CARGO_PKG_VERSION_MAJOR",
        "CARGO_PKG_VERSION_MINOR",
        "CARGO_PKG_VERSION_PATCH",
        "CARGO_PKG_VERSION_PRE",
    ] {
        command.env_remove(key);
    }
    command
}

fn run() -> Result<()> {
    let cli = Cli::parse();
    let config = load_config()?;

    match cli.command.unwrap_or(Commands::New { day: None }) {
        Commands::New { day } => {
            let day = day.unwrap_or_else(today_day);
            validate_day(day)?;
            fetch_day(config, day)?;
            let solution = solution_path(day);
            if !solution.exists() {
                write_new_solution(&solution, day)?;
                println!("Created {}", solution.display());
            } else {
                println!("Solution already exists at {}", solution.display());
            }
        }
        Commands::Fetch { day } => {
            validate_day(day)?;
            fetch_day(config, day)?;
        }
        Commands::Run { day } => {
            validate_day(day)?;
            let input = input_path(day);
            if !input.exists() {
                fetch_day(config, day)?;
            }
            let status = cargo_command()
                .args(["run", "--bin", &format!("day_{day:02}")])
                .status()?;
            if !status.success() {
                return Err(format!("solution exited with {status}").into());
            }
        }
        Commands::Test { day } => {
            let mut command = cargo_command();
            command.arg("test");
            if let Some(day) = day {
                validate_day(day)?;
                command.args(["--bin", &format!("day_{day:02}")]);
            }
            command.args(["--", "--nocapture", "--test-threads=1"]);
            let status = command.status()?;
            if !status.success() {
                return Err(format!("tests exited with {status}").into());
            }
        }
    }
    Ok(())
}

fn load_config() -> Result<Config> {
    let path = Path::new("aoc.toml");
    if !path.exists() {
        fs::write(path, "year = 2026\n")?;
        println!("Created aoc.toml. Set year to the Advent of Code year you are solving.");
    }
    let contents = fs::read_to_string(path)?;
    let year = contents
        .lines()
        .filter_map(|line| line.split_once('='))
        .find(|(key, _)| key.trim() == "year")
        .and_then(|(_, value)| value.trim().parse().ok())
        .ok_or("aoc.toml must contain a valid `year = YYYY` entry")?;
    Ok(Config { year })
}

fn fetch_day(config: Config, day: u8) -> Result<()> {
    if Path::new(".env").exists() {
        dotenvy::from_path(".env")?;
    }
    let session = env::var("AOC_SESSION")
        .ok()
        .filter(|value| !value.trim().is_empty())
        .ok_or_else(|| "AOC_SESSION is not set. Set it in .env before fetching input")?;
    let base_url = env::var("AOC_BASE_URL").unwrap_or_else(|_| "https://adventofcode.com".into());
    let base_url = base_url.trim_end_matches('/');
    fetch_day_from(config, day, base_url, &session, Path::new("."))
}

fn fetch_day_from(
    config: Config,
    day: u8,
    base_url: &str,
    session: &str,
    root: &Path,
) -> Result<()> {
    let client = reqwest::blocking::Client::builder()
        .user_agent("aoc-2026 helper (personal use)")
        .build()?;

    let input = root.join(input_path(day));
    if !input.exists() {
        let url = format!("{base_url}/{}/day/{day}/input", config.year);
        let response = client
            .get(url)
            .header(reqwest::header::COOKIE, format!("session={session}"))
            .send()?;
        let status = response.status();
        let body = response.text()?;
        if !status.is_success() {
            return Err(
                format!("input download failed with HTTP {status}: {}", body.trim()).into(),
            );
        }
        if body.trim_start().starts_with('<') {
            return Err("input download returned HTML. Check AOC_SESSION and aoc.toml".into());
        }
        fs::create_dir_all(root.join("inputs"))?;
        fs::write(&input, body)?;
        println!("Downloaded {}", input.display());
    } else {
        println!("Input already exists at {}", input.display());
    }

    let examples_file = root.join(examples_path(day));
    if !examples_file.exists() {
        let url = format!("{base_url}/{}/day/{day}", config.year);
        let response = client
            .get(url)
            .header(reqwest::header::COOKIE, format!("session={session}"))
            .send()?;
        let status = response.status();
        let body = response.text()?;
        if !status.is_success() {
            return Err(format!("puzzle page download failed with HTTP {status}").into());
        }
        let examples = extract_examples(&body)?;
        if let Some(parent) = examples_file.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&examples_file, examples_module(&examples))?;
        println!(
            "Saved {} example(s) to {}",
            examples.iter().map(Vec::len).sum::<usize>(),
            examples_file.display()
        );
    }
    Ok(())
}

fn examples_module(parts: &[Vec<String>; 2]) -> String {
    let mut output = String::new();
    for (index, examples) in parts.iter().enumerate() {
        let part = index + 1;
        output.push_str(&format!("pub const PART{part}: &[(&str, &str)] = &[\n"));
        for example in examples {
            let input = raw_string_literal(example);
            output.push_str(&format!(r#"    ({input}, "TODO"),"#));
            output.push('\n');
        }
        output.push_str("];\n");
    }
    output
}

fn raw_string_literal(value: &str) -> String {
    for hashes in 0.. {
        let delimiter = format!("\"{}", "#".repeat(hashes));
        if !value.contains(&delimiter) {
            let marker = "#".repeat(hashes);
            return format!("r{marker}\"{value}\"{marker}");
        }
    }
    unreachable!()
}

fn extract_examples(page: &str) -> Result<[Vec<String>; 2]> {
    let document = Html::parse_document(page);
    let articles = Selector::parse("article")?;
    let code = Selector::parse("pre code")?;
    let mut parts = [Vec::new(), Vec::new()];
    for (examples, article) in parts.iter_mut().zip(document.select(&articles)) {
        *examples = article
            .select(&code)
            .map(|element| element.text().collect::<String>())
            .filter(|example| !example.trim().is_empty())
            .collect();
    }
    Ok(parts)
}

fn write_new_solution(path: &Path, day: u8) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, solution_template(day))?;
    Ok(())
}

fn solution_template(day: u8) -> String {
    format!(
        r#"use std::{{env, fs}};

fn main() {{
    let input = env::args().nth(1).unwrap_or_else(|| "{day}".to_string());
    let day = input.parse::<u8>().expect("day must be a number");
    let input = fs::read_to_string(format!("inputs/day_{{:02}}.txt", day))
        .expect("could not read input file");
    println!("Part 1: {{}}", part1(&input));
    println!("Part 2: {{}}", part2(&input));
}}

fn part1(input: &str) -> String {{
    todo!("solve day {day}, part 1")
}}

fn part2(input: &str) -> String {{
    todo!("solve day {day}, part 2")
}}

#[cfg(test)]
mod tests {{
    use super::*;
    mod examples {{
        include!(concat!(env!("CARGO_MANIFEST_DIR"), "/examples/day_{day:02}.rs"));
    }}

    #[test]
    fn part1_example() {{
        for (index, &(input, expected)) in examples::PART1.iter().enumerate() {{
            let actual = part1(input);
            println!("Part 1 example {{}}: {{}}", index + 1, actual);
            assert_eq!(actual, expected, "Part 1 example {{}}", index + 1);
        }}
    }}

    #[test]
    fn part2_example() {{
        for (index, &(input, expected)) in examples::PART2.iter().enumerate() {{
            let actual = part2(input);
            println!("Part 2 example {{}}: {{}}", index + 1, actual);
            assert_eq!(actual, expected, "Part 2 example {{}}", index + 1);
        }}
    }}
}}
"#
    )
}

fn today_day() -> u8 {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    // AoC days are conventionally selected in December. Default to day 1 outside that month.
    let unix_days = (now / 86_400) as i64;
    let (_, month, day) = civil_from_days(unix_days);
    if month == 12 {
        day.clamp(1, 25) as u8
    } else {
        1
    }
}

fn civil_from_days(days: i64) -> (i32, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let mut year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = mp + if mp < 10 { 3 } else { -9 };
    year += (month <= 2) as i64;
    (year as i32, month as u32, day as u32)
}

fn validate_day(day: u8) -> Result<()> {
    if (1..=25).contains(&day) {
        Ok(())
    } else {
        Err("day must be between 1 and 25".into())
    }
}

fn solution_path(day: u8) -> PathBuf {
    PathBuf::from(format!("src/bin/day_{day:02}.rs"))
}

fn input_path(day: u8) -> PathBuf {
    PathBuf::from(format!("inputs/day_{day:02}.txt"))
}

fn examples_path(day: u8) -> PathBuf {
    PathBuf::from(format!("examples/day_{day:02}.rs"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_multiple_code_examples_and_decodes_entities() {
        let page = r#"<article><pre><code>A &amp; B
line 2
</code></pre><pre><code>second</code></pre></article><article><pre><code>42
</code></pre></article>"#;
        let [part1, part2] = extract_examples(page).unwrap();
        assert_eq!(part1, ["A & B\nline 2\n", "second"]);
        assert_eq!(part2, ["42\n"]);
    }

    #[test]
    fn generated_solution_points_at_example_file() {
        let template = solution_template(7);
        assert!(template.contains("day_07.rs"));
        assert!(template.contains("fn part1_example()"));
        assert!(template.contains("fn part2_example()"));
    }

    #[test]
    fn generated_solution_and_example_module_compile() {
        let root = std::env::temp_dir().join(format!("aoc-template-test-{}", std::process::id()));
        let source = root.join("src/bin/day_07.rs");
        let examples = root.join("examples/day_07.rs");
        let output = root.join("day_07_tests");
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(source.parent().unwrap()).unwrap();
        fs::create_dir_all(examples.parent().unwrap()).unwrap();
        fs::write(&source, solution_template(7)).unwrap();
        fs::write(
            &examples,
            examples_module(&[vec!["sample\n".to_string()], vec![]]),
        )
        .unwrap();
        let status = Command::new("rustc")
            .args(["--test"])
            .arg(&source)
            .arg("--emit=metadata")
            .arg("-o")
            .arg(output)
            .env("CARGO_MANIFEST_DIR", &root)
            .status()
            .unwrap();
        let _ = fs::remove_dir_all(root);
        assert!(status.success());
    }

    #[test]
    fn examples_module_is_valid_rust_and_preserves_raw_content() {
        let examples = vec!["line 1\n\"#marker\"\n".to_string(), "two".to_string()];
        let module = examples_module(&[examples, vec![]]);
        assert!(module.contains("r##\"line 1\n\"#marker\"\n\"##"));
        assert!(module.contains("r\"two\""));
    }

    #[test]
    fn rejects_days_outside_calendar() {
        assert!(validate_day(1).is_ok());
        assert!(validate_day(25).is_ok());
        assert!(validate_day(0).is_err());
    }

    #[test]
    fn fetch_workflow_downloads_input_and_generates_solution_examples() {
        use std::{
            io::{Read, Write},
            net::TcpListener,
            sync::{Arc, Mutex},
            thread,
        };

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let requests = Arc::new(Mutex::new(Vec::new()));
        let captured = Arc::clone(&requests);
        let server = thread::spawn(move || {
            for (status, body) in [
                ("200 OK", "123\n456\n"),
                (
                    "200 OK",
                    "<article><pre><code>1 2 3\n</code></pre></article>",
                ),
            ] {
                let (mut stream, _) = listener.accept().unwrap();
                let mut request = [0; 2048];
                let count = stream.read(&mut request).unwrap();
                captured
                    .lock()
                    .unwrap()
                    .push(String::from_utf8_lossy(&request[..count]).into_owned());
                write!(
                    stream,
                    "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                )
                .unwrap();
            }
        });

        let root = std::env::temp_dir().join(format!("aoc-fetch-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("src/bin")).unwrap();
        write_new_solution(&root.join(solution_path(1)), 1).unwrap();
        fetch_day_from(
            Config { year: 2026 },
            1,
            &format!("http://{address}"),
            "test-session",
            &root,
        )
        .unwrap();
        server.join().unwrap();

        assert_eq!(
            fs::read_to_string(root.join(input_path(1))).unwrap(),
            "123\n456\n"
        );
        assert_eq!(
            fs::read_to_string(root.join(examples_path(1))).unwrap(),
            r#"pub const PART1: &[(&str, &str)] = &[
    (r"1 2 3
", "TODO"),
];
pub const PART2: &[(&str, &str)] = &[
];
"#
        );
        let requests = requests.lock().unwrap();
        assert!(requests[0].starts_with("GET /2026/day/1/input HTTP/1.1"));
        assert!(
            requests[0]
                .to_ascii_lowercase()
                .contains("cookie: session=test-session")
        );
        assert!(requests[1].starts_with("GET /2026/day/1 HTTP/1.1"));
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn existing_input_is_preserved_and_does_not_require_a_second_request() {
        use std::{
            io::{Read, Write},
            net::TcpListener,
            thread,
        };

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut request = [0; 2048];
            let _ = stream.read(&mut request).unwrap();
            let body = "<article><pre><code>sample\n</code></pre></article>";
            write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            )
            .unwrap();
        });

        let root = std::env::temp_dir().join(format!("aoc-existing-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("inputs")).unwrap();
        fs::write(root.join(input_path(1)), "keep this input\n").unwrap();
        fetch_day_from(
            Config { year: 2026 },
            1,
            &format!("http://{address}"),
            "test-session",
            &root,
        )
        .unwrap();
        server.join().unwrap();
        assert_eq!(
            fs::read_to_string(root.join(input_path(1))).unwrap(),
            "keep this input\n"
        );
        let _ = fs::remove_dir_all(root);
    }
}
