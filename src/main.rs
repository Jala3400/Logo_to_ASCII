mod cli;

use clap::Parser;
use cli::args::Args;
use enable_ansi_support::enable_ansi_support;
use image::{
    codecs::gif::{GifEncoder, Repeat},
    io::Reader as ImageReader,
    Delay, DynamicImage, Frame, ImageError, ImageFormat, RgbaImage,
};
use logo_to_ascii::{
    core::{
        config::ImageConfig,
        errors::L2aError,
        types::{FontBitmap, GifFrame, GifOutput},
    },
    process_gif, process_image,
    processing::gif_ops::{composite_gif_frames, RawGifFrame},
    text::font,
};

fn main() {
    if let Err(e) = run() {
        eprintln!("\n{}\n", e);
        std::process::exit(1);
    }
}

fn run() -> Result<(), L2aError> {
    // Parse the command line arguments
    let args = Args::parse();

    if args.print_color && matches!(args.format, logo_to_ascii::core::types::OutputFormat::Ansi) {
        if let Err(e) = enable_ansi_support() {
            eprintln!("Warning: Could not enable ANSI support: {}", e);
        }
    }

    // Extract CLI-only fields before consuming args
    let path = args.image_path.clone();
    let output = args.output.clone();
    let texture_path = args.texture.clone();

    // Convert CLI args into the core config and run the pipeline
    let config = ImageConfig::from(args);

    let font_obj = font::load_font(&config)?;
    let font_bitmap = font::build_font_bitmap(&font_obj, &config)?;

    let is_gif = image::ImageFormat::from_path(&path)
        .map(|f| f == image::ImageFormat::Gif)
        .unwrap_or(false);

    if is_gif {
        process_gif_file(&path, texture_path, output, config, &font_bitmap)?;
    } else {
        process_image_file(&path, texture_path, output, config, &font_bitmap)?;
    }

    Ok(())
}

/// Opens an image. If it fails, the error says which file could not be opened.
fn open_image(path: &str) -> Result<RgbaImage, L2aError> {
    match decode_image(path) {
        Ok(img) => Ok(img.to_rgba8()),
        Err(source) => Err(L2aError::OpenImage {
            path: path.to_string(),
            source,
        }),
    }
}

/// Decodes an image looking at the content of the file, because its extension could be wrong.
fn decode_image(path: &str) -> Result<DynamicImage, ImageError> {
    let reader = ImageReader::open(path)?;
    let reader = reader.with_guessed_format()?;
    reader.decode()
}

/// Opens the texture of a GIF, which can be another GIF or a still image.
fn open_gif_texture(path: &str) -> Result<Vec<RawGifFrame>, L2aError> {
    match decode_gif_texture(path) {
        Ok(frames) => Ok(frames),
        Err(source) => Err(L2aError::OpenImage {
            path: path.to_string(),
            source,
        }),
    }
}

/// Decodes all the frames of a texture. Like [`decode_image`], it looks at the content of the file.
fn decode_gif_texture(path: &str) -> Result<Vec<RawGifFrame>, ImageError> {
    let reader = ImageReader::open(path)?;
    let reader = reader.with_guessed_format()?;

    if reader.format() == Some(ImageFormat::Gif) {
        return composite_gif_frames(reader.into_inner());
    }

    // A still image is like a GIF with a single frame, so its delay does not matter
    let image = reader.decode()?.to_rgba8();
    Ok(vec![RawGifFrame {
        image,
        delay_ms: 0,
        delay: Delay::from_numer_denom_ms(0, 1),
    }])
}

fn process_gif_file(
    path: &str,
    texture_path: Option<String>,
    output: Option<String>,
    config: ImageConfig,
    font_bitmap: &FontBitmap,
) -> Result<(), L2aError> {
    let file = std::fs::File::open(path)?;
    let raw_frames = composite_gif_frames(file)?;
    let texture = match texture_path {
        Some(texture_path) => Some(open_gif_texture(&texture_path)?),
        None => None,
    };
    let processed = process_gif(raw_frames, texture.as_deref(), &config, font_bitmap)?;

    let font_label = config
        .font_name
        .clone()
        .or_else(|| config.font_path.clone())
        .unwrap_or_else(|| "Ubuntu Mono".to_string());

    let (char_width, char_height) = processed
        .first()
        .map(|f| {
            (
                (f.image.width() as usize + font_bitmap.width - 1) / font_bitmap.width,
                (f.image.height() as usize + font_bitmap.vertical_step - 1)
                    / font_bitmap.vertical_step,
            )
        })
        .unwrap_or((0, 0));

    // Write output GIF if requested — stays sequential, GifEncoder is not Send
    if let Some(ref output_path) = output {
        let out_path = match image::ImageFormat::from_path(output_path) {
            Ok(image::ImageFormat::Gif) => output_path.clone(),
            _ => format!("{}.gif", output_path),
        };
        let mut encoder = GifEncoder::new(std::fs::File::create(&out_path)?);
        encoder.set_repeat(Repeat::Infinite)?;
        for f in &processed {
            encoder.encode_frame(Frame::from_parts(f.image.clone(), 0, 0, f.delay))?;
        }
    }

    let gif_frames: Vec<GifFrame> = processed
        .iter()
        .map(|f| GifFrame {
            ascii: f.ascii.clone(),
            delay_ms: f.delay_ms,
        })
        .collect();

    println!(
        "{}",
        serde_json::to_string_pretty(&GifOutput {
            font: font_label,
            width: char_width,
            height: char_height,
            frames: gif_frames,
        })
        .map_err(|e| L2aError::Other(e.to_string()))?
    );

    Ok(())
}

fn process_image_file(
    path: &str,
    texture_path: Option<String>,
    output: Option<String>,
    config: ImageConfig,
    font_bitmap: &FontBitmap,
) -> Result<(), L2aError> {
    // Load the image only when it is not a GIF
    let img = open_image(path)?;
    let texture = match texture_path {
        Some(texture_path) => Some(open_image(&texture_path)?),
        None => None,
    };
    let (ascii, processed_img) = process_image(img, texture.as_ref(), config, font_bitmap)?;

    // Print the ASCII art
    print!("{}", ascii);

    // Optionally save the processed image
    if let Some(ref output_path) = output {
        let output_file_path = std::path::Path::new(output_path);

        match image::ImageFormat::from_path(output_file_path) {
            Ok(format) => processed_img.save_with_format(output_path, format),
            Err(_) => processed_img
                .save_with_format(&format!("{}.png", output_path), image::ImageFormat::Png),
        }
        .map_err(L2aError::Image)?
    }

    Ok(())
}
