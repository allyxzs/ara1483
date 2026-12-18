# ARA 1483 — Space Telescope Atlas

[English](README.md) · **Português** · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="ARA 1483 logo">

> Do Hubble ao JWST, a frota inteira numa página local.

## O que faz

Um atlas local de 16 grandes telescópios espaciais — Hubble, JWST, Chandra, Gaia, Euclid e mais — em cartões de frota filtráveis por faixa de comprimento de onda, situação, agência e abertura, com estatísticas e gráfico de aberturas. Destaques em inglês, português e espanhol.

![print](assets/print.png)

## Demo offline determinística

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

## Como rodar

```console
./bin/ara1483 serve        # http://127.0.0.1:14830
make check             # tests + demo + chart diff
```

The web interface is fully trilingual (English by default, Português, Español) with a visible selector and saved preference.

## API JSON (só 127.0.0.1)

- `GET /api/health` → `{"ok":true,"agente":"ara1483","porta":14830}`
- `GET /api/demo` → full fleet + statistics (JSON)
- `POST /api/filter` → body `{"band":"xray","status":"active","query":"","min_aperture":0}`

## Testes

Os testes cobrem o núcleo e a interface trilíngue (dicionários EN/PT/ES com as mesmas chaves, seletor de idioma e os três READMEs linkados).

```console
make test
```

## Privacidade

Local e privado: o servidor escuta só em `127.0.0.1:14830`, sem rede externa, sem CDN, sem telemetria, só biblioteca padrão (Rust), zero dependências. Seus dados nunca saem da sua máquina.

## Limites honestos

Catálogo de 2026-12-18 com aberturas arredondadas (o Fermi/LAT não tem espelho, consta 0 m). A situação das missões muda — confira NASA/ESA para o quadro atual.

## Licença

MIT © 2026 allyxzs
