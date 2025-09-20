use clap::Parser;
mod dhcp;

use dhcp::{DhcpMessageExt, discover_v4};

#[derive(Parser)]
#[command(name = "MyApp")]
#[command(version = "1.0")]
#[command(about = "Does awesome things", long_about = None)]
struct Args {
    #[arg(short, long)]
    ifname: Option<String>,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let args = Args::parse();
    let msg = discover_v4(args.ifname.as_deref()).await?;
    println!("{:?}", msg.nameservers());
    Ok(())
}
