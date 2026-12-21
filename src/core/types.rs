/// Top-level JSON output structure for an animated GIF.
#[derive(serde::Serialize)]
pub struct GifOutput {
    /// Font name, path, or "Ubuntu Mono" when using the built-in font
    pub font: String,
    /// Width of the ASCII art in characters
    pub width: usize,
    /// Height of the ASCII art in characters
    pub height: usize,
    /// Per-frame data (ASCII art + delay)
    pub frames: Vec<GifFrame>,
}

/// JSON output structure for a single GIF frame.
#[derive(serde::Serialize)]
pub struct GifFrame {
    /// The ASCII art string for this frame
    pub ascii: String,
    /// Frame delay in milliseconds
    pub delay_ms: u64,
}

/// A structure representing a bitmap font, containing character information
///
/// The font bitmap stores character data in a vector, ordered by average
/// brightness from lowest to highest. This ordering is crucial for the
/// ASCII art generation process: the matching algorithms take the first
/// character as the darkest and the last one as the brightest.
///
/// # Fields
///
/// * `data` - A vector of character information entries ([`CharInfo`]),
///            ordered by `avg_brightness` in ascending order
/// * `width` - The width of each character cell in pixels
/// * `height` - The height of each character cell in pixels
/// * `vertical_step` - The distance in pixels between the start of two consecutive
///                     rows of characters (`height` plus the line gap of the font)
pub struct FontBitmap {
    pub data: Vec<CharInfo>, // It is ordered by avg_brightness, from lowest to highest
    pub width: usize,
    pub height: usize,
    pub vertical_step: usize,
}

impl FontBitmap {
    /// Inserts a character information into the bitmap in ascending order based on average brightness.
    ///
    /// The character is inserted at the position where its average brightness fits in the ordered sequence.
    /// If other characters have the same average brightness, the new character is inserted before them.
    /// If the character is already in the bitmap, it is not inserted again.
    ///
    /// # Arguments
    ///
    /// * `char_info` - The character information to be inserted into the bitmap
    pub fn insert_ord(&mut self, char_info: CharInfo) {
        let mut i = 0;
        while i < self.data.len() && self.data[i].avg_brightness < char_info.avg_brightness {
            i += 1;
        }

        // If the character already exists, do not insert it again.
        // A character always has the same brightness, so it can only be among the tied ones.
        for tied in &self.data[i..] {
            if tied.avg_brightness != char_info.avg_brightness {
                break;
            }
            if tied.char == char_info.char {
                return;
            }
        }

        self.data.insert(i, char_info);
    }

    /// Returns the total number of pixels in each character cell
    pub fn cell_size(&self) -> usize {
        self.width * self.height
    }
}

/// Represents the information of a character
///
/// # Fields:
///
/// * char - The character itself
/// * data - The bitmap of the character as a vector of brightness values
/// * min - The minimum brightness threshold for this character, calculated as half of the total bright blocks
/// * avg_brightness - The average brightness of the character, used for gradient-based algorithms. Ranges from 0 to 1.
/// * norm - The L2 norm (magnitude) of the character data, used for cosine similarity algorithm
/// * mean - The mean brightness of the character data, used for correlation algorithm
/// * std - The standard deviation of the character data, used for correlation algorithm
pub struct CharInfo {
    pub char: char,
    pub data: Vec<f32>,
    pub min: usize,
    pub avg_brightness: f32,
    pub norm: f32,
    pub mean: f32,
    pub std: f32,
}

/// Represents a block of the image, with the values that the algorithms need
///
/// # Fields:
///
/// * data - The brightness values of the pixels of the block. They are borrowed, so each row
///   can reuse the same buffer for all its blocks
/// * bright_pixels - The number of pixels brighter than the darkest value
/// * full_pixels - The number of pixels with the brightest value
/// * mean - The mean brightness of the data
/// * std - The standard deviation of the data
/// * norm - The L2 norm (magnitude) of the data
pub struct BlockInfo<'a> {
    pub data: &'a [f32],
    pub bright_pixels: usize,
    pub full_pixels: usize,
    pub mean: f32,
    pub std: f32,
    pub norm: f32,
}

/// Criteria for detecting borders in the image.
///
/// This enum defines the different criteria that can be used to identify borders
/// in the image during the ASCII art generation process.
///
/// # Variants
///
/// * `Color` - Detect borders based on color differences.
/// * `Brightness` - Detect borders based on brightness differences.
/// * `Alpha` - Detect borders based on alpha (transparency) differences.
/// * `All` - Detect borders using all criteria (color, brightness, and alpha).
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[cfg_attr(not(target_arch = "wasm32"), derive(clap::ValueEnum))]
#[serde(rename_all = "snake_case")]
pub enum BorderCriteria {
    #[cfg_attr(not(target_arch = "wasm32"), value(name = "color"))]
    Color,
    #[cfg_attr(not(target_arch = "wasm32"), value(name = "brightness"))]
    Brightness,
    #[cfg_attr(not(target_arch = "wasm32"), value(name = "alpha"))]
    Alpha,
    #[cfg_attr(not(target_arch = "wasm32"), value(name = "all"))]
    All,
}

/// Built in character sets for ASCII art generation.
///
/// This enum defines different predefined character sets that can be used
/// to generate ASCII art from bitmap images.
///
/// # Variants
///
/// * `Simple` - The default character set, a balanced selection of characters
/// * `All` - All printable ASCII characters from 32 to 126
/// * `Symbols` - A small set of symbols
/// /// There is no good monospace font with braille characters included by default
/// /// Might work on this later
/// /// * `Braille` - A set of Braille characters for detailed patterns.
/// * `Blocks` - A set of block characters for more solid representations.
/// * `BlocksAll` - A larger set of block characters including partial blocks.
/// * `Box` - A set of box drawing characters for line-based art.
/// * `BoxAll` - A larger set of box drawing characters including diagonal lines.
/// * `BoxDouble` - A set of double-line box drawing characters.
/// * `BoxDoubleAll` - A larger set of double-line box drawing characters including diagonal lines.
/// * `Nerd` - A set of Nerd Font characters for enhanced visual detail.
/// * `Math` - A set of mathematical symbols.
/// * `Numbers` - A set of numeric characters (0-9).
/// * `Letters` - A set of alphabetic characters (A-Z, a-z).
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[cfg_attr(not(target_arch = "wasm32"), derive(clap::ValueEnum))]
#[serde(rename_all = "snake_case")]
pub enum BuiltInCharSet {
    #[cfg_attr(not(target_arch = "wasm32"), value(name = "simple"))]
    Simple,
    #[cfg_attr(not(target_arch = "wasm32"), value(name = "all"))]
    All,
    #[cfg_attr(not(target_arch = "wasm32"), value(name = "symbols"))]
    Symbols,
    // #[cfg_attr(not(target_arch = "wasm32"), value(name = "braille"))]
    // Braille,
    #[cfg_attr(not(target_arch = "wasm32"), value(name = "blocks"))]
    Blocks,
    #[cfg_attr(not(target_arch = "wasm32"), value(name = "blocks_all"))]
    BlocksAll,
    #[cfg_attr(not(target_arch = "wasm32"), value(name = "box"))]
    Box,
    #[cfg_attr(not(target_arch = "wasm32"), value(name = "box_all"))]
    BoxAll,
    #[cfg_attr(not(target_arch = "wasm32"), value(name = "box_double"))]
    BoxDouble,
    #[cfg_attr(not(target_arch = "wasm32"), value(name = "box_double_all"))]
    BoxDoubleAll,
    #[cfg_attr(not(target_arch = "wasm32"), value(name = "nerd"))]
    Nerd,
    #[cfg_attr(not(target_arch = "wasm32"), value(name = "math"))]
    Math,
    #[cfg_attr(not(target_arch = "wasm32"), value(name = "numbers"))]
    Numbers,
    #[cfg_attr(not(target_arch = "wasm32"), value(name = "letters"))]
    Letters,
}

/// Output format for the ASCII art.
///
/// # Variants
///
/// * `Ansi` - Use ANSI escape codes for terminal color output.
/// * `Html` - Use HTML `<span>` tags with inline styles for web color output.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[cfg_attr(not(target_arch = "wasm32"), derive(clap::ValueEnum))]
#[serde(rename_all = "snake_case")]
pub enum OutputFormat {
    #[cfg_attr(not(target_arch = "wasm32"), value(name = "ansi"))]
    Ansi,
    #[cfg_attr(not(target_arch = "wasm32"), value(name = "html"))]
    Html,
}

/// Algorithm enumeration for ASCII art generation methods.
///
/// This enum defines different algorithms that can be used to convert
/// bitmap images to ASCII art by matching pixel patterns with character bitmaps.
///
/// # Variants
///
/// * `DotProd` - Uses dot product algorithm for character matching
/// * `MinDiff` - Uses minimum difference algorithm to find the best character match
/// * `MinDiffSq` - Uses minimum squared difference algorithm for more precise character matching
/// * `Gradient` - Uses the average brightness of the block to find the closest character match
/// * `Correlation` - Uses Pearson correlation coefficient to find the most correlated character pattern
/// * `Cos` - Uses Cosine Similarity to match both pattern structure and brightness level
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[cfg_attr(not(target_arch = "wasm32"), derive(clap::ValueEnum))]
#[serde(rename_all = "snake_case")]
pub enum Algorithm {
    #[cfg_attr(not(target_arch = "wasm32"), value(name = "dot_prod"))]
    DotProd,
    #[cfg_attr(not(target_arch = "wasm32"), value(name = "min_diff"))]
    MinDiff,
    #[cfg_attr(not(target_arch = "wasm32"), value(name = "min_diff_sq"))]
    MinDiffSq,
    #[cfg_attr(not(target_arch = "wasm32"), value(name = "gradient"))]
    Gradient,
    #[cfg_attr(not(target_arch = "wasm32"), value(name = "corr"))]
    #[serde(rename = "corr")]
    Correlation,
    #[cfg_attr(not(target_arch = "wasm32"), value(name = "cos"))]
    Cos,
}
