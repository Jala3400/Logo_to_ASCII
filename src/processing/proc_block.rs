use crate::core::types::{Algorithm, CharInfo, FontBitmap};

/// Margin per pixel added to the maximum score of a character, or subtracted from its minimum
/// difference. It has to be bigger than the rounding errors, so the best character is never skipped
const SCORE_MARGIN: f32 = 1e-3;

// Matches a block of pixels with a character
pub fn match_block_with_char<'a>(
    block: &[f32],
    font: &'a FontBitmap,
    bright_pixels: usize,
    full_pixels: usize,
    algorithm: &Algorithm,
) -> &'a CharInfo {
    match algorithm {
        Algorithm::DotProd => dot_prod(block, font, bright_pixels, full_pixels),
        Algorithm::MinDiff => min_diff(block, font),
        Algorithm::MinDiffSq => min_diff_sq(block, font),
        Algorithm::Gradient => gradient(block, font),
        Algorithm::Correlation => correlation(block, font),
        Algorithm::Cos => cosine_similarity(block, font, bright_pixels, full_pixels),
    }
}

/// Multiplies each pixel of the block by its equivalent in the character and adds everything
fn dot_product(block: &[f32], char_info: &CharInfo) -> f32 {
    let mut result = 0.0;
    for i in 0..char_info.data.len() {
        result += block[i] * char_info.data[i];
    }

    result
}

/// The highest dot product that a character can have with a block, without comparing the pixels.
/// It would only be reached if both had exactly the same shape.
/// The proof is in `math_proofs/MathProofs/Limit.lean`
fn max_dot_product(block_mean: f32, block_std: f32, char_info: &CharInfo) -> f32 {
    let max_per_pixel = block_mean * char_info.mean + block_std * char_info.std;

    (max_per_pixel + SCORE_MARGIN) * char_info.data.len() as f32
}

/// The highest cosine similarity that a character can have with a block.
/// It is the maximum dot product divided by the magnitudes, like the cosine similarity itself
fn max_cosine_similarity(
    block_mean: f32,
    block_std: f32,
    block_norm: f32,
    char_info: &CharInfo,
) -> f32 {
    max_dot_product(block_mean, block_std, char_info) / (block_norm * char_info.norm)
}

/// Dot Product algorithm for matching a block of pixels with a character
/// Custom algorithm that multiplies the brightness values of the block and the character
///
/// The characters that can't beat the best score are skipped. The result is the same as
/// comparing all of them (the proof is in `math_proofs/MathProofs/Skip.lean`)
fn dot_prod<'a>(
    block: &[f32],
    font: &'a FontBitmap,
    bright_pixels: usize,
    full_pixels: usize,
) -> &'a CharInfo {
    // If the block is completely dark, return the darkest character
    if bright_pixels == 0 {
        return &font.data[0];
    }

    // If the block is full, return the fullest character
    if full_pixels == block.len() {
        return &font.data[font.data.len() - 1];
    }

    // Calculate mean and standard deviation of the block
    let cell_size_f = font.cell_size() as f32;
    let block_mean = block.iter().sum::<f32>() / cell_size_f;
    let block_std =
        (block.iter().map(|&x| (x - block_mean).powi(2)).sum::<f32>() / cell_size_f).sqrt();

    // Start with the character with the highest maximum, as it is usually a good match
    let mut first_index = 0;
    let mut highest_max = f32::MIN;
    for (i, char) in font.data.iter().enumerate() {
        let max_value = max_dot_product(block_mean, block_std, char);
        if max_value > highest_max {
            highest_max = max_value;
            first_index = i;
        }
    }

    let mut best_index = first_index;
    let mut best_match_value = dot_product(block, &font.data[first_index]);

    for (i, char) in font.data.iter().enumerate() {
        // Skip the characters that can't beat the best match (and the one already compared)
        if i == first_index || max_dot_product(block_mean, block_std, char) < best_match_value {
            continue;
        }

        // If the match value is greater than the best match value, update the best match
        // If there is a tie, keep the first character of the font
        let match_value = dot_product(block, char);
        if match_value > best_match_value || (match_value == best_match_value && i < best_index) {
            best_match_value = match_value;
            best_index = i;
        }
    }

    &font.data[best_index]
}

/// Adds the absolute differences between each pixel of the block and its equivalent in the character
fn absolute_difference(block: &[f32], char_info: &CharInfo) -> f32 {
    let mut result = 0.0;
    for i in 0..char_info.data.len() {
        result += (block[i] - char_info.data[i]).abs();
    }

    result
}

/// The lowest absolute difference that a character can have with a block, without comparing the
/// pixels. It is the highest of two limits, because each one is better in different blocks.
/// The proof is in `math_proofs/MathProofs/Limit.lean`
fn min_absolute_difference(block_mean: f32, block_std: f32, char_info: &CharInfo) -> f32 {
    let pixels = char_info.data.len() as f32;

    // The total difference can't be smaller than the difference of the totals
    let mean_limit = (block_mean - char_info.mean).abs() * pixels;

    // Nor smaller than the square root of the minimum squared difference.
    // That minimum already has the margin subtracted, which also protects the root,
    // because the root makes small errors bigger near zero
    let squared_limit = min_squared_difference(block_mean, block_std, char_info)
        .max(0.0)
        .sqrt();

    mean_limit.max(squared_limit) - SCORE_MARGIN * pixels
}

/// Minimum Difference algorithm for matching a block of pixels with a character
/// Takes into account the absolute differences between pixel brightness values
///
/// The characters that can't beat the lowest difference are skipped, like in `dot_prod`
fn min_diff<'a>(block: &[f32], font: &'a FontBitmap) -> &'a CharInfo {
    // Calculate mean and standard deviation of the block
    let cell_size_f = font.cell_size() as f32;
    let block_mean = block.iter().sum::<f32>() / cell_size_f;
    let block_std =
        (block.iter().map(|&x| (x - block_mean).powi(2)).sum::<f32>() / cell_size_f).sqrt();

    // Start with the character with the lowest minimum, as it is usually a good match
    let mut first_index = 0;
    let mut lowest_min = f32::MAX;
    for (i, char) in font.data.iter().enumerate() {
        let min_value = min_absolute_difference(block_mean, block_std, char);
        if min_value < lowest_min {
            lowest_min = min_value;
            first_index = i;
        }
    }

    let mut best_index = first_index;
    let mut less_difference = absolute_difference(block, &font.data[first_index]);

    for (i, char) in font.data.iter().enumerate() {
        // Skip the characters that can't beat the best match (and the one already compared)
        if i == first_index {
            continue;
        }
        if min_absolute_difference(block_mean, block_std, char) > less_difference {
            continue;
        }

        // If the difference is lower than the lowest difference, update the best match
        // If there is a tie, keep the first character of the font
        let match_value = absolute_difference(block, char);
        if match_value < less_difference || (match_value == less_difference && i < best_index) {
            less_difference = match_value;
            best_index = i;
        }
    }

    &font.data[best_index]
}

/// Adds the squared differences between each pixel of the block and its equivalent in the character
fn squared_difference(block: &[f32], char_info: &CharInfo) -> f32 {
    let mut result = 0.0;
    for i in 0..char_info.data.len() {
        let diff = block[i] - char_info.data[i];
        result += diff * diff;
    }

    result
}

/// The lowest squared difference that a character can have with a block, without comparing the
/// pixels: the difference of the means plus the difference of the standard deviations.
/// It would only be reached if both had exactly the same shape.
/// The proof is in `math_proofs/MathProofs/Limit.lean`
fn min_squared_difference(block_mean: f32, block_std: f32, char_info: &CharInfo) -> f32 {
    let mean_diff = block_mean - char_info.mean;
    let std_diff = block_std - char_info.std;
    let min_per_pixel = mean_diff * mean_diff + std_diff * std_diff;

    (min_per_pixel - SCORE_MARGIN) * char_info.data.len() as f32
}

/// Minimum Squared Difference algorithm for matching a block of pixels with a character
/// Takes into account the squared differences between pixel brightness values
///
/// The characters that can't beat the lowest difference are skipped, like in `dot_prod`
fn min_diff_sq<'a>(block: &[f32], font: &'a FontBitmap) -> &'a CharInfo {
    // Calculate mean and standard deviation of the block
    let cell_size_f = font.cell_size() as f32;
    let block_mean = block.iter().sum::<f32>() / cell_size_f;
    let block_std =
        (block.iter().map(|&x| (x - block_mean).powi(2)).sum::<f32>() / cell_size_f).sqrt();

    // Start with the character with the lowest minimum, as it is usually a good match
    let mut first_index = 0;
    let mut lowest_min = f32::MAX;
    for (i, char) in font.data.iter().enumerate() {
        let min_value = min_squared_difference(block_mean, block_std, char);
        if min_value < lowest_min {
            lowest_min = min_value;
            first_index = i;
        }
    }

    let mut best_index = first_index;
    let mut less_difference = squared_difference(block, &font.data[first_index]);

    for (i, char) in font.data.iter().enumerate() {
        // Skip the characters that can't beat the best match (and the one already compared)
        if i == first_index {
            continue;
        }
        if min_squared_difference(block_mean, block_std, char) > less_difference {
            continue;
        }

        // If the difference is lower than the lowest difference, update the best match
        // If there is a tie, keep the first character of the font
        let match_value = squared_difference(block, char);
        if match_value < less_difference || (match_value == less_difference && i < best_index) {
            less_difference = match_value;
            best_index = i;
        }
    }

    &font.data[best_index]
}

/// Correlation algorithm for matching a block of pixels with a character
/// Takes into account only the pattern structure, not the brightness level
fn correlation<'a>(block: &[f32], font: &'a FontBitmap) -> &'a CharInfo {
    let mut best_match = &font.data[0];
    let mut best_correlation = f32::MIN;
    let cell_size = font.cell_size();
    let cell_size_f = cell_size as f32;

    // Calculate mean and standard deviation of the block
    let block_mean: f32 = block.iter().sum::<f32>() / cell_size_f;
    let block_std =
        (block.iter().map(|&x| (x - block_mean).powi(2)).sum::<f32>() / cell_size_f).sqrt();

    // Skip if block has no variance (all pixels same value)
    if block_std == 0.0 {
        return &font.data[0];
    }

    for char in &font.data {
        // Skip if character has no variance
        if char.std == 0.0 {
            continue;
        }

        // Calculate Pearson correlation coefficient
        let mut correlation_sum = 0.0;
        for i in 0..cell_size {
            correlation_sum += (block[i] - block_mean) * (char.data[i] - char.mean);
        }
        let correlation = correlation_sum / (cell_size_f * block_std * char.std);

        if correlation > best_correlation {
            best_correlation = correlation;
            best_match = char;
        }
    }

    best_match
}

/// Cosine Similarity algorithm for matching a block of pixels with a character
/// Different from correlation as it takes into account the brightness level, not only the pattern structure
///
/// The characters that can't beat the best similarity are skipped, like in `dot_prod`
fn cosine_similarity<'a>(
    block: &[f32],
    font: &'a FontBitmap,
    bright_pixels: usize,
    full_pixels: usize,
) -> &'a CharInfo {
    // If the block is completely dark, the space is a perfect match.
    // Without a space, the darkest character is not always the most similar one
    if bright_pixels == 0 && font.data[0].char == ' ' {
        return &font.data[0];
    }

    // If the block is full, return the fullest character
    if full_pixels == block.len() {
        return &font.data[font.data.len() - 1];
    }

    // Calculate the norm (magnitude) of the block
    let block_norm = block.iter().map(|&x| x * x).sum::<f32>().sqrt();

    // Skip if block has zero magnitude
    if block_norm == 0.0 {
        return &font.data[0];
    }

    // Calculate mean and standard deviation of the block
    let cell_size_f = font.cell_size() as f32;
    let block_mean = block.iter().sum::<f32>() / cell_size_f;
    let block_std =
        (block.iter().map(|&x| (x - block_mean).powi(2)).sum::<f32>() / cell_size_f).sqrt();

    // Start with the character with the highest maximum, as it is usually a good match
    // Characters with zero magnitude are skipped
    let mut first_index = None;
    let mut highest_max = f32::MIN;
    for (i, char) in font.data.iter().enumerate() {
        if char.norm == 0.0 {
            continue;
        }

        let max_value = max_cosine_similarity(block_mean, block_std, block_norm, char);
        if max_value > highest_max {
            highest_max = max_value;
            first_index = Some(i);
        }
    }

    // If no character can be compared, return the first one
    let first_index = match first_index {
        Some(i) => i,
        None => return &font.data[0],
    };

    let mut best_index = first_index;
    let mut best_sim =
        dot_product(block, &font.data[first_index]) / (block_norm * font.data[first_index].norm);

    for (i, char) in font.data.iter().enumerate() {
        // Skip the characters that can't beat the best match (and the one already compared)
        if i == first_index || char.norm == 0.0 {
            continue;
        }
        if max_cosine_similarity(block_mean, block_std, block_norm, char) < best_sim {
            continue;
        }

        // Calculate normalized cross-correlation: Σ(block * char) / (||block|| * ||char||)
        // If there is a tie, keep the first character of the font
        let sim_value = dot_product(block, char) / (block_norm * char.norm);
        if sim_value > best_sim || (sim_value == best_sim && i < best_index) {
            best_sim = sim_value;
            best_index = i;
        }
    }

    &font.data[best_index]
}

/// Gradient algorithm for matching a block of pixels with a character
/// Takes into account only the average brightness of the block
fn gradient<'a>(block: &[f32], font: &'a FontBitmap) -> &'a CharInfo {
    let max_char_brightness = font.data[font.data.len() - 1].avg_brightness;
    let min_char_brightness = font.data[0].avg_brightness;
    let cell_size = font.cell_size() as f32;

    // Add 0.5 to convert from [-0.5, 0.5] to [0, 1] while allowing to adjust
    // If we wanted to do this correctly, we would need to add midpoint_brightness here, but
    // then midpoint_brightness would not have any effect. So by just adding 0.5
    // we let the user adjust the brightness level by changing midpoint_brightness
    let avg_block_brightness: f32 = block.iter().sum::<f32>() / cell_size + 0.5;

    let mut best_match = &font.data[0];
    let mut best_score = f32::MIN;

    for char in &font.data {
        // Normalize char brightnesses to [0, 1] range
        let normalized_char_brightness = (char.avg_brightness - min_char_brightness)
            / (max_char_brightness - min_char_brightness);
        let score = 1.0 - (avg_block_brightness - normalized_char_brightness).abs();

        if score > best_score {
            best_score = score;
            best_match = char;
        }
    }

    best_match
}

/// Gets the color that best matches a block of pixels given a character
pub fn get_color_for_block(
    block_colors: &[(u8, u8, u8)],
    block_bitmap: &[f32],
    char_info: &CharInfo,
) -> (u8, u8, u8) {
    // For each pixel in the character, get the color of the block multiplied by the brightness value
    let mut r = 0usize;
    let mut g = 0usize;
    let mut b = 0usize;
    let mut count = 0usize;
    let char_bitmap = &char_info.data;

    // The block bitmap might be larger than the character bitmap
    // so only iterate over the character bitmap length
    // We do not need to take other measures because both are the same width.
    for i in 0..char_bitmap.len() {
        // Only record color if both the block and the character have brightness in that pixel
        // The character must be bright to only consider visible pixels
        // The block must be bright to avoid considering dark pixels
        if char_bitmap[i] > 0.0 && block_bitmap[i] > 0.0 {
            let (br, bg, bb) = block_colors[i];
            r += br as usize;
            g += bg as usize;
            b += bb as usize;
            count += 1;
        }
    }

    // If there are no pixels to consider (like in a dark block), use the average color of the block
    // Useful when there is a texture, and the background is dark, you can always use the space
    if count == 0 {
        for &(br, bg, bb) in block_colors {
            r += br as usize;
            g += bg as usize;
            b += bb as usize;
        }
        count = block_colors.len();
    }

    ((r / count) as u8, (g / count) as u8, (b / count) as u8)
}
