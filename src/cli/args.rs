use clap::Parser;

use crate::{cli::generator_type::GeneratorType, constants};

#[derive(Parser, Debug)]
#[command(name = "lovecov")]
#[command(version = env!("CARGO_PKG_VERSION"))]
#[command(author = "alettsy")]
#[command(about = "A simple, cross-platform lcov parser for generating various output formats")]
pub struct LovecovArgs {
    pub file_path: String,
    pub output: Option<GeneratorType>,

    #[arg(short, long)]
    pub output_path: Option<String>,

    #[arg(short, long)]
    pub ignore: Option<String>,

    #[arg(long, default_value_t = false, default_missing_value = "true")]
    pub html_use_bars: bool,

    #[arg(long, default_value_t = constants::LOVECOV_FILE.to_string(), default_missing_value = constants::LOVECOV_FILE)]
    pub ignore_file: String,
}
