use clap::Parser;
use std::path::PathBuf;

#[derive(Parser)]
#[command(author, version, about = "Create ebooks from text.")]
pub struct Args {
    #[arg(help = "Path of text file")]
    pub input: Option<PathBuf>,

    #[arg(
        short,
        long,
        help = "Output file",
        default_value_t = String::from("output.mp3")
    )]
    pub out: String,
}
