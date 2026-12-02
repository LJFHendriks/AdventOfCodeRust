use std::fs;
use std::path::Path;

const SESSION_FILE: &str = ".aoc_session";
const USER_AGENT: &str = "github.com/LJFHendriks/AdventOfCodeRust";

/// Returns the puzzle input for e.g. `("year2026", "day01")`.
/// Reads `input/year2026/day01.txt` if it exists, otherwise downloads it
/// from adventofcode.com and saves it there.
pub fn get_input(year: &str, day: &str) -> String {
    let path = format!("input/{year}/{day}.txt");
    if Path::new(&path).exists() {
        return fs::read_to_string(&path).unwrap_or_else(|e| panic!("Could not read {path}: {e}"));
    }

    let session = read_session();
    let year_num: u32 = parse_number(year, "year");
    let day_num: u32 = parse_number(day, "day");
    let url = format!("https://adventofcode.com/{year_num}/day/{day_num}/input");

    let input = download(&url, &session).trim().trim().to_string();

    fs::create_dir_all(format!("input/{year}"))
        .unwrap_or_else(|e| panic!("Could not create input/{year}: {e}"));
    fs::write(&path, &input).unwrap_or_else(|e| panic!("Could not write {path}: {e}"));
    println!("Downloaded {url} to {path}");

    input
}

fn read_session() -> String {
    let session = fs::read_to_string(SESSION_FILE).unwrap_or_else(|_| {
        panic!(
            "No session cookie found. Log in on adventofcode.com, copy the value of the \
             'session' cookie from your browser and save it in {SESSION_FILE} in the project root."
        )
    });
    let session = session.trim().to_string();
    if session.is_empty() {
        panic!("{SESSION_FILE} is empty; paste your adventofcode.com session cookie into it.");
    }
    session
}

fn parse_number(value: &str, prefix: &str) -> u32 {
    value
        .strip_prefix(prefix)
        .and_then(|n| n.parse().ok())
        .unwrap_or_else(|| panic!("Expected something like '{prefix}01', got '{value}'"))
}

fn download(url: &str, session: &str) -> String {
    let response = ureq::get(url)
        .header("Cookie", &format!("session={session}"))
        .header("User-Agent", USER_AGENT)
        .call();

    match response {
        Ok(mut response) => response
            .body_mut()
            .read_to_string()
            .unwrap_or_else(|e| panic!("Could not read response from {url}: {e}")),
        Err(ureq::Error::StatusCode(404)) => {
            panic!("{url} returned 404: this puzzle is not unlocked yet.")
        }
        Err(ureq::Error::StatusCode(code @ (400 | 500))) => panic!(
            "{url} returned {code}: your session cookie in {SESSION_FILE} is probably invalid or expired."
        ),
        Err(ureq::Error::StatusCode(code)) => panic!("{url} returned unexpected status {code}"),
        Err(e) => panic!("Could not download {url}: {e}"),
    }
}
