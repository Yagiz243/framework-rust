"""Fabrique la photo d'essai : 2000 x 1000 pixels, à tourner d'un quart de tour (EXIF 6)."""
import sys
from PIL import Image, ImageDraw

image = Image.new("RGB", (2000, 1000), "#2a9d8f")
dessin = ImageDraw.Draw(image)
dessin.rectangle((0, 0, 1000, 1000), fill="#e9c46a")
dessin.ellipse((150, 250, 650, 750), fill="#e76f51")
exif = Image.Exif()
exif[0x0112] = 6
image.save(sys.argv[1], exif=exif)
