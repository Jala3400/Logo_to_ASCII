use crate::{
    core::{
        config::ImageConfig,
        types::{BlockInfo, CharInfo, FontBitmap, OutputFormat},
    },
    image_ops::apply_negative_to_pixel,
    processing::{
        proc_block::{get_color_for_block, match_block_with_char},
        proc_pixel::{calc_custom_brightness, calc_statistics},
    },
};
use image::{Rgba, RgbaImage};
use rayon::prelude::*;
use std::fmt::Write;

// Struct with the necessary information to convert an image to ASCII art
struct ConversionInfo {
    height: usize,
    width: usize,
    num_blocks_x: usize,
    num_blocks_y: usize,
    cell_size: usize,
    vertical_step: usize,
}

fn get_conversion_info(img: &RgbaImage, font: &FontBitmap, config: &ImageConfig) -> ConversionInfo {
    let cell_size = font.cell_size();
    let font_width = font.width;
    let vertical_step = font.vertical_step;

    let height = img.height() as usize;
    let width = img.width() as usize;

    let num_blocks_x = (width + font_width - 1) / font_width;
    let num_blocks_y = (height + vertical_step - 1) / vertical_step;

    if config.verbose {
        println!("Image dimensions: {}x{}", width, height);
        println!("Number of characters: {}x{}", num_blocks_x, num_blocks_y);

        let filled_width = num_blocks_x * font_width;
        let filled_height = num_blocks_y * vertical_step;
        let unfilled_width = filled_width - width;
        let unfilled_height = filled_height - height;

        if unfilled_width > 0 || unfilled_height > 0 {
            println!(
                "Unfilled space: {}x{} pixels",
                unfilled_width, unfilled_height
            );
        }
    }

    ConversionInfo {
        height,
        width,
        num_blocks_x,
        num_blocks_y,
        cell_size,
        vertical_step,
    }
}

fn get_starting_string(num_blocks_x: usize, num_blocks_y: usize, config: &ImageConfig) -> String {
    let color_overhead = match config.format {
        OutputFormat::Ansi => 22,
        OutputFormat::Html => 60,
    };

    let string_capacity = num_blocks_x
        * num_blocks_y
        * if config.print_color {
            color_overhead
        } else {
            1
        };

    // Add some extra space for the HTML preamble and closing tags
    let mut result = String::with_capacity(string_capacity + 100);

    // HTML preamble
    if matches!(config.format, OutputFormat::Html) {
        let font_family = match &config.font_name {
            Some(name) => format!("'{}', monospace", name),
            None => "monospace".to_string(),
        };
        let _ = write!(
            result,
            "<pre style=\"font-family:{}; font-size: {}px\">",
            font_family, config.font_size
        );
    }

    result
}

fn close_string(result: &mut String, config: &ImageConfig) {
    match config.format {
        OutputFormat::Ansi => {
            if config.print_color {
                result.push_str("\x1b[0m");
            }
        }
        OutputFormat::Html => {
            result.push_str("</pre>");
        }
    }
}

// Converts an image to ASCII art
// The characters are chosen with the image, and their colors are taken from the texture.
// The texture must be at least as big as the image (it can be the image itself).
pub fn convert_image(
    img: &RgbaImage,
    texture: &RgbaImage,
    font: &FontBitmap,
    config: &ImageConfig,
) -> String {
    let conversion_info = get_conversion_info(img, font, config);

    let mut result = get_starting_string(
        conversion_info.num_blocks_x,
        conversion_info.num_blocks_y,
        config,
    );

    process_image_blocks(img, texture, font, &conversion_info, config, &mut result);

    // Closing
    close_string(&mut result, config);

    result
}

#[inline]
fn process_image_blocks(
    img: &RgbaImage,
    texture: &RgbaImage,
    font: &FontBitmap,
    conversion_info: &ConversionInfo,
    config: &ImageConfig,
    result: &mut String,
) {
    let outbound_pixel = get_outbound_pixel(config);

    let rows: Vec<String> = (0..conversion_info.num_blocks_y)
        .into_par_iter()
        .map(|y| {
            let cell_size = conversion_info.cell_size;
            let row_size = conversion_info.num_blocks_x * cell_size;

            // The pixels of this row of blocks, ordered block by block, so each block is a slice.
            // They start as out-of-bounds pixels, and the ones inside the image are overwritten.
            // Each thread gets its own buffers, so there is no sharing
            let mut brightness = vec![outbound_pixel.brightness; row_size];
            let mut colors = config
                .print_color
                .then(|| vec![outbound_pixel.color; row_size]);
            read_block_row(
                img,
                texture,
                font,
                y,
                config,
                conversion_info,
                &mut brightness,
                &mut colors,
            );

            let mut row = String::new();
            for x in 0..conversion_info.num_blocks_x {
                let block = &brightness[x * cell_size..(x + 1) * cell_size];
                let color_block = match &colors {
                    Some(colors) => Some(&colors[x * cell_size..(x + 1) * cell_size]),
                    None => None,
                };
                process_block(block, color_block, font, config, &mut row);
            }
            row.push('\n');
            row
        })
        .collect(); // preserves order — rayon guarantees this

    for row in rows {
        result.push_str(&row);
    }
}

struct OutboundPixel {
    brightness: f32,
    color: (u8, u8, u8),
}

fn get_outbound_pixel(config: &ImageConfig) -> OutboundPixel {
    // An out of bounds pixel is considered a transparent pixel
    let bg_color = config.transparent_color;
    let mut bg_pixel = Rgba([bg_color[0], bg_color[1], bg_color[2], 255]);

    if config.negative {
        apply_negative_to_pixel(&mut bg_pixel);
    }

    OutboundPixel {
        brightness: calc_custom_brightness(&bg_pixel, config),
        color: (bg_pixel[0], bg_pixel[1], bg_pixel[2]),
    }
}

/// Reads the brightness (and the color, if needed) of the pixels of a row of blocks,
/// ordered block by block. The out-of-bounds pixels are not written, so they keep their value
#[inline]
fn read_block_row(
    img: &RgbaImage,
    texture: &RgbaImage,
    font: &FontBitmap,
    y: usize,
    config: &ImageConfig,
    conversion_info: &ConversionInfo,
    brightness: &mut [f32],
    colors: &mut Option<Vec<(u8, u8, u8)>>,
) {
    // Read the bytes directly instead of with `get_pixel`, which checks the bounds of each pixel
    let raw_image = img.as_raw();
    let raw_texture = texture.as_raw();
    let texture_width = texture.width() as usize;
    let width = conversion_info.width;

    // The brightness of one line of the image. It is calculated in a single loop,
    // which the compiler can turn into SIMD, and then copied to each block
    let mut line = vec![0.0f32; width];

    // The block height might be greater than the character height, so iterate by the
    // font_height but calculate the coordinates with the vertical_step.
    for by in 0..font.height {
        let iy = y * conversion_info.vertical_step + by;
        if iy >= conversion_info.height {
            break;
        }

        let image_line = &raw_image[iy * width * 4..(iy + 1) * width * 4];
        for ix in 0..width {
            let p = &image_line[ix * 4..ix * 4 + 4];
            let pixel = Rgba([p[0], p[1], p[2], p[3]]);
            line[ix] = calc_custom_brightness(&pixel, config);
        }

        for x in 0..conversion_info.num_blocks_x {
            // The last block might be cut by the edge of the image
            let start = x * font.width;
            let end = (start + font.width).min(width);
            let block_line = x * conversion_info.cell_size + by * font.width;
            brightness[block_line..block_line + end - start].copy_from_slice(&line[start..end]);

            if let Some(colors) = colors {
                let texture_line = iy * texture_width * 4;
                for ix in start..end {
                    let t = texture_line + ix * 4;
                    let c = &raw_texture[t..t + 3];
                    colors[block_line + ix - start] = (c[0], c[1], c[2]);
                }
            }
        }
    }
}

/// Match a block of pixels with a character and push it to the result
#[inline]
fn process_block(
    block: &[f32],
    color_block: Option<&[(u8, u8, u8)]>,
    font: &FontBitmap,
    config: &ImageConfig,
    result: &mut String,
) {
    let mut bright_pixels = 0;
    let mut full_pixels = 0;
    let mut sum = 0.0;
    let mut sum_squares = 0.0;

    // The out-of-bounds pixels follow the same rules, so they don't need a special case
    for i in 0..block.len() {
        let brightness = block[i];
        if brightness > -config.midpoint_brightness {
            bright_pixels += 1;
        }
        if brightness == 1.0 - config.midpoint_brightness {
            full_pixels += 1;
        }
        sum += brightness;
        sum_squares += brightness * brightness;
    }

    let (mean, std, norm) = calc_statistics(sum, sum_squares, block.len() as f32);
    let block_info = BlockInfo {
        data: block,
        bright_pixels,
        full_pixels,
        mean,
        std,
        norm,
    };

    let char_info = match_block_with_char(&block_info, font, &config.algorithm);

    push_formatted_character(&char_info, result, color_block, block, config);
}

#[inline]
fn push_formatted_character(
    char_info: &CharInfo,
    result: &mut String,
    color_block: Option<&[(u8, u8, u8)]>,
    block: &[f32],
    config: &ImageConfig,
) {
    if config.print_color {
        if let Some(color_block) = color_block {
            let (r, g, b) = get_color_for_block(color_block, block, char_info);
            match config.format {
                OutputFormat::Ansi => {
                    let _ = write!(result, "\x1b[38;2;{};{};{}m{}", r, g, b, char_info.char);
                }

                OutputFormat::Html => {
                    let _ = write!(result, "<span style=\"color:rgb({},{},{})\">", r, g, b);
                    push_escaped_html(char_info.char, result);
                    result.push_str("</span>");
                }
            }
        } else {
            push_character(char_info.char, result, config);
        }
    } else {
        push_character(char_info.char, result, config);
    }
}

#[inline]
fn push_character(c: char, result: &mut String, config: &ImageConfig) {
    if matches!(config.format, OutputFormat::Html) {
        push_escaped_html(c, result);
    } else {
        result.push(c);
    }
}

#[inline]
fn push_escaped_html(c: char, result: &mut String) {
    match c {
        '<' => result.push_str("&lt;"),
        '>' => result.push_str("&gt;"),
        '&' => result.push_str("&amp;"),
        '"' => result.push_str("&quot;"),
        _ => result.push(c),
    }
}
