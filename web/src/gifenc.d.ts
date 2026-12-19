// gifenc does not ship its own types. Only the parts used by makeGif.ts are declared here.
declare module "gifenc" {
    type Palette = number[][];

    export function GIFEncoder(): {
        writeFrame(
            index: Uint8Array,
            width: number,
            height: number,
            /** `delay` is in milliseconds */
            opts?: { palette?: Palette; delay?: number },
        ): void;
        finish(): void;
        bytes(): Uint8Array<ArrayBuffer>;
    };

    export function quantize(
        data: Uint8Array | Uint8ClampedArray,
        maxColors: number,
    ): Palette;

    export function applyPalette(
        data: Uint8Array | Uint8ClampedArray,
        palette: Palette,
    ): Uint8Array;
}
