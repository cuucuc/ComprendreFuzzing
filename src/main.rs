mod executor;
mod shm;

use executor::{ExitKind, Executor};

use std::fs;
use std::io;
use std::path::PathBuf;
use std::process;

const USAGE: &str = "usage : minifuzz -i <graines> -- <cible> [args...] @@";

struct Config {
    input_dir: PathBuf,
    target: Vec<String>,
}

fn parse_args(args: &[String]) -> Option<Config> {
    let mut input_dir = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-i" => input_dir = args.get(i + 1).map(PathBuf::from),
            "--" => break,
            _ => return None,
        }
        i += 2;
    }
    let target = args.get(i + 1..)?.to_vec();
    if target.is_empty() || !target.iter().any(|a| a == "@@") {
        return None;
    }
    Some(Config { input_dir: input_dir?, target })
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(config) = parse_args(&args) else {
        eprintln!("{USAGE}");
        process::exit(2);
    };
    if let Err(e) = run(&config) {
        eprintln!("\nerreur : {e}");
        process::exit(1);
    }
}

fn run(config: &Config) -> io::Result<()> {
    let mut executor = Executor::new(&config.target)?;

    for entry in fs::read_dir(&config.input_dir)? {
        let path = entry?.path();
        let input = fs::read(&path)?;
        let kind = executor.run(&input)?;
        let edges = executor.map().iter().skip(1).filter(|&&b| b != 0).count();
        match kind {
            ExitKind::Ok => println!("{} : fin normale, {edges} arêtes", path.display()),
            ExitKind::Crash(sig) => println!("{} : crash, signal {sig}", path.display()),
            ExitKind::Timeout => println!("{} : délai dépassé", path.display()),
        }
    }
    Ok(())
}
