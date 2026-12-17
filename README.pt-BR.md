# ARA 1013 — Guardião de Oceanos

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo">

> Detecte riscos oceânicos cedo e planeje a prevenção.

## O que faz

Protege e previne riscos em oceanos: pontua derramamento, acidificação, sobrepesca e tempestade com semáforos e ações de prevenção.

![print](assets/print.png)

## Exemplo da demo

```bash
./bin/ara1013 demo
./bin/ara1013 risco exemplo/risco.json
```

```json
{"agente":"ara1013","risco":59,"nivel":"high","prevencao":["containment-booms","port-inspection","co2-monitoring","shellfish-refuges","quota-review","marine-reserve"]}
```

## Gráfico gerado pelo próprio código

![grafico](assets/grafico.svg)

```bash
./bin/ara1013 grafico assets/grafico.svg
```

## Como rodar

```bash
./bin/ara1013 serve   # http://127.0.0.1:10130
./bin/ara1013 --version
```

Idioma: Rust (standard library only, zero dependencies). The web interface is complete in English, Portuguese and Spanish, with a visible EN/PT/ES selector, saved preference (localStorage) and English by default.

## API

- `GET /api/health` → `{"ok":true,"agente":"ara1013","porta":10130}`
- `GET /api/demo`
- `POST /api/risco` (see `exemplo/risco.json`)

## Testes

```bash
make check
```

Tests cover the core logic, the deterministic chart, the three interface languages (same i18n keys in EN/PT/ES, selector, saved preference) and the three linked READMEs.

## Privacidade

Local e privado: o servidor escuta só em `127.0.0.1`, usa só a biblioteca padrão, sem rede externa, CDN ou telemetria, e os dados da demo são fictícios e fixos (data de referência 2026-12-17).

## Limites honestos

Apoio ao planejamento apenas; não substitui órgãos ambientais, guarda costeira ou alertas oficiais.

## Licença

MIT © 2026 allyxzs — see [LICENSE](LICENSE).
