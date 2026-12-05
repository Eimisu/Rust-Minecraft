"""Draw the Rust edition's original macOS grass-block icon without external artwork."""

from pathlib import Path
from random import Random

from PIL import Image, ImageDraw

SIZE = 128
PALETTES = {
    "grass": ["#5b963d", "#639d43", "#68a248", "#6ea74c", "#76ac50", "#80b45b"],
    "soil": ["#6b4838", "#79523e", "#845d47", "#91664d", "#986d54", "#a27a5e"],
}


def cube_face(image, origin, u, v, side, shade, rng):
    draw = ImageDraw.Draw(image)
    ox, oy = origin

    def point(x, y):
        return ox + u[0] * x + v[0] * y, oy + u[1] * x + v[1] * y

    edge = [rng.choice((2, 2, 3, 3, 4)) for _ in range(16)]
    for y in range(16):
        for x in range(16):
            palette = PALETTES["grass" if not side or y < edge[x] else "soil"]
            color = rng.choice(palette)
            rgb = tuple(round(int(color[n:n + 2], 16) * shade) for n in (1, 3, 5))
            draw.polygon((point(x, y), point(x + 1, y),
                          point(x + 1, y + 1), point(x, y + 1)), fill=rgb)


def main():
    rng = Random(263)
    image = Image.new("RGBA", (SIZE, SIZE))
    draw = ImageDraw.Draw(image)
    draw.polygon(((64, 18), (114, 46), (114, 96), (64, 123), (14, 96), (14, 46)),
                 fill="#352319")
    cube_face(image, (16, 46), (3, 1.65), (0, 3), True, 0.85, rng)
    cube_face(image, (64, 72.4), (3, -1.65), (0, 3), True, 0.68, rng)
    cube_face(image, (64, 20), (3, 1.65), (-3, 1.65), False, 1., rng)

    # An original copper seal and bitmap letter distinguish this app in the Dock.
    draw.ellipse((82, 82, 121, 121), fill="#38241e")
    draw.ellipse((85, 85, 118, 118), fill="#bd552f")
    draw.arc((87, 87, 116, 116), 180, 337, fill="#f39862", width=2)
    for y, row in enumerate(("1110", "1001", "1001", "1110", "1010", "1001")):
        for x, pixel in enumerate(row):
            if pixel == "1":
                left, top = 95 + x * 3, 93 + y * 3
                draw.rectangle((left, top, left + 2, top + 2), fill="#fff1d8")
    output = Path(__file__).resolve().parents[1] / "assets/rust-icon.png"
    image.resize((1024, 1024), Image.Resampling.NEAREST).save(output)


if __name__ == "__main__":
    main()
