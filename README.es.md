# ARA 1483 — Space Telescope Atlas

[English](README.md) · [Português](README.pt-BR.md) · **Español**

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="ARA 1483 logo">

> Del Hubble al JWST, toda la flota en una página local.

## Qué hace

Un atlas local de 16 grandes telescopios espaciales — Hubble, JWST, Chandra, Gaia, Euclid y más — en tarjetas de flota filtrables por banda, estado, agencia y apertura, con estadísticas y gráfico de aperturas. Destacados en inglés, portugués y español.

![print](assets/print.png)

## Demo offline determinista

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

## Gráfico

![grafico](assets/grafico.svg)

## Cómo ejecutarlo

```console
./bin/ara1483 serve        # http://127.0.0.1:14830
make check             # tests + demo + chart diff
```

The web interface is fully trilingual (English by default, Português, Español) with a visible selector and saved preference.

## API JSON (solo 127.0.0.1)

- `GET /api/health` → `{"ok":true,"agente":"ara1483","porta":14830}`
- `GET /api/demo` → full fleet + statistics (JSON)
- `POST /api/filter` → body `{"band":"xray","status":"active","query":"","min_aperture":0}`

## Pruebas

Las pruebas cubren el núcleo y la interfaz trilingüe (diccionarios EN/PT/ES con las mismas claves, selector de idioma y los tres README enlazados).

```console
make test
```

## Privacidad

Local y privado: el servidor escucha solo en `127.0.0.1:14830`, sin red externa, sin CDN, sin telemetría, solo biblioteca estándar (Rust), cero dependencias. Tus datos nunca salen de tu máquina.

## Límites honestos

Catálogo del 2026-12-18 con aperturas redondeadas (Fermi/LAT no tiene espejo, figura 0 m). El estado de las misiones cambia — consulta NASA/ESA para el panorama actual.

## Licencia

MIT © 2026 allyxzs
