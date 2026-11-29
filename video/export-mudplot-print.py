"""Rebuild the two registered PDF proofs and the movie's raster copies.

Source: mudplot fe34259ad697efec0976652db6d7fc051c1f3eed, Matplotlib 3.11.1.
Data: posts/projects/mwc26-ai-ran-beamforming.md, Experimental Highlights.
Requires mudplot's render dependencies and Poppler's pdftocairo, not Remotion.
"""

from pathlib import Path
import subprocess

import matplotlib

matplotlib.use("Agg")
import matplotlib.pyplot as plt
import mudplot as mp

VIDEO = Path(__file__).resolve().parent
MEDIA = VIDEO.parent / "static" / "media"
PLATES = VIDEO / "public" / "mudplot-print"
SCENARIOS = ["Irregular\nUE reports", "Regional\ninterference"]
METHODS = ["Conventional", "Predictive"]
DATA = {
    "scenario": [name for name in SCENARIOS for _ in METHODS],
    "method": METHODS * 2,
    "mbps": [7.03, 16.45, 8.04, 10.12],
}
INK = "#242424"


def print_pair():
    # One measured value per scenario/method; no estimated uncertainty.
    plot = (
        mp.plot(DATA).theme("publication").size(6.4, 4.2)
        .font(family="DejaVu Sans", size=22, tick_size=22)
        .barplot("scenario", "mbps", group="method", orient="h", errorbar=None,
                 order=SCENARIOS[::-1], hue_order=METHODS[::-1], gap=.17,
                 bar_width=.74, value_labels=True, label_format=".2f",
                 color="#bcbcbc", edge_color=INK, line_width=.9)
        .xlim(0, 20).legend(show=False)
    )
    PLATES.mkdir(parents=True, exist_ok=True)
    for edition in ("plain", "hatched"):
        plot.encoding(redundant_encoding=edition == "hatched", hatches=[".", "//"])
        with matplotlib.rc_context({"hatch.linewidth": 1.9}):
            fig = plot.render()
        try:
            # Both PDFs use identical paper, type, guides and plot coordinates.
            # All bar lengths, values, legend handles and hatches come from mudplot.
            fig.set_layout_engine("none")
            fig.set_facecolor("white")
            ax = fig.axes[0]
            ax.set_position([.395, .13, .465, .57])
            ax.set_ylim(-.53, 1.53)
            ax.set_xticks([0, 10, 20])
            ax.set(xlabel="", ylabel="", title="", facecolor="white")
            ax.grid(False)
            ax.set_axisbelow(True)
            ax.grid(axis="x", color="#dbdbdb", linewidth=.7)
            ax.tick_params(axis="both", colors=INK, labelsize=22, length=0, pad=6)
            ax.tick_params(axis="y", labelsize=26.5)
            for spine in ax.spines.values():
                spine.set_color("#777777")
            for label in ax.texts:
                label.set(color=INK, fontsize=27.5, fontweight="bold")
                label.set_position((4, 0))  # point offset from the real bar endpoint
            handles, names = ax.get_legend_handles_labels()
            key = dict(zip(names, handles, strict=True))
            fig.legend([key[m] for m in METHODS], METHODS, loc="upper left",
                       bbox_to_anchor=(.528, .965), borderaxespad=0, borderpad=0,
                       frameon=False, handlelength=.75, handletextpad=.20,
                       labelspacing=.12, fontsize=27.5, labelcolor=INK)
            fig.text(.038, .888, "Downlink", color=INK, fontsize=29, weight="bold")
            fig.text(.04, .78, "Mbps", color="#505050", fontsize=27.5)
            pdf = MEDIA / f"mudplot-print-{edition}.pdf"
            with matplotlib.rc_context({"pdf.fonttype": 42, "hatch.linewidth": 1.9}):
                fig.savefig(pdf, format="pdf", facecolor="white", metadata={
                    "Title": f"VIAVI downlink throughput — {edition} print proof",
                    "Creator": "mudplot fe34259 / Matplotlib",
                    "CreationDate": None, "ModDate": None,
                })
        finally:
            plt.close(fig)
        subprocess.run(["pdftocairo", "-png", "-gray", "-singlefile", "-scale-to", "1920",
                        str(pdf), str(PLATES / edition)], check=True)


if __name__ == "__main__":
    print_pair()
