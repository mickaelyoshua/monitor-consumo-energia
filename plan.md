## Plan: Implementacao completa do Monitor de Consumo Energetico

### Context

O repositorio contem apenas CLAUDE.md, README.md e .gitignore. Nao existe nenhum codigo Rust, schema de banco, template ou arquivo estatico. Precisamos construir a aplicacao inteira do zero.

### Goal

Entregar uma aplicacao web funcional em Rust (Axum + Askama + HTMX + SQLite) onde o usuario cadastra eletrodomesticos, visualiza consumo/custo, ve um ranking de gastos, recebe dicas de economia e acompanha a evolucao mensal.

### Approach

**Server-side rendering com HTMX** — toda logica no backend, sem SPA. HTMX cuida de interacoes dinamicas (adicionar/remover aparelhos, atualizar dashboard) sem recarregar a pagina inteira. SQLite como banco por ser zero-config e ideal para o escopo academico. Pico CSS para estilizacao minimalista sem build step.

Alternativas descartadas:
- **Leptos/Yew (SPA Rust)** — complexidade desnecessaria para o escopo, compilacao WASM aumenta tempo de build.
- **Tera templates** — Askama tem checagem em tempo de compilacao, mais seguro.
- **PostgreSQL** — overhead de infraestrutura desnecessario para projeto academico.

### Steps

#### Fase 1: Esqueleto do projeto

**1. Criar Cargo.toml com todas as dependencias**
— **Arquivo:** `Cargo.toml`
— **Mudancas:** Definir crate name, edition 2021, dependencias: axum 0.8, askama 0.15, askama_web 0.15 (feature axum-0.8), sqlx 0.8 (features: runtime-tokio, sqlite, migrate), tower-http 0.6 (feature fs), thiserror 2, serde 1 (feature derive), tokio 1 (feature full), chrono 0.4 (feature serde).

**2. Criar estrutura de diretorios**
— **Arquivos:** `src/main.rs`, `src/routes/mod.rs`, `src/models/mod.rs`, `src/db/mod.rs`, `templates/`, `static/`, `migrations/`
— **Mudancas:** Criar todos os diretorios e arquivos mod.rs vazios como placeholder.

**3. Criar migracao SQL inicial**
— **Arquivo:** `migrations/001_initial.sql`
— **Mudancas:** Criar tabelas:
  - `appliances` (id INTEGER PK, name TEXT, power_watts INTEGER, daily_usage_minutes INTEGER, created_at TEXT)
  - `monthly_snapshots` (id INTEGER PK, month TEXT UNIQUE, total_kwh REAL, total_cost_cents INTEGER, created_at TEXT)
  - `settings` (id INTEGER PK, tariff_cents_per_kwh INTEGER DEFAULT 65600) — valor padrao ~R$0.656/kWh (media Brasil)

#### Fase 2: Camada de dados

**4. Definir models**
— **Arquivo:** `src/models/mod.rs`
— **Mudancas:** Structs:
  - `Appliance { id: i64, name: String, power_watts: i64, daily_usage_minutes: i64, created_at: String }`
  - `MonthlySnapshot { id: i64, month: String, total_kwh: f64, total_cost_cents: i64, created_at: String }`
  - `Settings { id: i64, tariff_cents_per_kwh: i64 }`
  - `NewAppliance { name: String, power_watts: i64, daily_usage_minutes: i64 }` (form input, Deserialize)
  - `ApplianceWithConsumption` — struct derivada para exibicao com campos calculados (daily_kwh, monthly_kwh, monthly_cost_cents)

**5. Definir erros customizados**
— **Arquivo:** `src/errors.rs`
— **Mudancas:** `AppError` enum com variantes Database(sqlx::Error) e NotFound. Implementar `IntoResponse` para retornar paginas de erro HTML.

**6. Implementar camada de banco (queries)**
— **Arquivo:** `src/db/mod.rs`
— **Mudancas:** Funcoes async:
  - `list_appliances(pool) -> Vec<Appliance>`
  - `get_appliance(pool, id) -> Option<Appliance>`
  - `create_appliance(pool, new) -> Appliance`
  - `delete_appliance(pool, id)`
  - `get_settings(pool) -> Settings`
  - `update_tariff(pool, cents)`
  - `save_snapshot(pool, month, kwh, cost_cents)`
  - `list_snapshots(pool) -> Vec<MonthlySnapshot>`

#### Fase 3: Logica de negocio

**7. Implementar calculos de consumo**
— **Arquivo:** `src/calc.rs`
— **Mudancas:** Funcoes puras:
  - `daily_kwh(power_watts, daily_usage_minutes) -> f64` — formula: (watts * minutos / 60) / 1000
  - `monthly_kwh(daily_kwh) -> f64` — daily_kwh * 30
  - `cost_cents(kwh, tariff_cents_per_kwh) -> i64` — (kwh * tariff) arredondado
  - `enrich_appliances(appliances, tariff) -> Vec<ApplianceWithConsumption>` — calcula campos derivados
  - `generate_tips(appliances_with_consumption) -> Vec<String>` — dicas baseadas em regras simples (ex: chuveiro > 30min, PC ligado > 8h, etc.)

#### Fase 4: Templates e layout

**8. Criar template base (layout)**
— **Arquivo:** `templates/base.html`
— **Mudancas:** HTML5 com Pico CSS (CDN), htmx.min.js (CDN), nav com links (Dashboard, Aparelhos, Historico), bloco de conteudo via Askama block inheritance.

**9. Criar template do Dashboard**
— **Arquivo:** `templates/dashboard.html`
— **Mudancas:** Extends base.html. Mostra:
  - Cards com totais (consumo mensal kWh, custo mensal R$, quantidade de aparelhos)
  - Tabela-ranking dos aparelhos ordenados por consumo (maior para menor)
  - Secao de dicas personalizadas

**10. Criar templates de Aparelhos (CRUD)**
— **Arquivos:** `templates/appliances.html`, `templates/partials/appliance_row.html`, `templates/partials/appliance_form.html`
— **Mudancas:**
  - `appliances.html` — lista de aparelhos em tabela com botao de excluir (hx-delete) e formulario de adicionar (hx-post)
  - `appliance_row.html` — partial HTMX: uma linha `<tr>` para swap apos adicionar
  - `appliance_form.html` — formulario com campos: nome, potencia (W), uso diario (minutos)

**11. Criar template de Historico Mensal**
— **Arquivo:** `templates/history.html`
— **Mudancas:** Extends base.html. Tabela com snapshots mensais (mes, kWh, R$). Botao "Salvar snapshot do mes atual" (hx-post). Grafico simples via barras CSS puras (div com width proporcional ao valor).

**12. Criar template de Configuracoes**
— **Arquivo:** `templates/settings.html`
— **Mudancas:** Extends base.html. Formulario para alterar tarifa (R$/kWh). Input numerico, hx-post para salvar sem reload.

#### Fase 5: Rotas e handlers

**13. Implementar rotas do Dashboard**
— **Arquivo:** `src/routes/dashboard.rs`
— **Mudancas:** `GET /` — busca aparelhos, calcula consumos, gera tips, renderiza dashboard.html.

**14. Implementar rotas de Aparelhos**
— **Arquivo:** `src/routes/appliances.rs`
— **Mudancas:**
  - `GET /appliances` — lista aparelhos, renderiza appliances.html
  - `POST /appliances` — cria aparelho (Form<NewAppliance>), retorna partial appliance_row.html (HTMX swap)
  - `DELETE /appliances/:id` — deleta aparelho, retorna vazio (HTMX remove)

**15. Implementar rotas de Historico**
— **Arquivo:** `src/routes/history.rs`
— **Mudancas:**
  - `GET /history` — lista snapshots, renderiza history.html
  - `POST /history/snapshot` — calcula totais atuais e salva snapshot do mes corrente

**16. Implementar rotas de Configuracoes**
— **Arquivo:** `src/routes/settings.rs`
— **Mudancas:**
  - `GET /settings` — mostra configuracoes atuais
  - `POST /settings/tariff` — atualiza tarifa

**17. Implementar mod.rs das rotas**
— **Arquivo:** `src/routes/mod.rs`
— **Mudancas:** Funcao `create_router(pool) -> Router` que monta todas as rotas e nest_service para /static.

#### Fase 6: Entrypoint e integracao

**18. Implementar main.rs**
— **Arquivo:** `src/main.rs`
— **Mudancas:**
  - Criar SqlitePool com `sqlite://data.db?mode=rwc`
  - Rodar migracoes
  - Garantir que registro de settings existe (insert or ignore)
  - Montar router via `routes::create_router`
  - Bind na porta 3000 e servir

**19. Adicionar arquivos estaticos**
— **Arquivo:** `static/style.css`
— **Mudancas:** CSS customizado minimo (override de Pico CSS se necessario, cores tema verde/sustentabilidade).

#### Fase 7: Verificacao

**20. Compilar e testar manualmente**
— Rodar `cargo build`, corrigir erros de compilacao.
— Rodar `cargo clippy` e `cargo fmt`.
— Rodar a aplicacao e testar fluxos no navegador.

### Files affected

| Arquivo | O que muda |
|---|---|
| `Cargo.toml` | Novo — dependencias do projeto |
| `migrations/001_initial.sql` | Novo — schema do banco |
| `src/main.rs` | Novo — entrypoint |
| `src/errors.rs` | Novo — tipo AppError |
| `src/calc.rs` | Novo — logica de calculo e dicas |
| `src/models/mod.rs` | Novo — structs de dominio |
| `src/db/mod.rs` | Novo — queries SQL |
| `src/routes/mod.rs` | Novo — montagem do router |
| `src/routes/dashboard.rs` | Novo — handler do dashboard |
| `src/routes/appliances.rs` | Novo — handlers CRUD aparelhos |
| `src/routes/history.rs` | Novo — handlers historico |
| `src/routes/settings.rs` | Novo — handlers configuracoes |
| `templates/base.html` | Novo — layout base |
| `templates/dashboard.html` | Novo — pagina principal |
| `templates/appliances.html` | Novo — pagina de aparelhos |
| `templates/partials/appliance_row.html` | Novo — partial HTMX |
| `templates/partials/appliance_form.html` | Novo — formulario |
| `templates/history.html` | Novo — historico mensal |
| `templates/settings.html` | Novo — configuracoes |
| `static/style.css` | Novo — estilos customizados |

### Performance impact

Nenhum impacto relevante. SQLite com pool de 5 conexoes e mais que suficiente para uso local/academico. Templates Askama sao compilados em tempo de build (zero overhead em runtime). HTMX faz requests parciais, reduzindo transferencia de dados.

### Risks and open questions

1. **askama_web vs askama_axum** — A integracao Askama com Axum 0.8 usa `askama_web` com feature `axum-0.8`. Se houver incompatibilidade de versoes, fallback para implementar `IntoResponse` manualmente (trivial).
2. **sqlx offline mode** — `query_as!` macro precisa de `DATABASE_URL` em build time. Mitigacao: usar `query_as` (sem macro, sem checagem em compile-time) para simplificar, ou configurar `.env` com `DATABASE_URL`.
3. **Tarifa de energia** — O valor padrao (R$0.656/kWh) e uma aproximacao. O usuario pode alterar via configuracoes.

### Rollback strategy

`git revert` do commit. Como e um projeto novo sem usuarios, o risco e minimo.

### Testing strategy

- `cargo build` — compilacao sem erros
- `cargo clippy` — sem warnings
- Teste manual: adicionar 3-4 aparelhos, verificar calculos, excluir um, salvar snapshot, alterar tarifa
- Verificar que HTMX funciona (adicionar/remover sem reload de pagina)

### Out of scope

- Autenticacao/login de usuarios (projeto single-user)
- Deploy em producao (Docker, CI/CD)
- Testes automatizados (podem ser adicionados depois)
- Graficos avancados (Chart.js etc) — usaremos barras CSS simples
- PWA/offline support
- Internacionalizacao (app somente em pt-BR)
