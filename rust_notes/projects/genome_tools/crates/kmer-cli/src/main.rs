//! `kmers`: count the most common k-mers in a FASTA file.
#![forbid(unsafe_code)]

use anyhow::{Context, Result, bail};
use clap::Parser;
use std::io::{BufRead, BufReader};
use tracing::{debug, info, warn};

/// Count the most common k-mers in a FASTA file.
#[derive(Parser, Debug)]
#[command(version, about)]
struct Args {
    /// FASTA file to read ("-" for standard input)
    input: String,
    /// k-mer length (1 to 32)
    #[arg(short, long, default_value_t = 11)]
    k: usize,
    /// how many k-mers to print
    #[arg(short, long, default_value_t = 10)]
    top: usize,
    /// log as JSON lines (for log collectors) instead of plain text
    #[arg(long)]
    json_logs: bool,
}

fn main() -> Result<()> {
    let args = Args::parse();
    init_logging(args.json_logs);

    if !(1..=32).contains(&args.k) {
        bail!("k must be between 1 and 32, got {}", args.k);
    }
    let reader: Box<dyn BufRead> = if args.input == "-" {
        Box::new(BufReader::new(std::io::stdin()))
    } else {
        let file =
            std::fs::File::open(&args.input).with_context(|| format!("opening {}", args.input))?;
        Box::new(BufReader::new(file))
    };

    let mut seq = Vec::new();
    let mut records = 0;
    for line in reader.lines() {
        let line = line.context("reading input")?;
        if line.starts_with('>') {
            records += 1;
            debug!(header = %line, "record");
            seq.push(b'N'); // keep k-mers from spanning two records
        } else {
            seq.extend(line.trim().bytes().map(|b| b.to_ascii_uppercase()));
        }
    }
    if records == 0 {
        warn!("no FASTA headers found; treating the input as one sequence");
    }
    info!(records, bases = seq.len(), k = args.k, "counting");

    for (kmer, n) in kmer_core::top_kmers(&seq, args.k, args.top) {
        println!("{kmer}\t{n}");
    }
    Ok(())
}

/// Logs go to standard error, so they never mix with the results on standard output.
/// The level comes from RUST_LOG (for example RUST_LOG=debug), defaulting to info.
fn init_logging(json: bool) {
    let filter =
        tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into());
    let builder = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_writer(std::io::stderr);
    if json {
        builder.json().init();
    } else {
        builder.init();
    }
}
