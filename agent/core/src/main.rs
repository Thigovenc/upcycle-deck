use clap::Parser;
use tracing_subscriber::EnvFilter;

use upcycle_agent::app::{Args, run};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")))
        .init();
    run(Args::parse(), |_| {}).await
}
