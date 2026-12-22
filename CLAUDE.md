# CLAUDE.md

Logo to ASCII (`l2a`) converts images and GIFs to ASCII art by matching the *shape* of each pixel block against rendered glyph bitmaps, not just its average brightness. It is one Rust library with two frontends: a native CLI (`src/main.rs`) and a static Svelte web app (`web/`) that runs the library as WASM.

## Commands

Run from the repository root:

```bash
cargo run -- ./images/sources/Cross_Calatrava.png --verbose   # run the CLI
cargo build --release                                         # binary: target/release/l2a
cargo test                                                    # everything except the #[ignore]d gradient tests
cargo test --test cross cross_n -- --exact                    # a single test
cargo test --test misc -- --ignored                           # the slower gradient tests
cargo check --lib --target wasm32-unknown-unknown             # type-check the WASM build
wasm-pack build --target web --out-dir web/wasm               # regenerate the WASM package
```

Run from `web/` (pnpm, not npm):

```bash
pnpm install
pnpm run dev      # http://localhost:5173
pnpm run check    # svelte-check
pnpm run build    # static site in web/build
```

The web app needs `web/wasm/` to exist. It is generated and gitignored, so **rerun `wasm-pack build` after any change in `src/`**, or the web app keeps using the old code.

## Names

The Cargo package and binary are `l2a`; the library crate is `logo_to_ascii` (`use logo_to_ascii::...`).

## Rust layout

| Path | Role |
| --- | --- |
| `src/lib.rs` | `process_image` and `process_gif` fit the texture and call the private `process_frame` (ordered preprocessing + conversion). GIF frames run in parallel; their texture is a list of frames too (one if it is a still image) |
| `src/main.rs` | CLI entry: load font, choose image or GIF by file extension, print and save |
| `src/cli/` | clap `Args` and `From<Args> for ImageConfig`. Belongs to the binary, not the library |
| `src/core/config.rs` | `ImageConfig`, the single settings struct, and its defaults |
| `src/core/types.rs` | `FontBitmap`, `CharInfo`, the enums, GIF JSON output types |
| `src/core/errors.rs` | `L2aError` |
| `src/text/characters.rs` | Built-in character sets; `get_processed_chars` = (dicts or `chars`) + `add_chars` - `except` |
| `src/text/font.rs` | Font loading and glyph rasterising into a `FontBitmap` |
| `src/processing/image_ops.rs` | Preprocessing filters: resize, padding, borders, negative, etc. Also `fit_texture` |
| `src/processing/proc_image.rs` | Splits the image into blocks (rayon, one task per row) and writes ANSI or HTML |
| `src/processing/proc_block.rs` | The matching algorithms and the colour choice for a block |
| `src/processing/proc_pixel.rs` | Brightness, hue and alpha maths |
| `src/processing/gif_ops.rs` | GIF decoding and compositing; sequential because frames can be partial updates. `match_texture_frames` syncs a GIF with its texture by time |
| `src/wasm.rs` | wasm-bindgen API: `convert_image`, `convert_gif`, `get_final_chars` |

## Conversion pipeline

1. `build_font_bitmap` renders every character once at `font_size`.
2. `process_frame` applies, in this order: resize, center, padding, saturate, borders, flatten transparency (always), negative, grayscale, black and white.
3. `convert_image` matches each block to a character using the image, and takes the colours from the texture.

The preprocessing order is deliberate; the comments in `process_frame` explain each position. Do not reorder steps casually, because it changes the output.

Things the code relies on:

- **Brightness is signed.** Glyph pixels are stored as `brightness - 0.5` and image pixels as `brightness - midpoint_brightness`. `cos` and `dot_prod` need negative values to penalise mismatches.
- **Brightness is `sqrt` of the weighted RGB**, except in `grayscale`, which deliberately uses the linear version.
- **`FontBitmap.data` is sorted by ascending `avg_brightness`.** `dot_prod` and `gradient` read the first and last entries as darkest and brightest.
- **Blocks are `width` x `height` pixels but advance by `vertical_step`** (`height` + line gap). Use `vertical_step` for row counts and `height` for the pixels inside a cell.
- **Fonts are assumed monospaced**; the cell width comes from `W`.
- **The texture only gets the geometry, not the filters.** `fit_texture` scales it to cover the resized image, crops it from the centre, pads it and flattens its transparency. Without a texture, the processed image is its own texture.
- `convert_image` needs a texture at least as big as the image, or it panics.
- Blocks that run past the image edge are filled with `transparent_color`, negated if `negative` is set (`get_outbound_pixel`).

`docs/how-it-works.md` explains the algorithms in depth.

## CLI and WASM differences

- `clap`, `font-kit` and `enable-ansi-support` are native-only dependencies; `wasm-bindgen` and `serde-wasm-bindgen` are WASM-only. Gate shared code with `#[cfg(target_arch = "wasm32")]`, or `cfg_attr` for clap derives as in `types.rs`.
- `.cargo/config.toml` enables `simd128` for the WASM target only (native builds are unaffected). It also switches `jpeg-decoder` to its SIMD path, so JPEGs decode slightly differently than in a WASM build without it.
- System fonts and font files work only in the CLI. WASM always renders with the embedded Ubuntu Mono Nerd Font, whatever `font_name` says; there, `font_name` only labels the output.
- CLI images print ASCII to stdout. CLI GIFs print JSON (`GifOutput`: font, width, height, frames).
- `--verbose` also prints to stdout, so it makes the GIF JSON invalid.
- `-h` is `--height-chars`; help is only `--help`.
- The texture is an argument of `process_image` and `process_gif`, not a field of `ImageConfig`. `--texture` is a path that only the CLI can open; the web passes the bytes of the file. For a still image, only the first frame of a GIF texture is used.

## Web app

SvelteKit with Svelte 5 runes, prerendered by `adapter-static` with SSR off. Shared state uses Svelte stores rather than runes.

- `lib/wasm.ts`: `L2aConfig`, `DEFAULT_CONFIG`, and wrappers around the WASM functions. Import alias: `$wasm`.
- `lib/stores.ts`: all shared state.
- `lib/converter.ts`: file loading, debounced conversion (150 ms), blob URL cleanup. Controls should change settings through `updateConfig(key, value)`, which also triggers a conversion.
- The texture is not part of `L2aConfig`: `textureSource` and `textureFile` are stores, and `converter.ts` chooses the bytes to send. It recognises a broken texture by the start of the error in `wasm.rs` ("Failed to open the texture"), so change both together.
- `lib/components/`: atomic design (`atoms`, `molecules`, `organisms`).
- `lib/web_components/`: framework-free `<ascii-player>` and `<gif-player>`. The ASCII player is the clock: GIF players follow its `ascii-frame` events.
- `styles/global.css`: design tokens. Use these variables instead of hard-coded colours and spacing.

The web defaults intentionally differ from the Rust ones: HTML format, colour on, and the `all` dictionary.

Objects returned from WASM must be released with `.free()`, and image blob URLs with `URL.revokeObjectURL`.

## Common changes

### Add a setting

1. `ImageConfig` and its `Default` in `src/core/config.rs`
2. `Args` in `src/cli/args.rs` and the mapping in `src/cli/mod.rs`
3. `L2aConfig` and `DEFAULT_CONFIG` in `web/src/lib/wasm.ts`, plus a control in the matching molecule
4. `docs/usage.md` and the relevant page in `docs/tutorial/`

`ImageConfig` uses `#[serde(default)]`, so a missing or misspelled key from the web falls back to the default without an error.

### Add an algorithm or character set

1. The enum in `src/core/types.rs`, keeping the clap `value(name)` and the serde name identical
2. `match_block_with_char` in `proc_block.rs`, or `get_processed_chars` in `characters.rs`
3. The options list in `AlgorithmControls.svelte` or `CharacterControls.svelte`, and the `algorithm` union in `wasm.ts`
4. `docs/usage.md` and the tutorial

## Tests

All tests are integration tests in `tests/`. `skip_chars.rs` uses the library to check that skipping characters gives the same result as comparing all of them. The others run the CLI with `cargo run` and compare its full stdout, including the `--verbose` header, with ASCII art stored in the test. Consequences:

- Changing any verbose message, the default characters, the font or the filters breaks them. Update the expected output only when the change is intended.
- Trailing spaces in the expected strings matter; do not let an editor strip them.
- There are no tests for colours, textures, GIFs, HTML output, WASM or the web app. Check those by running them.

## Math proofs

`math_proofs/` is a separate Lean 4 project (with Mathlib) that proves that the optimizations of the matching algorithms don't change the result. Neither the Rust code nor the web app needs it to build.

- Check it from `math_proofs/` with `lake build`. The first time, run `lake exe cache get` before, or it compiles all of Mathlib.
- It proves the algorithm with exact numbers, not the Rust code or the rounding of `f32`. If you change a search or a formula in `proc_block.rs`, check that the definitions still match.
- The fast search it proves (skipping characters by their maximum score, or their minimum difference) is used by `dot_prod`, `cos`, `min_diff` and `min_diff_sq`.
- Keep the notice that says that no human has reviewed it until the user says otherwise.

## Git and releases

- Work happens on `dev` or feature branches and is merged into `master`. The `gpu` branch is an unfinished experiment.
- Commit subjects are usually prefixed by area: `rust:`, `web:` or `frontend:`, `docs:`, `cli:`.
- To release, bump the version in `Cargo.toml` and `Cargo.lock` and tag it `vX.Y.Z`. Publishing a GitHub release runs `.github/workflows/release.yml`, which builds and attaches the Linux, Windows and macOS binaries. No CI runs the tests, so run them first.
- Web deployment (Cloudflare Pages) is described in `docs/dev/web-deploy.md`.
