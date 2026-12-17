# ARA 1295 — Gestor de Pequenas Lojas

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![Demo do ARA 1295](assets/demo.gif)

![Logo do ARA 1295](assets/logo.svg)

**Sua vitrine, com os indicadores que importam.** O ARA 1295 organiza os
processos de uma pequena loja — caixa, vitrine, estoque, entregas,
atendimento — e transforma margem, conversão, satisfação, tarefas e estoque
numa nota de saúde (0–100) por processo, apontando o gargalo e as próximas
ações. Local e privado: roda só na sua máquina, sem nuvem, sem telemetria e
sem dependências externas (só a biblioteca padrão do Rust).

## O que ele faz

Para cada processo você informa receita, custo, conversão %, dias de
estoque, satisfação (0–10) e tarefas feitas/total. O ARA 1295 calcula:

- **Margem** — `(receita − custo) / receita`, absoluta e percentual;
- **Saúde 0–100** — mistura ponderada: margem 30%, satisfação 25%,
  conversão 20%, tarefas 15%, estoque 10% (estoque mais saudável entre 3 e
  30 dias; pouco demais arrisca falta, demais prende caixa na prateleira);
- **Status** — prosperando (≥75), estável (≥55), atenção (≥40), crítico (<40);
- **Gargalo** — o componente mais fraco, com três próximas ações concretas;
- **Totais da loja** — receita, custo, margem geral, saúde média e quantos
  processos precisam de atenção.

A página web é uma vitrine esmeralda: toldo listrado, painéis de indicadores
na janela e etiquetas amarelas de preço na prateleira — toque numa etiqueta
para inspecionar o processo. A interface é totalmente trilíngue (EN padrão,
PT, ES), com seletor visível e preferência salva no `localStorage`.

## Demo (saída real, dados fictícios fixos, 2026-12-17)

```text
$ ./bin/ara1295 demo
ARA 1295 — Small Shop Manager (demo, 2026-12-17)
- Checkout         health  81.5 thriving  margin  34.2% conv   32% sat 8.6 tasks 18/20 stock 12d -> margin: review_prices, cut_waste, renegotiate
- Customer care    health  80.7 thriving  margin  33.3% conv   27% sat 9.2 tasks 19/20 stock  5d -> margin: review_prices, cut_waste, renegotiate
- Delivery         health  75.5 thriving  margin  33.3% conv   24% sat 8.1 tasks 15/17 stock  9d -> conversion: improve_display, train_pitch, follow_up
- Window display   health  70.0 stable    margin  33.7% conv   18% sat 7.8 tasks 12/16 stock 21d -> conversion: improve_display, train_pitch, follow_up
- Stockroom        health  36.3 critical  margin   7.8% conv    9% sat 6.4 tasks 9/18 stock 68d -> margin: review_prices, cut_waste, renegotiate
5 processes · revenue $47200 · cost $32900 · overall margin 30.3% · mean health 68.8 · 1 need attention · best Checkout · worst Stockroom
```

![Print do ARA 1295](assets/print.png)

![Gráfico de saúde dos processos](assets/grafico.svg)

## Como rodar

Requer Rust (`cargo`). Nenhuma crate externa.

```sh
make demo        # demo determinística
make serve       # interface web em http://127.0.0.1:12950
./bin/ara1295 analyze exemplo/loja.json   # analise seu próprio JSON
./bin/ara1295 grafico assets/grafico.svg  # regenera o gráfico
./bin/ara1295 --version
./bin/ara1295 demo --lang pt              # título da CLI em PT (também es)
```

Formato de entrada (`exemplo/loja.json`):

```json
{"processes": [{"process": "Checkout", "revenue": 18400, "cost": 12100,
  "conversion": 32, "stock_days": 12, "satisfaction": 8.6,
  "tasks_done": 18, "tasks_total": 20}]}
```

## API (só local, 127.0.0.1:12950)

- `GET /api/health` → `{"ok":true,"agente":"ara1295","porta":12950}`
- `GET /api/demo` → análise da demo em JSON
- `POST /api/analyze` → corpo como o JSON de exemplo, retorna a análise

## Testes

```sh
make check   # cargo test + diff do gráfico + demo + analyze no exemplo
```

8 testes de integração cobrem ranking e totais da demo, limites de
saúde/status, detecção de gargalo, erros de validação, leitura de JSON,
determinismo do gráfico, a página trilíngue (mesmo conjunto de chaves i18n
em EN/PT/ES, seletor, `localStorage`) e os três READMEs linkados.

## Privacidade

Tudo roda localmente em `127.0.0.1:12950`. Sem rede externa, sem CDN, sem
telemetria, sem contas. Os números da sua loja nunca saem da sua máquina.

## Limites honestos

O ARA 1295 é um organizador local a partir de números que você fornece; os
pesos da saúde são uma heurística simples e transparente, não uma auditoria.
Não substitui contador nem consultor de negócios — confira regras fiscais,
trabalhistas e de licenciamento com um profissional qualificado.

## Licença

MIT — Copyright (c) 2026 allyxzs. Veja [LICENSE](LICENSE).
