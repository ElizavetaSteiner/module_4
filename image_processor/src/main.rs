use std::path::PathBuf;

use clap::{Parser, Subcommand};

use image_processor::{Image, error::AppError, plugin_loader::Plugin, read_params};

#[derive(Debug, Parser)]
#[command(name = "image-cli", version)]
pub struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Debug, Subcommand)]
pub enum Commands {
    Process {
        #[arg(long, short)]
        input: PathBuf,

        #[arg(long, short)]
        output: PathBuf,

        #[arg(long)]
        plugin: String,

        #[arg(long, default_value = "target/debug")]
        plugin_path: PathBuf,

        #[arg(long)]
        params: PathBuf,
    }
}

fn main() -> Result<(), AppError> {
    let cli = Cli::parse();
    match cli.command {
        Commands::Process {
            input,
            output,
            plugin,
            plugin_path,
            params,
        } => {
            println!("{}", input.display());
            let mut image = Image::new(&input)?;
            let params = read_params(&params)?;
            let plugin = Plugin::new(&plugin_path, &plugin)?;
            let plugin = plugin.interface()?;

            (plugin.process_image)(
                image.width,
                image.height,
                image.pixels.as_mut_ptr(),
                params.as_ptr(),
            );
            image.save(&output)?;
            Ok(())
        }
    }
}
