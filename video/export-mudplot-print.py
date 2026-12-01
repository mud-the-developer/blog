"""Rebuild the registered mudplot PDFs and, by default, the movie's PNG plates.

Use the renderer pins in static/media/mwc26-kit/requirements.txt. Poppler's
pdftocairo is only needed for the PNG plates; neither output needs Remotion.
"""

import argparse
from pathlib import Path
import runpy
import subprocess

VIDEO = Path(__file__).resolve().parent
MEDIA = VIDEO.parent / "static" / "media"
KIT = MEDIA / "mwc26-kit"
PLATES = VIDEO / "public" / "mudplot-print"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--pdf-only", action="store_true", help="skip rasterizing the movie plates")
    args = parser.parse_args()

    kit = runpy.run_path(str(KIT / "reproduce.py"))
    pdfs = kit["print_pair"](kit["load_measurements"](KIT / "measurements.json"), MEDIA)
    if args.pdf_only:
        return

    PLATES.mkdir(parents=True, exist_ok=True)
    for edition, pdf in pdfs.items():
        subprocess.run(["pdftocairo", "-png", "-gray", "-singlefile", "-scale-to", "1920",
                        str(pdf), str(PLATES / edition)], check=True)


if __name__ == "__main__":
    main()
