use std::env;
use std::process;

use mini_grep_cli::Config;

fn main() {
    let args: Vec<String> = env::args().collect();
    let config = Config::build(&args).unwrap_or_else(|err| {
        eprintln!("Problem parsing arguments: {err}");
        process::exit(1);
    });

    println!(
        "Searching for '{}' in '{}' (ignore_case={})",
        config.query, config.file_path, config.ignore_case
    );
    println!("Implement `search` and `run` in src/lib.rs to complete this project.");
}
