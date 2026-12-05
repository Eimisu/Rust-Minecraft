"""Draw the original pixel-art textures. Requires Pillow; Cargo uses the checked-in PNGs."""
from pathlib import Path
import random

from PIL import Image, ImageDraw

ASSETS = Path(__file__).resolve().parents[1] / "assets"
random.seed(2603)
atlas = Image.new("RGBA", (80, 64))

grass = ["#638438", "#719744", "#7ea34b", "#8bab52", "#94b35b", "#526e34"]
dirt = ["#694935", "#78543a", "#825b3f", "#8a6347", "#9b7450"]
stone = ["#6b6c68", "#73756e", "#7d8076", "#85867d", "#959488"]
sand = ["#c4a878", "#ceb482", "#d5bd8c", "#dfc899", "#e5d09f"]


def fill(palette):
    tile = Image.new("RGBA", (16, 16))
    pixels = tile.load()
    swatches = [tuple(bytes.fromhex(c[1:])) + (255,) for c in palette]
    for y in range(16):
        for x in range(16):
            pixels[x, y] = random.choice(swatches)
    return tile


def place(index, tile):
    atlas.paste(tile, (index % 5 * 16, index // 5 * 16))


place(0, fill(grass))
side = fill(dirt)
d = ImageDraw.Draw(side)
for x in range(16):
    d.line((x, 0, x, random.randint(2, 6)), fill=random.choice(grass))
    d.point((x, 0), fill=grass[2])
place(1, side)
place(2, fill(dirt))
place(3, fill(stone))
place(4, fill(sand))

water = fill(["#488c98", "#4e96a3", "#579eaa", "#4e91a1"])
d = ImageDraw.Draw(water)
for _ in range(20):
    x, y = random.randrange(16), random.randrange(16)
    d.line((x, y, min(x + random.randrange(1, 5), 15), y), fill="#77b7b8")
water.putalpha(195)
place(5, water)

bark = Image.new("RGBA", (16, 16), "#b5b3a1")
d = ImageDraw.Draw(bark)
for x in range(16):
    d.line((x, 0, x, 15), fill=random.choice(["#888c7a", "#a3a394", "#b1ad9b", "#c2beaa", "#cec7b2"]))
for _ in range(25):
    x, y = random.randrange(16), random.randrange(16)
    d.line((x, y, min(x + random.randrange(1, 5), 15), y), fill=random.choice(["#686f63", "#7f8272", "#d3cbb8"]))
place(6, bark)
rings = fill(["#a7a693", "#b0ac97", "#b7ae98"])
d = ImageDraw.Draw(rings)
d.rectangle((1, 1, 14, 14), fill="#ccab79")
for inset, tone in [(2, "#9c784e"), (4, "#ad8859"), (6, "#957248")]:
    d.rectangle((inset, inset, 15 - inset, 15 - inset), outline=tone)
place(7, rings)

leaves = fill(["#47754a", "#558750", "#619355", "#759f58", "#83aa63", "#396747"])
d = ImageDraw.Draw(leaves)
for _ in range(22):
    x, y = random.randrange(16), random.randrange(16)
    d.line((x, y, min(x + 1, 15), y), fill=random.choice(["#315a42", "#92b362", "#6a9657"]))
place(8, leaves)

shrub = Image.new("RGBA", (16, 16))
d = ImageDraw.Draw(shrub)
for x, y in [(2, 9), (5, 6), (8, 5), (12, 8), (14, 10), (7, 10)]:
    d.line((8, 15, x, y), fill="#583b30", width=2)
    d.rectangle((x - 2, y - 2, x + 1, y + 1), fill=random.choice(["#b6463d", "#923633", "#d65e48"]))
    d.line((x - 1, y - 2, x, y - 2), fill="#ef7955")
place(9, shrub)

fungi = Image.new("RGBA", (16, 16))
d = ImageDraw.Draw(fungi)
for x, y, width in [(2, 12, 12), (5, 8, 9), (1, 5, 8)]:
    d.rectangle((x, y, x + width, y + 2), fill="#8b4e3c")
    d.rectangle((x + 1, y - 1, x + width - 1, y), fill="#d7854e")
    d.line((x + 2, y + 2, x + width - 1, y + 2), fill="#ecba7d")
place(10, fungi)

planks = fill(["#b39464", "#bf9e6c", "#c4a575", "#cca977"])
d = ImageDraw.Draw(planks)
for y in (3, 7, 11, 15):
    d.line((0, y, 15, y), fill="#88704c")
    seam = random.choice([3, 7, 11])
    d.line((seam, y - 3, seam, y), fill="#917552")
place(11, planks)

for index, palette, mortar in [
    (12, stone, "#575952"),
    (15, ["#8e493c", "#a25746", "#a85d49", "#b26550"], "#b5a08b"),
]:
    tile = fill(palette)
    d = ImageDraw.Draw(tile)
    for y in (3, 7, 11, 15):
        d.line((0, y, 15, y), fill=mortar)
        for x in range(2 if y % 8 == 3 else 6, 16, 8):
            d.line((x, y - 3, x, y), fill=mortar)
    place(index, tile)

place(13, fill(["#487e76", "#5c9589", "#56877e", "#4e8b81", "#66a397"]))
place(14, fill(["#ba7b3d", "#be8244", "#c78a4a", "#c38748"]))
glass = Image.new("RGBA", (16, 16), (146, 206, 200, 53))
d = ImageDraw.Draw(glass)
d.rectangle((0, 0, 15, 15), outline=(194, 234, 219, 200))
d.line((2, 9, 9, 2), fill=(228, 252, 225, 140))
d.line((2, 12, 5, 9), fill=(228, 252, 225, 110))
place(16, glass)
lamp = fill(["#eead51", "#f5c666", "#f4d190", "#f8e597", "#ffdb79"])
d = ImageDraw.Draw(lamp)
d.rectangle((0, 0, 15, 15), outline="#925d3a")
d.rectangle((2, 2, 13, 13), outline="#ffe5a2")
place(17, lamp)
place(18, fill(["#383b3c", "#444845", "#575950", "#62625c", "#4c4b4b"]))
atlas.save(ASSETS / "tiles.png")
