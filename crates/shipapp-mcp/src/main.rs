use anyhow::Result;
use clap::Parser;

#[derive(Parser)]
#[command(
    name = "shipapp-mcp",
    version,
    about = "ShipApp MCP Server — Google Play Console & Apple App Store Connect (stdio JSON-RPC 2.0)"
)]
struct Args {
    /// Validate configured Google Play & App Store Connect credentials and print safe JSON diagnostics
    #[arg(long, default_value_t = false)]
    check_auth: bool,
}

fn main() -> Result<()> {
    let args = Args::parse();
    if args.check_auth {
        let status = shipapp_mcp::check_auth_json();
        println!("{}", serde_json::to_string_pretty(&status)?);
        return Ok(());
    }
    shipapp_mcp::run_stdio_blocking()
}
