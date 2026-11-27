use clap::{Parser, Subcommand};
use sigmaos_mongodb::MongoConfig;
use std::process;

#[derive(Parser)]
#[command(name = "sigmaos-mongodb", about = "MongoDB URI builder and validator")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Build a MongoDB URI
    Uri {
        #[arg(default_value = "localhost")]
        host: String,
        #[arg(default_value_t = 27017)]
        port: u16,
    },
}

fn main() {
    let cli = Cli::parse();
    match cli.command {
        Commands::Uri { host, port } => {
            let cfg = MongoConfig::new(host, port).unwrap_or_else(|e| {
                eprintln!("Error: {}", e);
                process::exit(1);
            });
            println!("{}", cfg.to_uri());
        }
    }
}
