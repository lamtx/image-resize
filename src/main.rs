use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use image::imageops::FilterType;
use image::GenericImageView;
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "image-resizer")]
#[command(about = "Resize PNG or JPG images while maintaining aspect ratio", long_about = None)]
struct Cli {
    /// Input image file path
    input: PathBuf,

    /// Override input file (save to same file instead of creating new one)
    #[arg(short = 'o', long = "override")]
    override_input: bool,

    #[command(subcommand)]
    mode: ResizeMode,
}

#[derive(Subcommand)]
enum ResizeMode {
    /// Resize by percentage (e.g., 50 for 50%)
    Percent {
        /// Percentage value (1-1000)
        #[arg(value_parser = clap::value_parser!(u32).range(1..=1000))]
        value: u32,
    },
    /// Resize to maximum width (maintains aspect ratio)
    Width {
        /// Maximum width in pixels
        value: u32,
    },
    /// Resize to maximum height (maintains aspect ratio)
    Height {
        /// Maximum height in pixels
        value: u32,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    // Determine output path
    let output_path = if cli.override_input {
        // Create temporary file path with same extension
        let stem = cli
            .input
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("output");
        let ext = cli
            .input
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("jpg");
        let parent = cli.input.parent().unwrap_or_else(|| std::path::Path::new("."));
        parent.join(format!("{}_tmp.{}", stem, ext))
    } else {
        // Generate new filename with suffix
        let stem = cli
            .input
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("output");
        let ext = cli
            .input
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("jpg");
        let parent = cli.input.parent().unwrap_or_else(|| std::path::Path::new("."));
        parent.join(format!("{}_resized.{}", stem, ext))
    };

    // Load the image
    println!("Loading image: {}", cli.input.display());
    let img = image::open(&cli.input)
        .with_context(|| format!("Failed to open image: {}", cli.input.display()))?;

    let (orig_width, orig_height) = img.dimensions();
    println!(
        "Original dimensions: {}x{} pixels",
        orig_width, orig_height
    );

    // Calculate new dimensions based on mode
    let (new_width, new_height) = match cli.mode {
        ResizeMode::Percent { value } => {
            let scale = value as f32 / 100.0;
            let new_w = (orig_width as f32 * scale).round() as u32;
            let new_h = (orig_height as f32 * scale).round() as u32;
            println!("Resizing to {}% of original size", value);
            (new_w, new_h)
        }
        ResizeMode::Width { value } => {
            if orig_width <= value {
                println!(
                    "Image width ({}) is already smaller than or equal to max width ({})",
                    orig_width, value
                );
                println!("No resizing needed, copying original image");
                (orig_width, orig_height)
            } else {
                let scale = value as f32 / orig_width as f32;
                let new_h = (orig_height as f32 * scale).round() as u32;
                println!("Resizing to max width: {} pixels", value);
                (value, new_h)
            }
        }
        ResizeMode::Height { value } => {
            if orig_height <= value {
                println!(
                    "Image height ({}) is already smaller than or equal to max height ({})",
                    orig_height, value
                );
                println!("No resizing needed, copying original image");
                (orig_width, orig_height)
            } else {
                let scale = value as f32 / orig_height as f32;
                let new_w = (orig_width as f32 * scale).round() as u32;
                println!("Resizing to max height: {} pixels", value);
                (new_w, value)
            }
        }
    };

    // Ensure dimensions are at least 1x1
    let new_width = new_width.max(1);
    let new_height = new_height.max(1);

    println!("New dimensions: {}x{} pixels", new_width, new_height);

    // Resize the image using Lanczos3 filter for high quality
    println!("Resizing image...");
    let resized = img.resize(new_width, new_height, FilterType::Lanczos3);

    // Save the resized image
    println!("Saving to: {}", output_path.display());
    resized
        .save(&output_path)
        .with_context(|| format!("Failed to save image: {}", output_path.display()))?;

    // If override mode, replace original file
    if cli.override_input {
        println!("Replacing original file...");
        std::fs::rename(&output_path, &cli.input)
            .with_context(|| format!("Failed to replace original file: {}", cli.input.display()))?;
        println!("✓ Image resized and saved to: {}", cli.input.display());
    } else {
        println!("✓ Image resized successfully!");
        println!("  Output: {}", output_path.display());
    }

    Ok(())
}