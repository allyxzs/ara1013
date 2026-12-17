# ARA 1013 — Guardián de Océanos

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo">

> Detecta riesgos oceánicos temprano y planifica la prevención.

## Qué hace

Protege los océanos y previene riesgos: puntúa derrames, acidificación, sobrepesca y tormentas con semáforos y acciones de prevención.

![print](assets/print.png)

## Ejemplo de la demo

```bash
./bin/ara1013 demo
./bin/ara1013 risco exemplo/risco.json
```

```json
{"agente":"ara1013","risco":59,"nivel":"high","prevencao":["containment-booms","port-inspection","co2-monitoring","shellfish-refuges","quota-review","marine-reserve"]}
```

## Gráfico generado por el propio código

![grafico](assets/grafico.svg)

```bash
./bin/ara1013 grafico assets/grafico.svg
```

## Cómo ejecutar

```bash
./bin/ara1013 serve   # http://127.0.0.1:10130
./bin/ara1013 --version
```

Idioma: Rust (standard library only, zero dependencies). The web interface is complete in English, Portuguese and Spanish, with a visible EN/PT/ES selector, saved preference (localStorage) and English by default.

## API

- `GET /api/health` → `{"ok":true,"agente":"ara1013","porta":10130}`
- `GET /api/demo`
- `POST /api/risco` (see `exemplo/risco.json`)

## Pruebas

```bash
make check
```

Tests cover the core logic, the deterministic chart, the three interface languages (same i18n keys in EN/PT/ES, selector, saved preference) and the three linked READMEs.

## Privacidad

Local y privado: el servidor escucha solo en `127.0.0.1`, usa solo la biblioteca estándar, sin red externa, CDN ni telemetría, y los datos de la demo son ficticios y fijos (fecha de referencia 2026-12-17).

## Límites honestos

Solo apoyo a la planificación; no sustituye a organismos ambientales, guardacostas ni alertas oficiales.

## Licencia

MIT © 2026 allyxzs — see [LICENSE](LICENSE).
