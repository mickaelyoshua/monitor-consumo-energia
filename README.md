# Monitor de Consumo Energetico Domestico

App web para monitoramento de consumo de energia residencial. O usuario cadastra seus eletrodomesticos, informa o tempo de uso diario e o sistema calcula consumo, custo e fornece dicas de economia.

Projeto de extensao universitaria (Ciencia da Computacao) — tema **"Inovacao e Sustentabilidade"**.

## Funcionalidades

- Cadastro de eletrodomesticos com potencia (W) e tempo de uso diario
- Calculo de consumo em kWh e custo estimado em R$
- Ranking dos aparelhos que mais consomem
- Dicas personalizadas para reducao de consumo
- Comparativo mensal de evolucao do consumo

## Stack

| Camada   | Tecnologia             |
|----------|------------------------|
| Backend  | Rust + Axum            |
| Frontend | Askama (templates) + HTMX |
| Banco    | SQLite (SQLx)          |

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

## Licenca

MIT
