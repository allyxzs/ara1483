# ARA 1483 — Space Telescope Atlas

**English** · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="ARA 1483 logo">

> From Hubble to JWST, the whole fleet on one local page.

## What it does

A local atlas of 16 great space telescopes — Hubble, JWST, Chandra, Gaia, Euclid and more — as fleet cards you can filter by wavelength band, status, agency and aperture, with statistics and an aperture chart. Highlights are written in English, Português and Español.

![print](assets/print.png)

## Deterministic offline demo

```console
$ ./bin/ara1483 demo
ARA 1483 — Space Telescope Atlas (demo, 2026-12-18)
- JWST            6.50 m  infrared    2021  NASA/ESA/CSA (active)
- Herschel        3.50 m  infrared    2009  ESA (retired)
- Hubble          2.40 m  optical     1990  NASA/ESA (active)
- Planck          1.50 m  microwave   2009  ESA (retired)
- Gaia            1.45 m  optical     2013  ESA (retired)
- Chandra         1.20 m  xray        1999  NASA (active)
16 telescopes · 10 active · largest JWST (6.5 m) · launches 1990-2023
```

## Chart

![grafico](assets/grafico.svg)

## Run it

```console
./bin/ara1483 serve        # http://127.0.0.1:14830
make check             # tests + demo + chart diff
```

The web interface is fully trilingual (English by default, Português, Español) with a visible selector and saved preference.

## JSON API (127.0.0.1 only)

- `GET /api/health` → `{"ok":true,"agente":"ara1483","porta":14830}`
- `GET /api/demo` → full fleet + statistics (JSON)
- `POST /api/filter` → body `{"band":"xray","status":"active","query":"","min_aperture":0}`

## Tests

Tests cover the core logic and the trilingual interface (EN/PT/ES dictionaries with identical keys, language selector, and the three linked READMEs).

```console
make test
```

## Privacy

Local-first and private: the server binds only to `127.0.0.1:14830`, no external network, no CDN, no telemetry, standard library only (Rust), zero dependencies. Your data never leaves your machine.

## Honest limits

Catalogue snapshot of 2026-12-18 with rounded apertures (Fermi/LAT has no mirror, listed as 0 m). Mission status changes — check NASA/ESA pages for the live picture.

## License

MIT © 2026 allyxzs
