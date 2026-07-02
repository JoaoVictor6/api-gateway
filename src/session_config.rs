use clap::Parser;

#[derive(Parser, Debug)]
#[command(author = "João Candido", version = "0.0.1", about = "API Gateway", long_about = None)]
pub struct SessionConfigCli {
    /// Config file
    #[arg(short, long)]
    pub config: String,
}
