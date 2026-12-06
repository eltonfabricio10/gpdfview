# Documentação do gpdfview — índice

Este é o índice único da documentação. Quando dois documentos
discordarem, vale a **fonte da verdade** indicada abaixo, não o
documento mais antigo.

## Fonte da verdade (vigente)

| Documento | Para quê |
|---|---|
| [`FEATURE_PARITY.md`](FEATURE_PARITY.md) | O que está implementado, parcial ou ausente — fonte da verdade sobre o estado do programa. |
| [`PLANO-MELHORIAS-2026-12-05.md`](PLANO-MELHORIAS-2026-12-05.md) | Sequência de trabalho vigente, em fases (0 a 10). |
| [`ANALISE-2026-12-05.md`](ANALISE-2026-12-05.md) | Análise profunda do repositório (2026-12-05). |
| [`PROJECT_AUDIT.md`](PROJECT_AUDIT.md) | Auditoria técnica (2026-11-03) — base histórica com achados e riscos. |
| [`IMPLEMENTATION_PLAN.md`](IMPLEMENTATION_PLAN.md) | Plano de implementação por blocos, criado a partir da auditoria. |
| [`EXECUTION_PLAN.md`](EXECUTION_PLAN.md) | Plano completo de execução (base 2026-11-27). |
| [`ARCHITECTURE.md`](ARCHITECTURE.md) | Arquitetura observada no código (snapshot 2026-11-03). |
| [`UI_REFERENCE.md`](UI_REFERENCE.md) | Referência visual do qpdfview para comparação de interface. |

## Documentos históricos (não usar como verdade atual)

Na raiz do repositório:

| Documento | Situação |
|---|---|
| `PLANO_DESENVOLVIMENTO.md` | **Arquivado em 2026-12-06 (Fase 1).** Plano anterior à auditoria; contradiz `FEATURE_PARITY.md` em quase todos os blocos. Conteúdo original preservado. |
| `Plano_de_Desenvolvimento_gpdfview.pdf` | PDF v1.0 do plano antigo (base do `PLANNING_ALIGNMENT_2026-11-02.md`). |
| `NEW_FEATURE_ROADMAP.md` | Roadmap histórico (2026-11-02); vários itens já foram implementados. |
| `NEXT_PHASE_SUMMARY.md` | Resumo de marco histórico (2026-11-03); versões, testes e afirmações de benchmark descrevem aquele momento, não o estado atual. |
| `PARITY_MATRIX.md` | Apenas um ponteiro para `docs/FEATURE_PARITY.md`. |
| `QPDFVIEW_PARITY_BLOCK_PLAN.md` | Plano de trabalho histórico (2026-11-02). |
| `AUDIT_EXECUTION_PLAN.md` | Registro de execução dos blocos 1–4 da auditoria, não um plano a seguir. |
| `STAGE_1_SUMMARY.md` / `STAGE_2_SUMMARY.md` | Resumos históricos das etapas 1 e 2 (2026-11-02). |
| `PLANNING_ALIGNMENT_2026-11-02.md` | Nota histórica de alinhamento do planejamento. |
| `BENCHMARK_REFERENCE.md` | Protocolo pretendido + medições **rotuladas como inválidas** — não usar os números como comparação. |

## Regras

- O `README.md` da raiz é a porta de entrada do projeto; ele não
  publica números de benchmark nem afirma licença sem ressalva.
- A licença do projeto é **GPL-2.0-or-later** desde 2026-12-06 (Fase 1),
  quando o conflito MIT × Poppler GPL foi resolvido pelo relicenciamento
  — ver a seção `License` do `README.md`. Os binários são distribuídos
  nos termos da GPL, com o código-fonte acompanhando.
- Novo documento de planejamento só entra aqui depois de passar por
  este índice.
