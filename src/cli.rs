use clap::Parser;

/// High throughput, low-latency solana indexer
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
pub struct Args {
    /// Source url for the GRPC stream
    #[arg(short, long)]
    pub grpc_url: String,

    /// A boolean argument to denote whether to use grpc source
    #[arg(short, long, default_value_t = false)]
    pub use_grpc: bool,
}