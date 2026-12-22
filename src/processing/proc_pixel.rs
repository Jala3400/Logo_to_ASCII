use crate::core::config::ImageConfig;
use image::Rgba;

// Calculate the brightness and subtract the midpoint brightness
pub fn calc_custom_brightness(pixel: &Rgba<u8>, config: &ImageConfig) -> f32 {
    calculate_brightness(&pixel) - config.midpoint_brightness
}

// Calculate the brightness of a pixel
pub fn calculate_brightness(pixel: &Rgba<u8>) -> f32 {
    let r = pixel[0] as f32;
    let g = pixel[1] as f32;
    let b = pixel[2] as f32;

    ((0.299 * r + 0.587 * g + 0.114 * b) / 255.0).sqrt()
}

pub fn calculate_linear_brightness(pixel: &Rgba<u8>) -> f32 {
    let r = pixel[0] as f32;
    let g = pixel[1] as f32;
    let b = pixel[2] as f32;

    (0.299 * r + 0.587 * g + 0.114 * b) / 255.0
}

// Calculate the hue of a pixel
pub fn calc_hue(pixel: &Rgba<u8>) -> u16 {
    let r = pixel[0] as f32 / 255.0;
    let g = pixel[1] as f32 / 255.0;
    let b = pixel[2] as f32 / 255.0;

    let max = r.max(g).max(b);
    let min = r.min(g).min(b);

    let hue = if max == min {
        0.0
    } else {
        let delta = max - min;
        let hue = if max == r {
            (g - b) / delta + if g < b { 6.0 } else { 0.0 }
        } else if max == g {
            (b - r) / delta + 2.0
        } else {
            (r - g) / delta + 4.0
        };
        hue * 60.0
    };

    hue.round() as u16
}

// pub fn calc_hue(pixel: Rgba<u8>) -> u16 {
//     /*Hue = arctan ⁡ 2 ( 3 ⋅ ( G − B) , 2 R − G − B) Hue=arctan2( sqrt(3) ​ ⋅(G−B),2R−G−B) */
//     let r = pixel[0] as f32 / 255.0;
//     let g = pixel[1] as f32 / 255.0;
//     let b = pixel[2] as f32 / 255.0;

//     let hue = (3.0_f32.sqrt() * (g - b)).atan2(2.0 * r - g - b).to_degrees();
//     if hue < 0.0 {
//         (hue + 360.0).round() as u16
//     } else {
//         hue.round() as u16
//     }
// }
//

// Calculate the difference between the brightness of two pixels
pub fn brightness_difference(pixel1: &Rgba<u8>, pixel2: &Rgba<u8>) -> f32 {
    let alpha1 = pixel1[3] as f32 / 255.0;
    let alpha2 = pixel2[3] as f32 / 255.0;
    (calculate_brightness(pixel1) - calculate_brightness(pixel2)).abs() * alpha1 * alpha2
}

// Calculate the difference between the hue of two pixels
pub fn hue_difference(pixel1: &Rgba<u8>, pixel2: &Rgba<u8>) -> f32 {
    let alpha1 = pixel1[3] as f32 / 255.0;
    let alpha2 = pixel2[3] as f32 / 255.0;
    let diff = calc_hue(pixel1).abs_diff(calc_hue(pixel2)) as f32;
    let min_diff = diff.min(360.0 - diff);
    min_diff * alpha1 * alpha2
}

// Calculate the difference between the alpha values of two pixels
pub fn alpha_difference(pixel1: &Rgba<u8>, pixel2: &Rgba<u8>) -> f32 {
    let alpha1 = pixel1[3] as f32 / 255.0;
    let alpha2 = pixel2[3] as f32 / 255.0;
    (alpha1 - alpha2).abs()
}

/// Calculates the mean, the standard deviation and the norm (magnitude) of some pixels,
/// from their sum and the sum of their squares, so the pixels don't have to be read again
pub fn calc_statistics(sum: f32, sum_squares: f32, pixel_count: f32) -> (f32, f32, f32) {
    let mean = sum / pixel_count;

    // If all the pixels are equal, rounding can make the variance slightly negative
    let variance = (sum_squares / pixel_count - mean * mean).max(0.0);
    let std = variance.sqrt();
    let norm = sum_squares.sqrt();

    (mean, std, norm)
}

/// Number of separate sums in `grouped_sum`
const GROUP: usize = 8;

/// Adds `term(a[i], b[i])` for every `i`. Both slices must have the same length.
///
/// A single sum has to wait for each addition to finish before starting the next one. With
/// several separate sums, the processor can do several additions at the same time, and the
/// compiler can use SIMD. The order of the additions changes, so the rounding can be slightly
/// different from adding everything in order
#[inline(always)]
pub fn grouped_sum(a: &[f32], b: &[f32], term: impl Fn(f32, f32) -> f32) -> f32 {
    debug_assert_eq!(a.len(), b.len());
    let mut sums = [0.0f32; GROUP];

    // `chunks_exact` gives groups of exactly GROUP values, so the compiler doesn't need bounds
    // checks and can use SIMD. Calculating the indices by hand was twice as slow
    let a_groups = a.chunks_exact(GROUP);
    let b_groups = b.chunks_exact(GROUP);
    let a_rest = a_groups.remainder();
    let b_rest = b_groups.remainder();

    // Value 0 goes to sum 0, value 1 to sum 1 ... value 8 to sum 0 again
    for (a_group, b_group) in a_groups.zip(b_groups) {
        for lane in 0..GROUP {
            sums[lane] += term(a_group[lane], b_group[lane]);
        }
    }

    // The values left over when the length is not a multiple of GROUP
    let mut result = 0.0;
    for i in 0..a_rest.len() {
        result += term(a_rest[i], b_rest[i]);
    }

    for lane in 0..GROUP {
        result += sums[lane];
    }

    result
}
