# ARA 1295 — Small Shop Manager

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![ARA 1295 demo](assets/demo.gif)

![ARA 1295 logo](assets/logo.svg)

**Your shop window, with the indicators that matter.** ARA 1295 organizes the
processes of a small shop — checkout, window display, stockroom, delivery,
customer care — and turns margin, conversion, satisfaction, tasks and stock
into a health score (0–100) per process, naming the bottleneck and the next
actions. Local and private: it runs only on your machine, with no cloud, no
telemetry and zero external dependencies (Rust standard library only).

## What it does

For each process you provide revenue, cost, conversion %, stock days,
satisfaction (0–10) and tasks done/total. ARA 1295 computes:

- **Margin** — `(revenue − cost) / revenue`, absolute and percent;
- **Health 0–100** — weighted blend: margin 30%, satisfaction 25%,
  conversion 20%, tasks 15%, stock 10% (stock is healthiest at 3–30 days;
  too little risks stockouts, too much traps cash on shelves);
- **Status** — thriving (≥75), stable (≥55), watch (≥40), critical (<40);
- **Bottleneck** — the weakest component, with three concrete next actions;
- **Shop totals** — revenue, cost, overall margin, mean health and how many
  processes need attention.

The web page is an emerald storefront: striped awning, KPI window panes and
yellow price tags on a shelf — tap a tag to inspect that process. The
interface is fully trilingual (EN default, PT, ES) with a visible selector
and the preference saved in `localStorage`.

## Demo (real output, fixed fictional data, 2026-12-17)

```text
$ ./bin/ara1295 demo
ARA 1295 — Small Shop Manager (demo, 2026-12-17)
- Checkout         health  81.5 thriving  margin  34.2% conv   32% sat 8.6 tasks 18/20 stock 12d -> margin: review_prices, cut_waste, renegotiate
- Customer care    health  80.7 thriving  margin  33.3% conv   27% sat 9.2 tasks 19/20 stock  5d -> margin: review_prices, cut_waste, renegotiate
- Delivery         health  75.5 thriving  margin  33.3% conv   24% sat 8.1 tasks 15/17 stock  9d -> conversion: improve_display, train_pitch, follow_up
- Window display   health  70.0 stable    margin  33.7% conv   18% sat 7.8 tasks 12/16 stock 21d -> conversion: improve_display, train_pitch, follow_up
- Stockroom        health  36.3 critical  margin   7.8% conv    9% sat 6.4 tasks 9/18 stock 68d -> margin: review_prices, cut_waste, renegotiate
5 processes · revenue $47200 · cost $32900 · overall margin 30.3% · mean health 68.8 · 1 need attention · best Checkout · worst Stockroom
```

![ARA 1295 screenshot](assets/print.png)

![Process health chart](assets/grafico.svg)

## How to run

Requires Rust (`cargo`). No external crates.

```sh
make demo        # deterministic demo
make serve       # web UI at http://127.0.0.1:12950
./bin/ara1295 analyze exemplo/loja.json   # analyze your own JSON
./bin/ara1295 grafico assets/grafico.svg  # regenerate the chart
./bin/ara1295 --version
./bin/ara1295 demo --lang pt              # CLI title in PT (also es)
```

Input format (`exemplo/loja.json`):

```json
{"processes": [{"process": "Checkout", "revenue": 18400, "cost": 12100,
  "conversion": 32, "stock_days": 12, "satisfaction": 8.6,
  "tasks_done": 18, "tasks_total": 20}]}
```

## API (local only, 127.0.0.1:12950)

- `GET /api/health` → `{"ok":true,"agente":"ara1295","porta":12950}`
- `GET /api/demo` → demo analysis as JSON
- `POST /api/analyze` → body like the example JSON, returns the analysis

## Tests

```sh
make check   # cargo test + chart diff + demo + analyze on the example
```

8 integration tests cover the demo ranking and totals, health/status
boundaries, bottleneck detection, validation errors, JSON parsing, chart
determinism, the trilingual page (same i18n key set in EN/PT/ES, selector,
`localStorage`) and the three linked READMEs.

## Privacy

Everything runs locally on `127.0.0.1:12950`. No external network, no CDN,
no telemetry, no accounts. Your shop numbers never leave your machine.

## Honest limits

ARA 1295 is a local organizer based on numbers you provide; the health
weights are a simple, transparent heuristic, not an audit. It does not
replace an accountant or business advisor — check tax, labor and licensing
rules with a qualified professional.

## License

MIT — Copyright (c) 2026 allyxzs. See [LICENSE](LICENSE).
