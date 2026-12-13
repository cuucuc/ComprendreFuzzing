mod corpus;
mod coverage;
mod executor;
mod havoc;
mod rng;
mod shm;

use corpus::Corpus;
use coverage::{classify, VirginMap};
use executor::{ExitKind, Executor};
use rng::Rng;
use shm::MAP_SIZE;

use std::fs;
use std::io::{self, Write};
use std::path::PathBuf;
use std::process;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

const ENERGY: usize = 256;

const USAGE: &str = "usage : minifuzz -i <graines> -o <sortie> [-s graine] [--no-feedback] -- <cible> [args...] @@";

struct Config {
    input_dir: PathBuf,
    output_dir: PathBuf,
    seed: u64,
    feedback: bool,
    target: Vec<String>,
}

fn parse_args(args: &[String]) -> Option<Config> {
    let mut input_dir = None;
    let mut output_dir = None;
    let mut seed = None;
    let mut feedback = true;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-i" => input_dir = args.get(i + 1).map(PathBuf::from),
            "-o" => output_dir = args.get(i + 1).map(PathBuf::from),
            "-s" => seed = args.get(i + 1)?.parse().ok(),
            "--no-feedback" => {
                feedback = false;
                i += 1;
                continue;
            }
            "--" => break,
            _ => return None,
        }
        i += 2;
    }
    let target = args.get(i + 1..)?.to_vec();
    if target.is_empty() || !target.iter().any(|a| a == "@@") {
        return None;
    }
    let seed = seed.unwrap_or_else(|| SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos() as u64);
    Some(Config { input_dir: input_dir?, output_dir: output_dir?, seed, feedback, target })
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
    eprintln!("minifuzz : graine aléatoire = {} (rejouer avec -s {})", config.seed, config.seed);
    eprintln!("minifuzz : retour de couverture {}", if config.feedback { "activé" } else { "DÉSACTIVÉ" });

    let crash_dir = config.output_dir.join("crashes");
    fs::create_dir_all(&crash_dir)?;

    let mut executor = Executor::new(&config.target)?;
    let mut rng = Rng::new(config.seed);
    let mut corpus = Corpus::new();
    let mut virgin = VirginMap::new(MAP_SIZE);
    let mut crash_virgin = VirginMap::new(MAP_SIZE);
    let mut trace = vec![0u8; MAP_SIZE];

    for entry in fs::read_dir(&config.input_dir)? {
        let seed = fs::read(entry?.path())?;
        executor.run(&seed)?;
        trace.copy_from_slice(executor.map());
        classify(&mut trace);
        virgin.update(&trace);
        corpus.add(seed);
    }
    eprintln!("minifuzz : {} graine(s), {} arêtes au départ", corpus.len(), virgin.edges_seen());

    let start = Instant::now();
    let mut last_print = Instant::now();
    let (mut execs, mut crashes, mut hangs) = (0u64, 0u64, 0u64);

    loop {
        let parent = corpus.next();
        let base = corpus.get(parent).data.clone();

        for _ in 0..ENERGY {
            let mut input = base.clone();
            havoc::havoc(&mut input, &mut rng);

            let kind = executor.run(&input)?;
            execs += 1;
            trace.copy_from_slice(executor.map());
            classify(&mut trace);

            match kind {
                ExitKind::Crash(sig) => {
                    if crash_virgin.update(&trace) {
                        let name = format!("id_{crashes:06},sig_{sig:02}");
                        fs::write(crash_dir.join(&name), &input)?;
                        crashes += 1;
                        eprintln!(
                            "\nnouveau crash : signal {sig}, après {execs} exécutions et {:.1} s → crashes/{name}",
                            start.elapsed().as_secs_f64()
                        );
                    }
                }
                ExitKind::Timeout => hangs += 1,
                ExitKind::Ok => {
                    if virgin.update(&trace) && config.feedback {
                        corpus.add(input);
                    }
                }
            }

            if last_print.elapsed().as_secs() >= 1 {
                let elapsed = start.elapsed().as_secs_f64();
                eprint!(
                    "\r[{elapsed:>6.0}s] execs {execs:>9} | {:>5.0}/s | corpus {:>4} | arêtes {:>5} | crashs {crashes} | hangs {hangs}   ",
                    execs as f64 / elapsed,
                    corpus.len(),
                    virgin.edges_seen(),
                );
                let _ = io::stderr().flush();
                last_print = Instant::now();
            }
        }
    }
}
