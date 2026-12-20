# Tutorial: Textures

When printing with colors (`-c`), they are taken from the image after applying all the transformations. For example, with `-c -B` everything is printed in white. With `-T, --texture <TEXTURE>` you can choose which image the colors are chosen from.

```bash
l2a ./images/sources/Cross_Calatrava.png -c --texture ./images/sources/camo.jpg --dict box_all -x " "
```

| Texture | Result |
| --- | --- |
| <img src="../../images/sources/camo.jpg" width="400"/> | <img src="../../images/ascii/cross_dict_box_all_texture.png" width="400"/> |

## How the texture is applied

- It keeps its proportions. It is scaled until it covers the whole image, and what is left over is cropped equally from both sides.
- It has the same padding as the image.
- The specified transparent color is used in case it is needed.

## GIFs

A GIF can use a still image or another GIF as its texture:

```bash
l2a ./image.gif -c --texture ./texture.gif
```

- With a still image, all the frames use the same texture.
- With another GIF, both are played at the same time. If the texture is shorter it starts again, and if it is longer the rest is not used. The result always has the frames of the original GIF.
- If the image is not a GIF, only the first frame of the texture is used.

## Sharper edges for all the colors

Bright colors (like white) have cloudier edges than darker ones (like red), because the brightness of a pixel decides how much it counts when choosing a character.

To make all of them look the same, convert the image to black and white, and use the original image as the texture so it keeps its colors:

```bash
l2a ./images/sources/tentacles.png -b all -c -B -t 0.3 -m 0.8 --texture ./images/sources/tentacles.png
```

- `-B` makes all the colors equally bright.
- `-t` decides which colors are visible. With the default value (0.5) some dark colors, like pure blue, disappear.
- `-m` decides how sharp the edges are. With `-B` it does not hide any color, so you can use high values.

> [!Warning]
> If you set both the width and the height (like `-w 80 -h 80`) and the image gets distorted, the colors will not line up, because the texture keeps its proportions.
> To fix it, you can save the distorted image with `-o` and use it as the texture. Use only the size options to save it, because `-o` saves the image after all the transformations:
>
> ```bash
> l2a ./images/sources/tentacles.png -w 80 -h 80 -o distorted.png
> l2a ./images/sources/tentacles.png -w 80 -h 80 -b all -c -B -t 0.3 -m 0.8 --texture distorted.png
> ```
