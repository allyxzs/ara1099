<p align="center"><img src="assets/demo.gif" alt="ARA 1099 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1099 logo" width="120"></p>

# ARA 1099 — Central Suprema Mundo Físico

**Toda la familia ARA 10xx en un mapa lima→cian — 99 agentes, 20 temas, 5 roles + centro.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1099/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1099 es el catálogo y centro de la familia ARA 10xx (mundo físico y ambiente): ríos, bosques, océanos, clima urbano, calidad del aire, suelo, biodiversidad, energía solar y eólica, agua potable, residuos, reciclaje, movilidad urbana, transporte público, carreteras, puentes, edificios, iluminación pública, saneamiento y agricultura urbana. Cada tema tiene Monitor, Guía, Atlas, Guardián y Laboratorio; cada tarjeta enlaza a `https://github.com/allyxzs/araNNNN`.

- Busca por nombre, función o número; filtro por tema y rol (Monitor/Guía/Atlas/Guardián/Laboratorio)
- Contadores grandes: 99 agentes, 20 temas, 5 roles + centro, mostrados ahora
- Vacío honesto: ara1001 es un repositorio antiguo fuera de este mapa — la numeración salta ara1000 → ara1002, nada inventado
- Trilingüe EN (predeterminado) / PT / ES con preferencia guardada; CLI + API JSON local; demo determinista sin conexión; gráfico SVG del propio código

## Interfaz

![ARA 1099](assets/print.png)

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Ejecutar localmente

Sin dependencias externas. Solo biblioteca estándar.

```bash
./bin/ara1099 demo
./bin/ara1099 catalog pontes
./bin/ara1099 catalog --theme oceanos --role guide
./bin/ara1099 grafico assets/grafico.svg
./bin/ara1099 serve   # http://127.0.0.1:10990
make check
```

## Demo determinista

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

## Ejemplo de entrada

Mira [`exemplo/`](exemplo/) — datos ficticios y fijos (fecha de referencia 2026-12-17), totalmente sin conexión.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1099","porta":10990}` |
| GET | `/api/demo` | full catalog summary (99 agents) |
| GET | `/api/catalog?q=&theme=&role=` | search/filter the catalog |
| POST | `/api/catalog` | search with JSON `{"q":"pontes","theme":"","role":""}` |

## Pruebas

```bash
make test
make check   # tests + chart byte-for-byte diff + demo + example
```

## Privacidad

Corre solo en `127.0.0.1:10990`, sin conexión, telemetría, CDN ni nube. Catálogo incrustado en el binario; los únicos enlaces externos son los repositorios que abras. Interfaz trilingüe (EN predeterminado, PT, ES), preferencia en `localStorage`.

## Límites honestos

Este centro es un catálogo con nombres/funciones de las definiciones de la familia, enlazando cada repositorio. Cada agente ARA 10xx es una herramienta local basada en datos del usuario y **no** sustituye a organismos oficiales de ambiente, aguas, transporte o defensa civil. En una emergencia, sigue las indicaciones oficiales.

## Licencia

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
