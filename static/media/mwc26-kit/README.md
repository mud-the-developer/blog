# MWC ’26 × mudplot: print reproduction kit

Rebuild the two downlink-throughput print proofs and check the arithmetic on all six published aggregate comparisons. This reproduces the **figures and table**, not the beamforming experiment.

## Run from the extracted ZIP

Use Python 3.11 or newer. With the four kit files in the same directory:

```sh
python -m venv .venv
. .venv/bin/activate
python -m pip install -r requirements.txt
python reproduce.py --data measurements.json --output out
```

On Windows, activate with `.venv\Scripts\Activate.ps1` in PowerShell instead. The install retrieves mudplot at commit `fe34259ad697efec0976652db6d7fc051c1f3eed` and Matplotlib `3.11.1`; after the install the command runs offline. You do not need the blog checkout, Node, Remotion, Poppler, or access to any model or VIAVI service. If you omit `--data`, the script uses the JSON beside itself; `--output` defaults to `./out`.

| Output | What to look for |
| --- | --- |
| `mudplot-print-plain.pdf` | The four published downlink values on a 6.4 × 4.2 in sheet, in grayscale. |
| `mudplot-print-hatched.pdf` | The same bars, scale and page coordinates; stripes mark conventional beamforming, dots mark predictive beamforming. |
| `measurements.csv` | All six rows. `reported_gain_pct` is copied as published; `calculated_gain_pct` is `100 × (predictive − conventional) / conventional`, shown to two decimal places. |

## Try an edit

Copy `measurements.json` to `edited.json`, change a throughput value (for example, `"16.45"` to `"15.45"`), and run `python reproduce.py --data edited.json --output edited-out`. Both proofs and the calculated column use the edited input. The reported column still reflects what was entered under `reported_gain_pct`; it is not recalculated. Keep the six scenario/metric pairs and their units, and enter measurements as decimal strings. The unmodified proofs share a 0–20 Mbps axis; custom inputs larger than 20 Mbps expand the axis on both sheets.

## Source and limits

- The original AI-RAN Alliance recording shows throughput under [irregular reports (03:29)](https://youtu.be/IlL3bR87Vkg?t=209) and [regional interference (03:36)](https://youtu.be/IlL3bR87Vkg?t=216). The [04:33](https://youtu.be/IlL3bR87Vkg?t=273) and [04:44](https://youtu.be/IlL3bR87Vkg?t=284) summary slides supply the robustness and efficiency operands.
- For irregular reports, the summary shows **0.29 → 0.90**, labelled **+310.34%**. With those rounded values, the result is **310.34% of baseline**, a **+210.34% relative increase**. The v1 kit and [earlier project table](https://github.com/mud-the-developer/blog/blob/14b7f57d38824302e4110930a154dee494b46756/posts/projects/mwc26-ai-ran-beamforming.md#experimental-highlights) transcribed the baseline as 0.25. The corrected kit changes no downlink value, ink pattern or print PDF.
- No raw runs, sample counts, confidence intervals or uncertainty estimates are included. The four bars are published downlink aggregates, not individual observations. Reproducing the plots does not independently verify the underlying experiment.

## Rebuild the download

Run `python reproduce.py --package` to recreate `kit-v2.zip` beside the script. It packs the four source files in a fixed order with fixed timestamps and permissions and needs only Python’s standard library. Generated PDFs and CSV are not included. The [historical v1 ZIP](https://mud-blog.pages.dev/assets/media/mwc26-kit/kit.zip) retains its original bytes; use v2 for the corrected comparison.
