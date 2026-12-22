use logo_to_ascii::{
    core::{
        config::ImageConfig,
        types::{Algorithm, BlockInfo, BuiltInCharSet, FontBitmap},
    },
    processing::{
        proc_block::{absolute_difference, dot_product, match_block_with_char, squared_difference},
        proc_pixel::{calc_custom_brightness, calc_statistics},
    },
    text::font,
};

// The searches below compare every character with the block, without skipping any.
// They use the same functions as the library to compare, so the rounding is the same

fn full_dot_prod(block: &BlockInfo, font: &FontBitmap) -> char {
    let mut best_match = &font.data[0];
    let mut best_match_value = f32::MIN;

    for char in &font.data {
        let match_value = dot_product(block, char);
        if match_value > best_match_value {
            best_match_value = match_value;
            best_match = char;
        }
    }

    best_match.char
}

fn full_cos(block: &BlockInfo, font: &FontBitmap) -> char {
    let mut best_match = &font.data[0];
    let mut best_sim = f32::MIN;

    if block.norm == 0.0 {
        return best_match.char;
    }

    for char in &font.data {
        if char.norm == 0.0 {
            continue;
        }

        let sim_value = dot_product(block, char) / (block.norm * char.norm);
        if sim_value > best_sim {
            best_sim = sim_value;
            best_match = char;
        }
    }

    best_match.char
}

fn full_min_diff(block: &BlockInfo, font: &FontBitmap) -> char {
    let mut best_match = &font.data[0];
    let mut less_difference = f32::MAX;

    for char in &font.data {
        let match_value = absolute_difference(block, char);
        if match_value < less_difference {
            less_difference = match_value;
            best_match = char;
        }
    }

    best_match.char
}

fn full_min_diff_sq(block: &BlockInfo, font: &FontBitmap) -> char {
    let mut best_match = &font.data[0];
    let mut less_difference = f32::MAX;

    for char in &font.data {
        let match_value = squared_difference(block, char);
        if match_value < less_difference {
            less_difference = match_value;
            best_match = char;
        }
    }

    best_match.char
}

#[test]
fn dot_prod_skips_correctly() {
    check_skips(Algorithm::DotProd, full_dot_prod);
}

#[test]
fn cos_skips_correctly() {
    check_skips(Algorithm::Cos, full_cos);
}

#[test]
fn min_diff_skips_correctly() {
    check_skips(Algorithm::MinDiff, full_min_diff);
}

#[test]
fn min_diff_sq_skips_correctly() {
    check_skips(Algorithm::MinDiffSq, full_min_diff_sq);
}

// Skipping characters must give the same result as comparing all of them
fn check_skips(algorithm: Algorithm, full_search: fn(&BlockInfo, &FontBitmap) -> char) {
    let font = font::default_font().unwrap();

    for path in [
        "./images/sources/Cross_Calatrava.png",
        "./images/sources/palm.jpg",
    ] {
        let img = image::open(path).unwrap().to_rgba8();

        for dict in [
            BuiltInCharSet::Simple,
            BuiltInCharSet::All,
            BuiltInCharSet::BoxAll, // It doesn't have a space
        ] {
            for midpoint_brightness in [0.2, 0.5, 0.8] {
                let config = ImageConfig {
                    dicts: Some(vec![dict.clone()]),
                    midpoint_brightness,
                    ..Default::default()
                };
                let font_bitmap = font::build_font_bitmap(&font, &config).unwrap();

                for y in 0..img.height() as usize / font_bitmap.height {
                    for x in 0..img.width() as usize / font_bitmap.width {
                        let mut block = vec![0.0; font_bitmap.cell_size()];
                        let mut sum = 0.0;
                        let mut sum_squares = 0.0;
                        for by in 0..font_bitmap.height {
                            for bx in 0..font_bitmap.width {
                                let ix = x * font_bitmap.width + bx;
                                let iy = y * font_bitmap.height + by;
                                let pixel = img.get_pixel(ix as u32, iy as u32);
                                let brightness = calc_custom_brightness(pixel, &config);
                                block[by * font_bitmap.width + bx] = brightness;
                                sum += brightness;
                                sum_squares += brightness * brightness;
                            }
                        }
                        let (mean, std, norm) =
                            calc_statistics(sum, sum_squares, block.len() as f32);

                        // The block is not marked as dark or full, so it is always compared
                        let block_info = BlockInfo {
                            data: &block,
                            bright_pixels: 1,
                            full_pixels: 0,
                            mean,
                            std,
                            norm,
                        };
                        let fast = match_block_with_char(&block_info, &font_bitmap, &algorithm);

                        assert_eq!(
                            fast.char,
                            full_search(&block_info, &font_bitmap),
                            "{algorithm:?}, {path}, block {x}x{y}, {dict:?}, midpoint {midpoint_brightness}"
                        );
                    }
                }
            }
        }
    }
}
