use cli_app_minigrep::Config;
use std::env;
use std::process;

fn main() {
    let args: Vec<String> = env::args().collect();

    let config = Config::build(&args).unwrap_or_else(|err| {
        eprintln!("Failed to parse arguments: {err}");
        process::exit(1);
    });

    println!("args: {args:#?}");
    println!(
        "Searching for \"{query}\" in file \"{filename}\"",
        query = config.query,
        filename = config.filename
    );

    if let Err(e) = cli_app_minigrep::run(&config) {
        eprintln!("Application error: {e}");
        process::exit(1);
    }
}
