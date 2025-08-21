mod command;
mod pdf;

use clap::Parser;
use command::Args;

use crate::command::create_toc;

#[tokio::main]
async fn main() {
    let cmd = Args::parse();
    if let Err(error) = create_toc(cmd).await {
        println!("ERROR : {:?}", error)
    }
}
