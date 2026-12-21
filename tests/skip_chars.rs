use logo_to_ascii::{
    core::{
        config::ImageConfig,
        types::{Algorithm, BuiltInCharSet, FontBitmap},
    },
    processing::{proc_block::match_block_with_char, proc_pixel::calc_custom_brightness},
    text::font,
};

// Compares every character with the block, without skipping any
fn full_dot_prod(block: &[f32], font: &FontBitmap) -> char {
    let mut best_match = &font.data[0];
    let mut best_match_value = f32::MIN;

    for char in &font.data {
        let mut match_value = 0.0;
        for i in 0..block.len() {
            match_value += block[i] * char.data[i];
        }

        if match_value > best_match_value {
            best_match_value = match_value;
            best_match = char;
        }
    }

    best_match.char
}

// Skipping characters must give the same result as comparing all of them
#[test]
fn dot_prod_skips_correctly() {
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
                        let mut block = Vec::new();
                        for by in 0..font_bitmap.height {
                            for bx in 0..font_bitmap.width {
                                let ix = x * font_bitmap.width + bx;
                                let iy = y * font_bitmap.height + by;
                                let pixel = img.get_pixel(ix as u32, iy as u32);
                                block.push(calc_custom_brightness(pixel, &config));
                            }
                        }

                        // The block is not marked as dark or full, so it is always compared
                        let fast = match_block_with_char(
                            &block,
                            &font_bitmap,
                            1,
                            0,
                            &Algorithm::DotProd,
                        );

                        assert_eq!(
                            fast.char,
                            full_dot_prod(&block, &font_bitmap),
                            "{path}, block {x}x{y}, {dict:?}, midpoint {midpoint_brightness}"
                        );
                    }
                }
            }
        }
    }
}
