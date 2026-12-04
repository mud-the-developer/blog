"""Turn published MWC ’26 aggregates into one comparison table and two print proofs."""

import argparse
import csv
from decimal import Decimal
import json
import math
from pathlib import Path
import re
from zipfile import ZIP_STORED, ZipFile, ZipInfo

KIT = Path(__file__).resolve().parent
SCENARIOS = ("Irregular UE reports", "Regional interference")
UNITS = {"throughput": "Mbps", "robustness": "normalized throughput", "energy_efficiency": "TP/J"}
OPERANDS = ("conventional", "predictive")
PERCENTAGE_BASES = ("relative_change", "percent_of_baseline")
FIELDS = ("scenario", "metric", "unit", *OPERANDS, "reported_percentage", "reported_percentage_basis")
EDITION_NAMES = ("plain", "hatched")
ARCHIVE_MEMBERS = ("README.md", "measurements.json", "reproduce.py", "requirements.txt")
DECIMAL_TEXT = re.compile(r"[+-]?(?:[0-9]+(?:\.[0-9]+)?|\.[0-9]+)")


def invalid_constant(token):
    raise ValueError(f"{token} is not a JSON value")


def load_measurements(path):
    """Validate the six pairs and return rows in scenario/metric order."""
    source = json.loads(path.read_text(encoding="utf-8"), parse_constant=invalid_constant)
    if not isinstance(source, dict) or not isinstance(source.get("rows"), list):
        raise ValueError("expected a JSON object with a rows array")

    rows = {}
    for index, row in enumerate(source["rows"], start=1):
        if not isinstance(row, dict) or row.keys() != set(FIELDS):
            raise ValueError(f"row {index}: expected fields {', '.join(FIELDS)}")
        scenario, metric = row["scenario"], row["metric"]
        if scenario not in SCENARIOS or not isinstance(metric, str) or metric not in UNITS:
            raise ValueError(f"row {index}: unknown scenario or metric")
        if row["unit"] != UNITS[metric]:
            raise ValueError(f"row {index}: {metric} must use {UNITS[metric]}")
        pair = (scenario, metric)
        if pair in rows:
            raise ValueError(f"row {index}: duplicate pair: {scenario} / {metric}")
        reported = row["reported_percentage"]
        if not isinstance(reported, str) or not reported.endswith("%") or not DECIMAL_TEXT.fullmatch(reported[:-1]):
            raise ValueError(f"row {index}: reported_percentage must be a decimal string ending in %")
        if row["reported_percentage_basis"] not in PERCENTAGE_BASES:
            raise ValueError(f"row {index}: reported_percentage_basis must be relative_change or percent_of_baseline")
        for field in OPERANDS:
            text = row[field]
            if not isinstance(text, str) or not DECIMAL_TEXT.fullmatch(text):
                raise ValueError(f"row {index}: {field} must be a finite decimal string")
            value = Decimal(text)
            if field == "conventional" and value <= 0:
                raise ValueError(f"row {index}: conventional must be positive to calculate a relative change")
            if field == "predictive" and value < 0:
                raise ValueError(f"row {index}: predictive must be nonnegative")
            if metric == "throughput":
                width = float(value)
                if not math.isfinite(width) or (not width and value):
                    raise ValueError(f"row {index}: {field} is outside the renderable range")
        rows[pair] = row

    expected = [(scenario, metric) for scenario in SCENARIOS for metric in UNITS]
    missing = [f"{scenario} / {metric}" for scenario, metric in expected if (scenario, metric) not in rows]
    if missing:
        raise ValueError(f"missing pairs: {', '.join(missing)}")
    return [rows[pair] for pair in expected]


def write_summary(rows, path):
    """Keep the slide quotation and derive both percentages from the supplied operands."""
    with path.open("w", encoding="utf-8", newline="") as file:
        writer = csv.DictWriter(file, fieldnames=(*FIELDS, "calculated_percent_of_baseline", "calculated_relative_change_pct"))
        writer.writeheader()
        for row in rows:
            conventional = Decimal(row["conventional"])
            predictive = Decimal(row["predictive"])
            relative_change = (predictive - conventional) * 100 / conventional
            writer.writerow({**row, "calculated_percent_of_baseline": format(predictive * 100 / conventional, ".2f"),
                             "calculated_relative_change_pct": format(relative_change, ".2f")})


def print_pair(rows, output):
    """Render the original registered sheets from the validated throughput rows."""
    import matplotlib

    matplotlib.use("Agg")
    import matplotlib.pyplot as plt
    import mudplot as mp

    scenarios = [scenario.replace(" ", "\n", 1) for scenario in SCENARIOS]
    methods = ["Conventional", "Predictive"]
    values = [float(row[key]) for row in rows if row["metric"] == "throughput"
              for key in ("conventional", "predictive")]
    # The published sheets use 0–20 Mbps; larger custom inputs share an expanded scale.
    peak = max(values)
    right = 20 if peak <= 20 else math.ceil(peak / 20) * 20
    ink = "#242424"
    plot = (
        mp.plot({"scenario": [name for name in scenarios for _ in methods],
                 "method": methods * 2, "mbps": values})
        .theme("publication").size(6.4, 4.2)
        .font(family="DejaVu Sans", size=22, tick_size=22)
        .barplot("scenario", "mbps", group="method", orient="h", errorbar=None,
                 order=scenarios[::-1], hue_order=methods[::-1], gap=.17,
                 bar_width=.74, value_labels=True, label_format=".2f",
                 color="#bcbcbc", edge_color=ink, line_width=.9)
        .xlim(0, right).legend(show=False)
    )
    output.mkdir(parents=True, exist_ok=True)
    pdfs = {}
    for edition in EDITION_NAMES:
        plot.encoding(redundant_encoding=edition == "hatched", hatches=[".", "//"])
        with matplotlib.rc_context({"hatch.linewidth": 1.9}):
            fig = plot.render()
        try:
            # Both PDFs share paper, type, guides, and plot coordinates.
            fig.set_layout_engine("none")
            fig.set_facecolor("white")
            ax = fig.axes[0]
            ax.set_position([.395, .13, .465, .57])
            ax.set_ylim(-.53, 1.53)
            ax.set_xticks([0, right // 2, right])
            ax.set(xlabel="", ylabel="", title="", facecolor="white")
            ax.grid(False)
            ax.set_axisbelow(True)
            ax.grid(axis="x", color="#dbdbdb", linewidth=.7)
            ax.tick_params(axis="both", colors=ink, labelsize=22, length=0, pad=6)
            ax.tick_params(axis="y", labelsize=26.5)
            for spine in ax.spines.values():
                spine.set_color("#777777")
            renderer = fig.canvas.get_renderer()
            for label in ax.texts:
                label.set(color=ink, fontsize=27.5, fontweight="bold")
                label.set_position((4, 0))  # point offset from the real bar endpoint
                if label.get_window_extent(renderer).xmax > fig.bbox.xmax:
                    # Keep an edited value legible if its label no longer fits outside the bar.
                    label.set(position=(-4, 0), ha="right",
                              bbox={"facecolor": "white", "edgecolor": "none", "pad": 1})
            handles, names = ax.get_legend_handles_labels()
            key = dict(zip(names, handles, strict=True))
            fig.legend([key[method] for method in methods], methods, loc="upper left",
                       bbox_to_anchor=(.528, .965), borderaxespad=0, borderpad=0,
                       frameon=False, handlelength=.75, handletextpad=.20,
                       labelspacing=.12, fontsize=27.5, labelcolor=ink)
            fig.text(.038, .888, "Downlink", color=ink, fontsize=29, weight="bold")
            fig.text(.04, .78, "Mbps", color="#505050", fontsize=27.5)
            pdf = output / f"mudplot-print-{edition}.pdf"
            with matplotlib.rc_context({"pdf.fonttype": 42, "hatch.linewidth": 1.9}):
                fig.savefig(pdf, format="pdf", facecolor="white", metadata={
                    "Title": f"VIAVI downlink throughput — {edition} print proof",
                    "Creator": "mudplot fe34259 / Matplotlib",
                    "CreationDate": None, "ModDate": None,
                })
            pdfs[edition] = pdf
        finally:
            plt.close(fig)
    return pdfs


def build_archive(path):
    """Package the four source files with fixed metadata and no generated outputs."""
    with ZipFile(path, "w") as archive:
        for name in ARCHIVE_MEMBERS:
            entry = ZipInfo(name, date_time=(1980, 1, 1, 0, 0, 0))
            entry.create_system = 3
            entry.external_attr = 0o100644 << 16
            archive.writestr(entry, (KIT / name).read_bytes(), compress_type=ZIP_STORED)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--data", type=Path, help="input JSON (default: measurements.json beside the script)")
    parser.add_argument("--output", type=Path, help="output directory (default: ./out)")
    parser.add_argument("--package", action="store_true", help="rebuild kit-v3.zip instead of rendering")
    args = parser.parse_args()
    if args.package:
        if args.data is not None or args.output is not None:
            parser.error("--package cannot be combined with --data or --output")
        build_archive(KIT / "kit-v3.zip")
        return

    data = args.data if args.data is not None else KIT / "measurements.json"
    output = args.output if args.output is not None else Path("out")
    try:
        rows = load_measurements(data)
    except (OSError, ValueError) as exc:
        parser.error(f"{data}: {exc}")
    pdfs = print_pair(rows, output)
    write_summary(rows, output / "measurements.csv")
    print(f"Validated {len(rows)} aggregate pairs. Wrote {len(pdfs)} PDFs and measurements.csv to {output}.")


if __name__ == "__main__":
    main()
