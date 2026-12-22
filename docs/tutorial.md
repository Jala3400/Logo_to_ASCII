# Tutorial

This tutorial will guide you through a basic workflow of converting images to ASCII art while exploring a few options. We will start with simple logos and progress to more complex examples.

## Table of Contents

- [Tutorial](#tutorial)
  - [Table of Contents](#table-of-contents)
  - [Simple Logo](#simple-logo)
  - [Colored Logo](#colored-logo)
  - [Printing Colors](#printing-colors)
  - [Putting It All Together](#putting-it-all-together)
  - [Images with a lot of details](#images-with-a-lot-of-details)
  - [Other](#other)

## Simple Logo

The basic case consists of treating single-color logos. We will use the following image:

![Cross of Calatrava](../images/sources/Cross_Calatrava.png)

To convert it, we run the program from the console. The first argument must be the image path.

```bash
l2a ./images/sources/Cross_Calatrava.png
```

![Cross of Calatrava](../images/ascii/cross.png)

- To print the image in negative we add `-n` for `--negative`.

```bash
l2a ./images/sources/Cross_Calatrava.png -n
```

![Cross of Calatrava negative](../images/ascii/cross_n.png)

- In case the default character set is not enough:

There are many ways to change the characters used to transform the image, all of them explained in the [characters tutorial](tutorial/tutorial-characters.md).

In this case we will use all the printable ASCII characters by using a prebuilt dict.

```bash
l2a ./images/sources/Cross_Calatrava.png -d all
```

![Cross of Calatrava with all characters](../images/ascii/cross_dict_all.png)

- It is also possible to change the size of the image. See the [size and position tutorial](tutorial/tutorial-size-position.md) for more.

For the moment lest use `-w`, which sets the width in characters the end result will have.

```bash
l2a ./images/sources/Cross_Calatrava.png -w 100
```

This image is 100 characters wide.

![Cross of Calatrava with 100 characters width](../images/ascii/cross_w100.png)

- Sometimes the image will not line up perfectly with the characters we have.

For alignment issues we can add padding or use `--center`. See the [size and position tutorial](tutorial/tutorial-size-position.md) for a deeper explanation.

Here we apply a padding in the x-axis and y-axis of half a block, so the points look pointier (you can get information about the block size and more using `--verbose`, check out [this section](#other)).

```bash
l2a .\images\sources\Cross_Calatrava.png --padx 4 --pady 8
```

![Cross of Calatrava with offset](../images/ascii/cross_padx4_pady8.png)

## Colored Logo

Now let's try with a colored logo:

![Tentacles](../images/sources/tentacles.png)

If we just used the app normally, it would probably look horrible, so let's skip to the good part.

- To draw borders between colors, use `-b, --borders all`. This detects color, brightness and transparency changes and draws black borders.

> [!Warning]
> Here we use `--borders all` instead of `--borders color` because the background color is transparent. If we only detected the borders between the tentacles they would have a strange shape. We could have also used `--borders color, alpha`, as we do not need to look for brightness.

```bash
l2a '.\images\sources\tentacles.png' -b all
```

![Tentacles](../images/ascii/tentacles_b_all.png)

- Combine with `-n` and `--transparent-color FFF` to only show the borders.

```bash
l2a '.\images\sources\tentacles.png' --borders all -n --transparent-color FFF
```

![Tentacles border](../images/ascii/tentacles_nv.png)

The other combinations of `-n` and `--transparent-color` are also interesting, you should always try them.

You can further customize the borders in the [border tutorial](tutorial/tutorial-borders.md)

## Printing Colors

- To print the image with colors, use the argument `-c, --print-color`.

```bash
l2a .\images\sources\Cross_Calatrava.png -c
```

![Cross of Calatrava with colors](../images/ascii/cross_c.png)

```bash
l2a .\images\sources\tentacles.png -b all -c
```

![Tentacles with colors](../images/ascii/tentacles_b_all_c.png)

- To take the colors from another image, use `-T, --texture <TEXTURE>`.

```bash
l2a ./images/sources/Cross_Calatrava.png -c --texture ./images/sources/camo.jpg --dict box_all -x " "
```

![Cross of Calatrava with a camo texture](../images/ascii/cross_dict_box_all_texture.png)

Textures also work with GIFs, and they can help making the edges sharper. See the [textures tutorial](tutorial/tutorial-textures.md) for more.

## Putting It All Together

You can combine multiple options for more complex results:

```bash
l2a .\images\sources\Cross_Calatrava.png -cvb all -X1
```

![Cross of Calatrava combined](../images/ascii/cross_cvb_all_X1.png)

## Images with a lot of details

It is not recommended to convert an image with a lot of details. However, you can "trick" the algorithm by setting the midpoint brightness to 0, so the brightest character is used in almost every block that is not completely black (or only use one character) and then print the colors.

```bash
l2a palm.jpg -c -m 0 --center --chars "8"
```

![Palm with color](../images/ascii/palm_m0_center_chars8.png)

## Other

Other important arguments are:

- `--verbose`: Will give you information about the characters used and the image.

  An example of this is:
  
  ```txt
  Characters:  .·'qpbd8
  Font size: 8x16, Line gap: 0
  Block size: 8x16
  Original dimensions 1920x1600
  Image dimensions: 640x533
  Number of characters: 80x34
  Unfilled space: 0x11 pixels
  ```

- `-o, --output <OUTPUT>`: Saves the image after all the transformations.
- `--alg <ALGORITHM>`: Changes how a character is chosen for a block. Find more in the [algorithm tutorial](tutorial/tutorial-algorithms.md)
- If you image is too bright and looks cloudy, you can use `-m, --midpoint-brightness <MIDPOINT_BRIGHTNESS>` to change how bright it looks. It goes from 0 to 1. Use higher values like 0.9 or 0.99 to get sharper edges.

Other important tutorials:

- In the [how to use the results](./use-the-results.md) doc you will find how to fit the outputs of the program in the terminal and in the web.
- To adapt the result to your specific font you should check out the [font tutorial](tutorial/tutorial-font.md)
- In the [preprocessing tutorial](tutorial/tutorial-preprocessing.md) you will learn more transformations this app can do to the image before converting it.
- You can learn other formats of printing the colors (like one you can use in html), in the [format tutorial](tutorial/tutorial-format.md)
