# CLAUDE.md

## Projeto

Monitor de Consumo Energetico Domestico — app web onde o usuario cadastra eletrodomesticos, informa tempo de uso diario e o sistema calcula consumo (kWh), custo estimado (R$), ranking de gastos, dicas de economia e comparativo mensal.

Projeto de extensao universitaria (Ciencia da Computacao) com tema "Inovacao e Sustentabilidade".

## Stack

- **Backend:** Rust com Axum
- **Frontend:** HTML renderizado no servidor (templates Askama) + HTMX para interatividade
- **Banco de dados:** SQLite via SQLx
- **CSS:** classless/minimal (Pico CSS ou similar)

## Estrutura do projeto

```
src/
  main.rs          — entrypoint, configura rotas e servidor
  lib.rs           — raiz da lib, re-exporta módulos
  models.rs        — structs de domínio (Appliance, Settings, MonthlySnapshot, etc.)
  errors.rs        — tipo AppError unificado (thiserror)
  calc.rs          — lógica de cálculo (kWh, custo, dicas) + testes unitários
  db.rs            — queries SQLx (CRUD appliances, settings, snapshots)
  routes/
    mod.rs         — configuração do router (rotas + middleware)
    dashboard.rs   — GET / (painel principal com ranking e dicas)
    appliances.rs  — CRUD de eletrodomésticos
    history.rs     — snapshots mensais
    settings.rs    — configuração de tarifa
templates/
  base.html        — layout base (nav, Pico CSS, HTMX)
  dashboard.html   — painel principal
  appliances.html  — gestão de aparelhos
  history.html     — histórico mensal
  settings.html    — configurações
  partials/        — fragmentos HTMX
    appliance_row.html
    snapshot_row.html
static/
  style.css        — overrides Pico CSS (tema verde)
migrations/
  001_initial.sql  — schema (appliances, monthly_snapshots, settings)
tests/
  routes.rs        — testes de integração dos handlers
```

## Comandos

- `cargo run` — roda o servidor em modo dev
- `cargo build --release` — build de producao
- `cargo test` — roda testes
- `cargo clippy` — lint
- `cargo fmt --check` — verifica formatacao

## Dependências principais

| Crate              | Uso                                |
|--------------------|------------------------------------|
| axum 0.8           | Framework web                      |
| askama 0.15        | Templates HTML                     |
| sqlx 0.8           | Acesso ao SQLite (async, migrate)  |
| tower-http 0.6     | Servir arquivos estáticos, tracing |
| tracing 0.1        | Logging estruturado                |
| thiserror 2        | Tipos de erro                      |
| serde 1            | Deserialização de formulários      |
| chrono 0.4         | Data/hora para snapshots           |

## Convenções

- Código e comentários em inglês; UI e mensagens voltadas ao usuário em português (pt-BR).
- Usar `thiserror` para tipos de erro customizados.
- Queries SQL via `sqlx::query_as` com SQL inline.
- Cada handler retorna HTML (via Askama) ou fragmentos HTMX — sem JSON API separada.
- Valores monetários em centavos (i64) internamente; formatar para R$ apenas na camada de apresentação.
- Tarifa armazenada como centavos × 1000 (ex: 65600 = R$ 0,656/kWh).
- Cálculos puros ficam em `calc.rs`; acesso ao banco em `db.rs`.
