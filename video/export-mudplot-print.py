"""Rebuild the registered mudplot PDFs and, by default, the movie's PNG plates.

Use the renderer pins in static/media/mwc26-kit/v3/requirements.txt. Poppler's
pdftocairo is only needed for the PNG plates; neither output needs Remotion.
"""

import argparse
from pathlib import Path
import runpy
import subprocess

VIDEO = Path(__file__).resolve().parent
MEDIA = VIDEO.parent / "static" / "media"
KIT = MEDIA / "mwc26-kit" / "v3"
PLATES = VIDEO / "public" / "mudplot-print"


def dark_plates():
    """A display-only ink/paper transfer; never replot or recolor the print PDFs."""
    from PIL import Image, ImageOps

    for edition in ('plain', 'hatched'):
        with Image.open(PLATES / f'{edition}.png') as plate:
            image = ImageOps.colorize(plate.convert('L'), black='#eaeaf0', mid='#87878f', white='#141416',
                                      blackpoint=36, midpoint=188, whitepoint=255)
            image.save(PLATES / f'{edition}-dark.png', optimize=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--pdf-only", action="store_true", help="skip rasterizing the movie plates")
    mode.add_argument("--dark-from-plates", action="store_true", help="derive night proofs from the checked-in print scans")
    args = parser.parse_args()
    if args.dark_from_plates:
        dark_plates()
        return

    kit = runpy.run_path(str(KIT / "reproduce.py"))
    pdfs = kit["print_pair"](kit["load_measurements"](KIT / "measurements.json"), MEDIA)
    if args.pdf_only:
        return

    PLATES.mkdir(parents=True, exist_ok=True)
    for edition, pdf in pdfs.items():
        subprocess.run(["pdftocairo", "-png", "-gray", "-singlefile", "-scale-to", "1920",
                        str(pdf), str(PLATES / edition)], check=True)
    dark_plates()


if __name__ == "__main__":
    main()
