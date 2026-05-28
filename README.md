# Image Resizer

A command-line tool to resize PNG or JPG images while maintaining aspect ratio.

## Features

- Resize by percentage
- Resize by maximum width
- Resize by maximum height
- Always maintains aspect ratio
- Supports PNG and JPG formats
- High-quality Lanczos3 filtering

## Installation

```bash
cargo build --release
```

The executable will be in `target/release/image-resizer`

## Usage

### Resize by Percentage

Resize to 50% of original size:
```bash
image-resizer --input photo.jpg --output photo_small.jpg percent 50
```

Resize to 200% (enlarge):
```bash
image-resizer --input photo.jpg --output photo_large.jpg percent 200
```

### Resize by Maximum Width

Resize so width is at most 800 pixels (height scales proportionally):
```bash
image-resizer --input photo.jpg --output photo_800w.jpg max-width 800
```

If the image is already smaller than 800px wide, it won't be enlarged.

### Resize by Maximum Height

Resize so height is at most 600 pixels (width scales proportionally):
```bash
image-resizer --input photo.jpg --output photo_600h.jpg max-height 600
```

If the image is already smaller than 600px tall, it won't be enlarged.

## Command-line Arguments

- `--input, -i`: Input image file path (required)
- `--output, -o`: Output image file path (required)
- Mode (one required):
  - `percent <value>`: Resize by percentage (1-1000)
  - `max-width <pixels>`: Resize to maximum width
  - `max-height <pixels>`: Resize to maximum height

## Examples

```bash
# Reduce to 75% size
./image-resizer -i original.png -o resized.png percent 75

# Make width no larger than 1920px
./image-resizer -i photo.jpg -o thumb.jpg max-width 1920

# Make height no larger than 1080px
./image-resizer -i banner.png -o banner_small.png max-height 1080
```

## Help

```bash
image-resizer --help
```
