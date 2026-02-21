# Monitor de Consumo Energetico Domestico

App web para monitoramento de consumo de energia residencial. O usuario cadastra seus eletrodomesticos, informa o tempo de uso diario e o sistema calcula consumo, custo e fornece dicas de economia.

Projeto de extensao universitaria (Ciencia da Computacao) — tema **"Inovacao e Sustentabilidade"**.

## Funcionalidades

- Cadastro de eletrodomesticos com potencia (W) e tempo de uso diario
- Calculo de consumo em kWh e custo estimado em R$
- Ranking dos aparelhos que mais consomem
- Dicas personalizadas para reducao de consumo (chuveiro, ar-condicionado, computador, etc.)
- Historico mensal com grafico de barras comparativo
- Configuracao de tarifa de energia (R$/kWh)
- Interface interativa com HTMX (sem recarregar a pagina)

## Stack

| Camada   | Tecnologia                |
|----------|---------------------------|
| Backend  | Rust + Axum               |
| Frontend | Askama (templates) + HTMX |
| Banco    | SQLite (SQLx)             |
| CSS      | Pico CSS (tema verde)     |

## Estrutura do projeto

```
src/
  main.rs           — entrypoint, configura servidor
  lib.rs            — raiz da lib, re-exporta modulos
  models.rs         — structs de dominio
  errors.rs         — tipo de erro unificado
  calc.rs           — logica de calculo e dicas
  db.rs             — queries SQLx
  routes/           — handlers HTTP
templates/          — templates Askama
  partials/         — fragmentos HTMX
static/             — CSS
migrations/         — schema SQL
tests/              — testes de integracao
```

## Pre-requisitos

- [Rust](https://rustup.rs/) (stable)
- SQLite 3

## Como rodar

```bash
# Clonar o repositorio
git clone https://github.com/seu-usuario/monitor-consumo-energia.git
cd monitor-consumo-energia

# Rodar em modo dev
cargo run

# Acessar no navegador
# http://localhost:3000
```

As migracoes do banco rodam automaticamente ao iniciar o servidor.

## Testes

```bash
# Testes unitarios e de integracao
cargo test

# Lint
cargo clippy

# Verificar formatacao
cargo fmt --check
```

## Licenca

MIT
