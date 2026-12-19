use crate::{
    core::{
        config::ImageConfig,
        errors::L2aError,
        types::{BorderCriteria, FontBitmap},
    },
    processing::proc_pixel::{
        alpha_difference, brightness_difference, calculate_brightness, calculate_linear_brightness,
        hue_difference,
    },
};
use image::{imageops, DynamicImage, EncodableLayout, RgbaImage};

// Calculates the size an image will have after resizing it
// If only one dimension is specified, the other one keeps the proportions
pub fn get_target_size(
    (orig_width, orig_height): (u32, u32),
    config: &ImageConfig,
    font: &FontBitmap,
) -> (u32, u32) {
    // The dimensions in characters have priority over the ones in pixels
    let width = config
        .width_in_chars
        .map(|w| w.get() * font.width as u32)
        .or(config.width_in_pixels.map(|w| w.get()));
    let height = config
        .height_in_chars
        .map(|h| h.get() * font.vertical_step as u32)
        .or(config.height_in_pixels.map(|h| h.get()));

    match (width, height) {
        (None, Some(h)) => {
            let ratio = h as f32 / orig_height as f32;
            ((orig_width as f32 * ratio) as u32, h)
        }
        (Some(w), None) => {
            let ratio = w as f32 / orig_width as f32;
            (w, (orig_height as f32 * ratio) as u32)
        }
        (Some(w), Some(h)) => (w, h),
        (None, None) => (orig_width, orig_height),
    }
}

// Resizes an image to the given size
pub fn resize(img: &mut RgbaImage, (width, height): (u32, u32), config: &ImageConfig) {
    if config.verbose {
        println!("Original dimensions {}x{}", img.width(), img.height());
    }

    *img = imageops::resize(img, width, height, imageops::FilterType::CatmullRom);
}

// Adjusts the padding to center an image of the given size
pub fn center_image(
    (img_width, img_height): (u32, u32),
    config: &mut ImageConfig,
    font: &FontBitmap,
) {
    let num_blocks_x = ((img_width as usize + font.width - 1) / font.width) as u32;
    let num_blocks_y = ((img_height as usize + font.vertical_step - 1) / font.vertical_step) as u32;
    let target_width = num_blocks_x * font.width as u32;
    let target_height = num_blocks_y * font.vertical_step as u32;
    config.padding_x += ((target_width - img_width) / 2) as usize;
    config.padding_y += ((target_height - img_height) / 2) as usize;
}

// Adds padding to an image
pub fn add_padding(img: &mut RgbaImage, config: &ImageConfig) -> Result<(), L2aError> {
    // Calculate dimensions
    let (img_width, img_height) = img.dimensions();
    let padding_x = config.padding_x + config.padding;
    let padding_y = config.padding_y + config.padding;
    let new_width = img_width + (padding_x * 2) as u32;
    let new_height = img_height + (padding_y * 2) as u32;
    let pixel_bytes = 4;

    // The pixels should be transparent
    let mut new_bytes = vec![0u8; (new_width * new_height) as usize * pixel_bytes];

    let original_bytes = img.as_bytes();

    // Copy original image data with padding
    for y in 0..img_height {
        let src_start = (y * img_width) as usize * pixel_bytes;
        let src_end = src_start + (img_width as usize * pixel_bytes);
        let dst_start =
            ((y + padding_y as u32) * new_width + padding_x as u32) as usize * pixel_bytes;

        new_bytes[dst_start..dst_start + (img_width as usize * pixel_bytes)]
            .copy_from_slice(&original_bytes[src_start..src_end]);
    }

    *img = image::RgbaImage::from_raw(new_width, new_height, new_bytes).ok_or(L2aError::Other(
        "Failed to create padding image".to_string(),
    ))?;

    if config.verbose {
        println!("Applied padding of {}x{}", padding_x, padding_y);
    }

    Ok(())
}

// Fits a texture to an image, given the original size of the image (before resizing it)
// The result has the same size as the image once it is resized and padded
pub fn fit_texture(
    texture: &RgbaImage,
    img_size: (u32, u32),
    config: &ImageConfig,
    font: &FontBitmap,
) -> Result<RgbaImage, L2aError> {
    // The messages are already printed when processing the image
    let mut config = ImageConfig {
        verbose: false,
        ..config.clone()
    };

    let (width, height) = get_target_size(img_size, &config, font);

    // Cover the whole image keeping the proportions of the texture, and crop the excess from the center
    let mut fitted = DynamicImage::ImageRgba8(texture.clone())
        .resize_to_fill(width, height, imageops::FilterType::CatmullRom)
        .into_rgba8();

    // Apply the same padding as the image
    if config.center {
        center_image((width, height), &mut config, font);
    }
    add_padding(&mut fitted, &config)?;

    treat_transparent(&mut fitted, &config);

    Ok(fitted)
}

// Saturates an image
pub fn saturate(img: &mut RgbaImage, config: &ImageConfig) {
    for pixel in img.pixels_mut() {
        let (r, g, b) = (pixel[0], pixel[1], pixel[2]);
        let max = r.max(g).max(b);
        let factor = 255.0 / max as f32;

        // Only saturate if the pixel is bright enough
        if calculate_brightness(pixel) > config.midpoint_brightness {
            pixel[0] = (r as f32 * factor).round() as u8;
            pixel[1] = (g as f32 * factor).round() as u8;
            pixel[2] = (b as f32 * factor).round() as u8;
        } else {
            pixel[0] = (r as f32 / factor).round() as u8;
            pixel[1] = (g as f32 / factor).round() as u8;
            pixel[2] = (b as f32 / factor).round() as u8;
        }
    }
}

// Detects the borders of an image and paints them with the specified color
pub fn borders_image(img: &mut RgbaImage, config: &ImageConfig, thickness: u32) {
    // Get the borders (difference color or brightness)
    let borders = detect_borders(&img, config);

    // Paint the borders
    paint_borders(img, borders, thickness, config.border_color);
}

// Detects the borders of an image
// Unified function that handles all detection modes
fn detect_borders(img: &image::RgbaImage, config: &ImageConfig) -> Vec<(u32, u32)> {
    // Return empty if no border criteria is set
    let Some(criteria_list) = &config.border_criteria else {
        return Vec::new();
    };

    // Convert criteria list to flags for efficient checking
    let mut check_color = false;
    let mut check_brightness = false;
    let mut check_alpha = false;

    for criteria in criteria_list {
        match criteria {
            BorderCriteria::Color => check_color = true,
            BorderCriteria::Brightness => check_brightness = true,
            BorderCriteria::Alpha => check_alpha = true,
            BorderCriteria::All => {
                check_color = true;
                check_brightness = true;
                check_alpha = true;
            }
        }
    }

    let mut borders = Vec::new();
    let (width, height) = img.dimensions();
    let b_threshold = config.brightness_diff;
    let hue_threshold = config.color_diff % 360.0;
    let alpha_threshold = config.alpha_diff;

    // Compares a pixel to the one on its right and below
    for y in 0..height - 1 {
        for x in 0..width - 1 {
            let current_pixel = img.get_pixel(x, y);
            let right_pixel = img.get_pixel(x + 1, y);
            let bottom_pixel = img.get_pixel(x, y + 1);

            // Check enabled criteria using flags
            let is_border = (check_color
                && (hue_difference(&current_pixel, &right_pixel) > hue_threshold
                    || hue_difference(&current_pixel, &bottom_pixel) > hue_threshold))
                || (check_brightness
                    && (brightness_difference(&current_pixel, &right_pixel) > b_threshold
                        || brightness_difference(&current_pixel, &bottom_pixel) > b_threshold))
                || (check_alpha
                    && (alpha_difference(&current_pixel, &right_pixel) > alpha_threshold
                        || alpha_difference(&current_pixel, &bottom_pixel) > alpha_threshold));

            if is_border {
                borders.push((x, y));
            }
        }
    }

    borders
}

// Paints the borders of an image with the specified color
fn paint_borders(
    img: &mut image::RgbaImage,
    borders: Vec<(u32, u32)>,
    thickness: u32,
    color: [u8; 4],
) {
    let half_t = thickness / 2;
    let width = img.width();
    let height = img.height();
    let border_pixel = image::Rgba(color);

    for (x, y) in borders {
        // Pre-calculate bounds
        let x_start = x.saturating_sub(half_t);
        let y_start = y.saturating_sub(half_t);
        let x_end = (x + half_t).min(width);
        let y_end = (y + half_t).min(height);

        // Direct iteration over valid coordinates
        for ny in y_start..y_end {
            for nx in x_start..x_end {
                img.put_pixel(nx, ny, border_pixel);
            }
        }
    }
}

// Flattens the image to remove transparency using a background color
pub fn treat_transparent(img: &mut RgbaImage, config: &ImageConfig) {
    // Background color determined based on the arguments
    let bg_color = config.transparent_color;

    for pixel in img.pixels_mut() {
        let alpha = pixel[3];
        let factor = alpha as f32 / 255.0;
        let inverse_factor = 1.0 - factor;
        pixel[0] = (pixel[0] as f32 * factor + bg_color[0] as f32 * inverse_factor) as u8;
        pixel[1] = (pixel[1] as f32 * factor + bg_color[1] as f32 * inverse_factor) as u8;
        pixel[2] = (pixel[2] as f32 * factor + bg_color[2] as f32 * inverse_factor) as u8;
        pixel[3] = 255;
    }
}

// Applies the negative effect to an image
pub fn negative(img: &mut RgbaImage) {
    for pixel in img.pixels_mut() {
        apply_negative_to_pixel(pixel);
    }
}

// Applies the negative effect to a single pixel
#[inline]
pub fn apply_negative_to_pixel(pixel: &mut image::Rgba<u8>) {
    let pixel_brightness = calculate_brightness(pixel);
    let target_brightness = 1.0 - pixel_brightness;
    if pixel_brightness == 0.0 {
        pixel[0] = 255;
        pixel[1] = 255;
        pixel[2] = 255;
    } else {
        let factor = (target_brightness / pixel_brightness).powf(2.0);
        pixel[0] = (pixel[0] as f32 * factor).round() as u8;
        pixel[1] = (pixel[1] as f32 * factor).round() as u8;
        pixel[2] = (pixel[2] as f32 * factor).round() as u8;
    }
}

pub fn grayscale(img: &mut RgbaImage) {
    // Convert to grayscale and find min/max in single pass
    let mut max_brightness = 0u8;
    let mut min_brightness = 255u8;

    for pixel in img.pixels_mut() {
        // Do not use calculate_brightness to avoid sqrt
        // otherwise it changes the brightness distribution.
        // In other places it is fine to use calculate_brightness
        // because you treat darker pixels differently than brighter ones.
        let gray_value = (calculate_linear_brightness(pixel) * 255.0).round() as u8;
        pixel[0] = gray_value;
        pixel[1] = gray_value;
        pixel[2] = gray_value;

        max_brightness = max_brightness.max(gray_value);
        min_brightness = min_brightness.min(gray_value);
    }

    // Normalize the image based on the brightness range
    if max_brightness > min_brightness {
        let range = max_brightness - min_brightness;
        let factor = 255.0 / range as f32;
        for pixel in img.pixels_mut() {
            let normalized = ((pixel[0] - min_brightness) as f32 * factor).round() as u8;
            pixel[0] = normalized;
            pixel[1] = normalized;
            pixel[2] = normalized;
        }
    }
}

// Preprocesses an image to black and white
pub fn bw_filter(img: &mut RgbaImage, config: &ImageConfig) {
    // Convert the image to black and white applying a threshold
    for pixel in img.pixels_mut() {
        let pixel_brightness = calculate_brightness(&pixel);
        let value = if pixel_brightness > config.threshold {
            255
        } else {
            0
        };
        pixel[0] = value;
        pixel[1] = value;
        pixel[2] = value;
    }
}
