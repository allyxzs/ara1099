<p align="center"><img src="assets/demo.gif" alt="ARA 1099 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1099 logo" width="120"></p>

# ARA 1099 — Central Suprema Mundo Físico

**A família ARA 10xx inteira num mapa lima→ciano — 99 agentes, 20 temas, 5 papéis + hub.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1099/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1099 é o catálogo e hub da família ARA 10xx (mundo físico & ambiente): rios, florestas, oceanos, clima urbano, qualidade do ar, solo, biodiversidade, energia solar e eólica, água potável, resíduos, reciclagem, mobilidade urbana, transporte público, estradas, pontes, prédios, iluminação pública, saneamento e agricultura urbana. Cada tema tem Monitor, Guia, Atlas, Guardião e Laboratório; cada cartão leva a `https://github.com/allyxzs/araNNNN`.

- Busca por nome, função ou número; filtro por tema e papel (Monitor/Guia/Atlas/Guardião/Laboratório)
- Contadores grandes: 99 agentes, 20 temas, 5 papéis + hub, exibidos agora
- Lacuna honesta: ara1001 é repositório antigo fora deste mapa — numeração salta ara1000 → ara1002, nada inventado
- Trilíngue EN (padrão) / PT / ES com preferência salva; CLI + API JSON local; demo offline determinística; gráfico SVG do próprio código

## Interface

![ARA 1099](assets/print.png)

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Rodar localmente

Sem dependências externas. Só biblioteca padrão.

```bash
./bin/ara1099 demo
./bin/ara1099 catalog pontes
./bin/ara1099 catalog --theme oceanos --role guide
./bin/ara1099 grafico assets/grafico.svg
./bin/ara1099 serve   # http://127.0.0.1:10990
make check
```

## Demo determinística

```text
ARA 1099 — Physical World Supreme Central (demo, 2026-12-17)
99 agents · 20 themes · 6 roles (incl. hub) · gap ara1001 (older repo, outside the map)
- monitor      Monitor        20
- atlas        Atlas          20
- guardian     Guardião       20
- lab          Laboratório    19
- guide        Guia           19
- hub          Central        1
- ara1000 Monitor de Rios                        https://github.com/allyxzs/ara1000
- ara1002 Atlas de Rios                          https://github.com/allyxzs/ara1002
- ara1003 Guardião de Rios                       https://github.com/allyxzs/ara1003
- ara1098 Guardião de Agricultura Urbana         https://github.com/allyxzs/ara1098
- ara1099 Central Suprema Mundo Físico           https://github.com/allyxzs/ara1099
```

## Exemplo de entrada

Veja [`exemplo/`](exemplo/) — dados fictícios e fixos (data de referência 2026-12-17), totalmente offline.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1099","porta":10990}` |
| GET | `/api/demo` | full catalog summary (99 agents) |
| GET | `/api/catalog?q=&theme=&role=` | search/filter the catalog |
| POST | `/api/catalog` | search with JSON `{"q":"pontes","theme":"","role":""}` |

## Testes

```bash
make test
make check   # tests + chart byte-for-byte diff + demo + example
```

## Privacidade

Roda só em `127.0.0.1:10990`, offline, sem telemetria, CDN ou nuvem. Catálogo embutido no binário; únicos links externos são os repositórios que você abrir. Interface trilíngue (EN padrão, PT, ES), preferência em `localStorage`.

## Limites honestos

Este hub é um catálogo com nomes/funções das definições da família, linkando cada repositório. Cada agente ARA 10xx é ferramenta local baseada em dados do usuário e **não** substitui órgãos oficiais de ambiente, águas, transporte ou defesa civil. Em emergência, siga as orientações oficiais.

## Licença

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
