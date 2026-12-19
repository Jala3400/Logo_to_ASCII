pub mod core;
pub mod processing;
pub mod text;
#[cfg(target_arch = "wasm32")]
pub mod wasm;

use image::RgbaImage;
use rayon::prelude::*;

use crate::{
    core::{config::ImageConfig, errors::L2aError, types::FontBitmap},
    processing::{
        gif_ops::{ProcessedGifFrame, RawGifFrame},
        image_ops, proc_image,
    },
};

/// Converts an image to ASCII art given a pre-built font.
///
/// The colors are taken from the texture, which is scaled to cover the whole image.
/// Without a texture, they are the ones of the processed image.
pub fn process_image(
    img: RgbaImage,
    texture: Option<&RgbaImage>,
    cfg: ImageConfig,
    font: &FontBitmap,
) -> Result<(String, RgbaImage), L2aError> {
    // The texture is only used to print the colors
    let texture = match texture {
        Some(t) if cfg.print_color => {
            Some(image_ops::fit_texture(t, img.dimensions(), &cfg, font)?)
        }
        _ => None,
    };

    process_frame(img, texture.as_ref(), cfg, font)
}

/// Internal pipeline: runs all image processing steps.
/// The texture has to be already fitted to the image (see [`image_ops::fit_texture`]).
fn process_frame(
    mut img: RgbaImage,
    texture: Option<&RgbaImage>,
    mut cfg: ImageConfig,
    font: &FontBitmap,
) -> Result<(String, RgbaImage), L2aError> {
    use image_ops::{
        add_padding, borders_image, bw_filter, center_image, get_target_size, grayscale, negative,
        resize, saturate, treat_transparent,
    };

    if font.data.is_empty() {
        return Err(L2aError::NoCharacters);
    }

    // Resize the image (the first thing to do so everything else is with the right dimensions)
    let target_size = get_target_size(img.dimensions(), &cfg, font);
    if target_size != img.dimensions() {
        resize(&mut img, target_size, &cfg);
    }

    // Adjust padding to center the image (after resizing, so it is centered with the final size)
    if cfg.center {
        center_image(img.dimensions(), &mut cfg, &font);
    }

    // Apply the padding (after resizing) (before borders so borders are included in the padding)
    // (also before saturate and negative so the padding is affected by them)
    if cfg.padding != 0 || cfg.padding_x != 0 || cfg.padding_y != 0 {
        add_padding(&mut img, &cfg)?;
    }

    // Saturate the image (before borders so borders are more visible and before negative so it is not inverted)
    if cfg.saturate {
        saturate(&mut img, &cfg);
    }

    // Add borders (before negative effect so borders are visible)
    if cfg.border_criteria.is_some() {
        borders_image(
            &mut img,
            &cfg,
            cfg.border_thickness.map_or(font.width as u32, |t| t.get()),
        );
    }

    // Always remove transparency using a background color (before negative so the color is inverted if needed)
    treat_transparent(&mut img, &cfg);

    // Apply the negative effect
    if cfg.negative {
        negative(&mut img);
    }

    // Grayscale and brighten the image (after saturate, negative and transparent so it is applied to the final colors)
    if cfg.grayscale {
        grayscale(&mut img);
    }

    // Apply the black and white filter (after saturate, negative and transparent so it is applied to the final colors)
    if cfg.black_and_white {
        bw_filter(&mut img, &cfg);
    }

    let ascii = proc_image::convert_image(&img, texture.unwrap_or(&img), &font, &cfg);
    Ok((ascii, img))
}

/// Process all composited frames in parallel.
///
/// All the frames share the same texture (see [`process_image`]).
pub fn process_gif(
    frames: Vec<RawGifFrame>,
    texture: Option<&RgbaImage>,
    config: &ImageConfig,
    font: &FontBitmap,
) -> Result<Vec<ProcessedGifFrame>, L2aError> {
    // Composited frames have the same size, so the texture only needs to be fitted once
    let img_size = frames.first().map(|f| f.image.dimensions());
    let texture = match (texture, img_size) {
        (Some(t), Some(size)) if config.print_color => {
            Some(image_ops::fit_texture(t, size, config, font)?)
        }
        _ => None,
    };

    frames
        .into_par_iter()
        .map(|f| {
            let (ascii, image) = process_frame(f.image, texture.as_ref(), config.clone(), font)?;
            Ok(ProcessedGifFrame {
                ascii,
                image,
                delay_ms: f.delay_ms,
                delay: f.delay,
            })
        })
        .collect()
}
