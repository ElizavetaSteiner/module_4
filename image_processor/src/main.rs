use std::path::PathBuf;

use clap::{Parser, Subcommand};

use image_processor::{Image, error::AppError, plugin_loader::LoadedPlugin, read_params};
use log::info;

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
    env_logger::init();
    let cli = Cli::parse();
    match cli.command {
        Commands::Process {
            input,
            output,
            plugin,
            plugin_path,
            params,
        } => {
            info!("Starting image processing");
            info!("Input image: {:?}", input);

            let mut image = Image::new(&input)?;

            info!(
                "Image loaded: {}x{}",
                image.width,
                image.height
            );

            info!("Reading params from {:?}", params);
            let params = read_params(&params)?;
            let plugin = LoadedPlugin::new(&plugin_path, &plugin)?;

            info!("Plugin loaded successfully");
            info!("Calling plugin");

            // SAFETY:
            // - `image.pixels` points to a valid RGBA buffer of width * height * 4 bytes.
            // - `params` is a valid null-terminated CString.
            // Both remain alive for the duration of the call.
            unsafe {
                (plugin.process_image)(
                    image.width,
                    image.height,
                    image.pixels.as_mut_ptr(),
                    params.as_ptr(),
                );
            }

            info!("Plugin finished processing");
            info!("Saving image to {:?}", output);

            image.save(&output)?;

            info!("Image saved successfully");
            Ok(())
        }
    }
}
