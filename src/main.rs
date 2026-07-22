mod hash;
mod verify;

use clap::{Parser, Subcommand};
use colored::Colorize;

#[derive(Parser)]
#[command(name = "rust-hash-utils")]
#[command(about = "Fast hash computation and verification tool", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Compute hash of a file
    Hash {
        /// File path to hash
        file: String,
        /// Hash algorithms to use (md5, sha1, sha256, sha512)
        #[arg(short, long, default_values = ["sha256"])]
        algorithms: Vec<String>,
        /// Output as JSON
        #[arg(long)]
        json: bool,
    },
    /// Verify a file hash
    Verify {
        /// File path to verify
        file: String,
        /// Expected hash value
        hash: String,
        /// Hash algorithm (md5, sha1, sha256, sha512)
        #[arg(short, long, default_value = "sha256")]
        algorithm: String,
    },
    /// Compare hashes of two files
    Compare {
        /// First file path
        file1: String,
        /// Second file path
        file2: String,
        /// Hash algorithm to use
        #[arg(short, long, default_value = "sha256")]
        algorithm: String,
    },
    /// Hash stdin input
    Stdin {
        /// Hash algorithms to use
        #[arg(short, long, default_values = ["sha256"])]
        algorithms: Vec<String>,
    },
    /// Batch hash multiple files
    Batch {
        /// File paths to hash
        files: Vec<String>,
        /// Hash algorithms to use
        #[arg(short, long, default_values = ["sha256"])]
        algorithms: Vec<String>,
        /// Output as JSON
        #[arg(long)]
        json: bool,
    },
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Hash { file, algorithms, json } => {
            match hash::compute_file_hash(&file, &algorithms) {
                Ok(results) => {
                    if json {
                        println!("{}", serde_json::to_string_pretty(&results).unwrap());
                    } else {
                        print_hash_results(&file, &results);
                    }
                }
                Err(e) => {
                    eprintln!("{} {}", "Error:".red().bold(), e);
                    std::process::exit(1);
                }
            }
        }
        Commands::Verify { file, hash, algorithm } => {
            match verify::verify_file_hash(&file, &hash, &algorithm) {
                Ok(valid) => {
                    if valid {
                        println!("{} Hash verified successfully!", "✓".green().bold());
                    } else {
                        eprintln!("{} Hash mismatch!", "✗".red().bold());
                        std::process::exit(1);
                    }
                }
                Err(e) => {
                    eprintln!("{} {}", "Error:".red().bold(), e);
                    std::process::exit(1);
                }
            }
        }
        Commands::Compare { file1, file2, algorithm } => {
            match verify::compare_files(&file1, &file2, &algorithm) {
                Ok(same) => {
                    if same {
                        println!("{} Files are identical ({} match)", "✓".green().bold(), algorithm);
                    } else {
                        println!("{} Files differ", "✗".red().bold());
                        std::process::exit(1);
                    }
                }
                Err(e) => {
                    eprintln!("{} {}", "Error:".red().bold(), e);
                    std::process::exit(1);
                }
            }
        }
        Commands::Stdin { algorithms } => {
            match hash::compute_stdin_hash(&algorithms) {
                Ok(results) => {
                    print_hash_results("stdin", &results);
                }
                Err(e) => {
                    eprintln!("{} {}", "Error:".red().bold(), e);
                    std::process::exit(1);
                }
            }
        }
        Commands::Batch { files, algorithms, json } => {
            let mut all_results = Vec::new();
            for file in &files {
                match hash::compute_file_hash(file, &algorithms) {
                    Ok(results) => all_results.push((file.clone(), results)),
                    Err(e) => eprintln!("{} {}: {}", "Error:".red().bold(), file, e),
                }
            }

            if json {
                let output: Vec<_> = all_results.iter().map(|(f, r)| {
                    serde_json::json!({
                        "file": f,
                        "hashes": r
                    })
                }).collect();
                println!("{}", serde_json::to_string_pretty(&output).unwrap());
            } else {
                for (file, results) in &all_results {
                    print_hash_results(file, results);
                    println!();
                }
            }
        }
    }
}

fn print_hash_results(label: &str, results: &hash::HashResults) {
    println!("{} {}", "File:".cyan().bold(), label);
    for (algo, hash) in &results.hashes {
        println!("  {:<8} {}", format!("{}:", algo).yellow(), hash);
    }
}
