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
  routes/          — handlers HTTP organizados por dominio
  models/          — structs de dominio e tipos do banco
  db/              — queries e migrações SQLx
templates/         — templates Askama (.html)
static/            — arquivos estaticos (CSS, JS, imagens)
migrations/        — migrações SQL
```

## Comandos

- `cargo run` — roda o servidor em modo dev
- `cargo build --release` — build de producao
- `cargo test` — roda testes
- `cargo clippy` — lint
- `cargo fmt --check` — verifica formatacao

## Convenções

- Código e comentários em inglês; UI e mensagens voltadas ao usuário em português (pt-BR).
- Usar `thiserror` para tipos de erro customizados.
- Queries SQL em arquivos separados ou via macros `sqlx::query!`.
- Cada handler retorna HTML (via Askama) ou fragmentos HTMX — sem JSON API separada.
- Valores monetários em centavos (i64) internamente; formatar para R$ apenas na camada de apresentação.
