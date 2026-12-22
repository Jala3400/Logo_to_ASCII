use image::{
    codecs::gif::GifDecoder, io::Reader as ImageReader, AnimationDecoder, Delay, ImageDecoder,
    ImageError, ImageFormat, RgbaImage,
};
use std::io::{BufRead, Read, Seek};

/// A composited GIF frame ready for processing.
/// `delay` is kept for lossless GIF re-encoding; `delay_ms` is for players.
pub struct RawGifFrame {
    pub image: RgbaImage,
    pub delay_ms: u64,
    pub delay: image::Delay, // only needed by CLI GIF encoder
}

/// A fully processed GIF frame.
pub struct ProcessedGifFrame {
    pub ascii: String,
    pub image: RgbaImage,
    pub delay_ms: u64,
    pub delay: image::Delay,
}

/// Decode and composite all frames sequentially.
/// Compositing must be sequential because each frame may be a
/// partial update on top of the previous canvas.
pub fn composite_gif_frames<R: Read>(reader: R) -> Result<Vec<RawGifFrame>, ImageError> {
    let decoder = GifDecoder::new(reader)?;
    let (width, height) = decoder.dimensions();
    let mut canvas = RgbaImage::new(width, height);
    let mut frames = Vec::new();

    for frame_result in decoder.into_frames() {
        let raw = frame_result?;

        let (numer, denom) = raw.delay().numer_denom_ms();
        let delay_ms = if denom == 0 {
            0
        } else {
            numer as u64 / denom as u64
        };

        let x = raw.left() as u32;
        let y = raw.top() as u32;
        let fw = raw.buffer().width();
        let fh = raw.buffer().height();

        if x == 0 && y == 0 && fw == width && fh == height {
            canvas = raw.buffer().clone();
        } else {
            for py in 0..fh {
                for px in 0..fw {
                    let (cx, cy) = (x + px, y + py);
                    if cx < width && cy < height {
                        canvas.put_pixel(cx, cy, *raw.buffer().get_pixel(px, py));
                    }
                }
            }
        }

        frames.push(RawGifFrame {
            image: canvas.clone(),
            delay_ms,
            delay: raw.delay(),
        });
    }

    Ok(frames)
}

/// Decodes all the frames of the texture of a GIF, which can be another GIF or a still image.
/// The format is guessed from the content.
pub fn decode_gif_texture<R: BufRead + Seek>(reader: R) -> Result<Vec<RawGifFrame>, ImageError> {
    let reader = ImageReader::new(reader).with_guessed_format()?;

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

/// Plays a GIF and its texture at the same time, and returns the index of the
/// texture frame that is on screen when each frame of the GIF starts.
///
/// The texture starts again when it ends. If it has no frames, there are no indexes.
pub fn match_texture_frames(frames: &[RawGifFrame], texture: &[RawGifFrame]) -> Vec<usize> {
    if texture.is_empty() {
        return Vec::new();
    }

    let mut indexes = Vec::with_capacity(frames.len());
    let mut time = 0;

    let mut index = 0;
    // Delays can be 0. Here they count as 1 ms, so no frame is skipped and the loop always ends
    let mut texture_frame_end = texture[index].delay_ms.max(1);

    for frame in frames {
        // Advance the texture until the frame that is on screen now
        while texture_frame_end <= time {
            index = (index + 1) % texture.len();
            texture_frame_end += texture[index].delay_ms.max(1);
        }

        indexes.push(index);
        time += frame.delay_ms.max(1);
    }

    indexes
}
