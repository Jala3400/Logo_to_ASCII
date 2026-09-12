pub mod args;

use args::Args;
use logo_to_ascii::core::config::ImageConfig;

impl From<Args> for ImageConfig {
    fn from(args: Args) -> Self {
        ImageConfig {
            font_name: args.font_name,
            font_path: args.font_path,
            format: args.format,
            chars: args.chars,
            add_chars: args.add_chars,
            except: args.except,
            dicts: args.dicts,
            font_size: args.font_size,
            negative: args.negative,
            black_and_white: args.black_and_white,
            threshold: args.threshold,
            transparent_color: args.transparent_color,
            saturate: args.saturate,
            grayscale: args.grayscale,
            midpoint_brightness: args.midpoint_brightness,
            width_in_chars: args.width_in_chars,
            height_in_chars: args.height_in_chars,
            width_in_pixels: args.width_in_pixels,
            height_in_pixels: args.height_in_pixels,
            padding: args.padding,
            padding_x: args.padding_x,
            padding_y: args.padding_y,
            center: args.center,
            print_color: args.print_color,
            border_criteria: args.border_criteria,
            border_thickness: args.border_thickness,
            border_color: args.border_color,
            color_diff: args.color_diff,
            brightness_diff: args.brightness_diff,
            alpha_diff: args.alpha_diff,
            algorithm: args.algorithm,
            verbose: args.verbose,
        }
    }
}
