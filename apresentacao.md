# Apresentação — Itinerário Extensionista

## Monitor de Consumo Energético Doméstico

Projeto de Extensão: Inovação e Sustentabilidade
Curso: Ciência da Computação

---

## Introdução

**Tema:** Consumo consciente de energia elétrica no ambiente doméstico.

**Problema:** Os moradores não conseguem identificar quais aparelhos mais consomem energia porque a conta de luz apresenta apenas o total em kWh, unidade que a maioria não compreende. Sem essa visibilidade, o desperdício persiste e compromete o orçamento familiar.

**ODS vinculados:** ODS 7 (Energia Limpa e Acessível) e ODS 12 (Consumo e Produção Responsáveis).

**Objetivo:** Desenvolver uma aplicação web gratuita que traduza dados técnicos de consumo em informação acessível em reais, permitindo decisões conscientes de economia.

---

## Aprofundamento

**Diagnóstico realizado:**

- Questionário aplicado com 6 moradores de diferentes perfis (jovens, adultos e idosos).
- 83% não compreendem o conceito de kWh.
- 83% mantêm aparelhos em stand-by sem perceber o desperdício.
- 67% adotam práticas de economia, mas apenas as mais básicas.
- 67% usariam a ferramenta com certeza; 33% talvez; nenhum descartou.

**Fontes consultadas:**

- INMETRO (potência dos eletrodomésticos)
- ANEEL (tarifas residenciais atualizadas)
- PROCEL/Eletrobras (hábitos de consumo doméstico)

**Iniciativas analisadas:** Simulador Enel, app Consumo Elétrico (Android) e Calculadora Brasil. Nenhuma reúne cadastro de aparelhos, custo em reais, ranking, dicas e histórico mensal em uma única ferramenta.

---

## Desenvolvimento

**Solução construída:** Aplicação web onde o morador cadastra seus eletrodomésticos a partir de uma lista com potências do INMETRO, informa o tempo de uso diário e visualiza:

- Custo estimado em reais de cada aparelho
- Ranking dos que mais gastam
- Dicas práticas de economia
- Comparativo mensal de consumo

**Tecnologias:** Rust (Axum), HTML + HTMX, SQLite, Pico CSS.

**Cronograma executado (fevereiro/2026):**

| Etapa | Período |
|-------|---------|
| Diagnóstico e questionário | 01 a 10/02 |
| Análise de dados e pesquisa | 11 a 16/02 |
| Planejamento e desenvolvimento | 16 a 22/02 |
| Testes e implantação presencial | 22 a 24/02 |

**Feedback dos moradores:**

- Elogiaram a visualização do custo em reais e o ranking de gastos.
- Sugeriram alertas de consumo e acesso remoto pelo celular.

---

## Conclusão

**Resultados:** A ferramenta respondeu ao problema inicial ao transformar dados técnicos em informação acessível. Os moradores conseguiram identificar quais aparelhos mais pesam na conta e tomar decisões concretas de economia.

**Limitações:**

- Acesso apenas presencial em computador local.
- Amostra pequena de 6 respondentes.
- Tarifa precisa ser atualizada manualmente.

**Aprendizados:** O problema não é falta de vontade de economizar, mas falta de ferramentas que traduzam informação técnica em linguagem compreensível. A extensão universitária permite conectar o conhecimento da academia com necessidades reais da comunidade.

**Próximos passos:** Disponibilizar acesso remoto, integrar atualização automática da tarifa e ampliar a base de usuários para validar o impacto em escala maior.
