// Phase 5 — CLI entry point using clap
//
// Learning concepts:
// - `clap` derive macros: define CLI args as Rust structs
// - `#[tokio::main]`: make main an async function
// - `tracing`: structured logging (replaces println! for diagnostics)
// - Subcommands: different commands with their own arguments

use clap::{Parser, Subcommand};
use dataflow_cli::{
    error::DataError,
    print_table, sample_records,
    sources::{self, DataSource},
    stats, transform,
};
use indicatif::{ProgressBar, ProgressStyle};
use std::time::Duration;
use tracing::info;

// ─── CLI argument definition ─────────────────────────────────────────────────
//
// `#[derive(Parser)]` generates all the argument-parsing code automatically.
// clap reads the doc comments (`///`) and uses them as --help text.

/// dataflow-cli — a fast, parallel data pipeline tool.
///
/// Reads records from CSV, JSON, or HTTP sources and transforms them.
/// Built as a Rust learning project (zero to hero).
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Cli {
    /// The data source: a .csv file, .json file, or http(s):// URL.
    /// Defaults to built-in sample data if omitted.
    #[arg(short, long)]
    source: Option<String>,

    /// Output format: "table" (default) or "json".
    #[arg(short, long, default_value = "table")]
    output: String,

    #[command(subcommand)]
    command: Commands,
}

/// The available subcommands.
#[derive(Subcommand, Debug)]
enum Commands {
    /// List all records from the source.
    List,

    /// Show count, min, max, and average of the value field.
    Stats,

    /// Filter records by a minimum value threshold.
    Filter {
        /// Keep only records with value >= this number.
        #[arg(long)]
        min_value: f64,

        /// Also keep only records with value <= this number (optional).
        #[arg(long)]
        max_value: Option<f64>,
    },

    /// Search records whose name contains the given string.
    Search {
        /// The substring to search for (case-insensitive).
        query: String,
    },

    /// Scale all values by a multiplier (uses rayon for parallel processing).
    Scale {
        /// The multiplication factor to apply to all values.
        factor: f64,
    },
}

// ─── Entry point ─────────────────────────────────────────────────────────────

/// `#[tokio::main]` transforms `main` into an async function.
/// Under the hood it creates a tokio runtime and runs our async code inside it.
#[tokio::main]
async fn main() {
    // Initialise tracing — logs appear in the terminal with structured context.
    tracing_subscriber::fmt::init();

    // Parse CLI args. clap will exit with a help message if args are wrong.
    let cli = Cli::parse();

    // Load records — either from a source or the built-in sample data.
    let records = match load_records(cli.source.as_deref()).await {
        Ok(r) => r,
        Err(e) => {
            eprintln!("Error loading data: {}", e);
            std::process::exit(1);
        }
    };

    info!("Loaded {} records", records.len());

    // Dispatch to the right command handler.
    let result = run_command(&cli.command, &records, &cli.output);

    if let Err(e) = result {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }
}

/// Load records from an optional source string.
///
/// If `source` is `None`, returns the built-in sample data.
/// Otherwise, uses the `sources::from_str` factory to pick the right loader.
async fn load_records(source: Option<&str>) -> Result<Vec<dataflow_cli::Record>, DataError> {
    match source {
        None => {
            info!("No source specified — using built-in sample data");
            Ok(sample_records())
        }
        Some(src) => {
            // Show a spinner while loading so the user knows something is happening.
            let pb = ProgressBar::new_spinner();
            pb.set_style(
                ProgressStyle::default_spinner()
                    .template("{spinner:.cyan} {msg}")
                    .unwrap(),
            );
            pb.set_message(format!("Loading from {}...", src));
            pb.enable_steady_tick(Duration::from_millis(80));

            let loader: Box<dyn DataSource> = sources::from_str(src)?;
            let records = loader.load()?;

            pb.finish_with_message(format!("Loaded {} records from {}", records.len(), src));
            Ok(records)
        }
    }
}

/// Execute the chosen subcommand.
fn run_command(
    command: &Commands,
    records: &[dataflow_cli::Record],
    output_format: &str,
) -> Result<(), DataError> {
    match command {
        Commands::List => {
            output_records(records, output_format)?;
        }

        Commands::Stats => {
            match stats::compute(records) {
                Some(s) => stats::print_stats(&s),
                None => println!("No records to compute stats for."),
            }
        }

        Commands::Filter { min_value, max_value } => {
            let mut filtered = transform::filter_by_min(records, *min_value);
            if let Some(max) = max_value {
                filtered = transform::filter_by_max(&filtered, *max);
            }
            println!(
                "{} records match (out of {})\n",
                filtered.len(),
                records.len()
            );
            output_records(&filtered, output_format)?;
        }

        Commands::Search { query } => {
            let matches = transform::search_by_name(records, query);
            println!("{} records match '{}'\n", matches.len(), query);
            // Convert &[&Record] to Vec<Record> by cloning for output
            let owned: Vec<dataflow_cli::Record> = matches.into_iter().cloned().collect();
            output_records(&owned, output_format)?;
        }

        Commands::Scale { factor } => {
            let scaled = transform::scale_values(records, *factor);
            println!("Scaled {} records by factor {}\n", scaled.len(), factor);
            output_records(&scaled, output_format)?;
        }
    }

    Ok(())
}

/// Print records in either table or JSON format.
fn output_records(
    records: &[dataflow_cli::Record],
    format: &str,
) -> Result<(), DataError> {
    match format {
        "json" => {
            // serde_json::to_string_pretty converts Vec<Record> → formatted JSON string
            let json = serde_json::to_string_pretty(records)?;
            println!("{}", json);
        }
        _ => {
            print_table(records);
        }
    }
    Ok(())
}
