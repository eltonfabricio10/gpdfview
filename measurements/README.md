# measurements/ — artefatos históricos, NÃO usar como comparação

Os arquivos desta pasta foram registrados com métodos que não medem a
mesma coisa e **não servem como evidência de desempenho comparável**
entre gpdfview e qpdfview. Estão conservados apenas como registro
histórico, até existir o protocolo confiável do Bloco 10
(`docs/IMPLEMENTATION_PLAN.md`).

- `gpdfview_benchmark.tsv` — 4 linhas, todas `1005 ms / ~2,3 MB /
  started`: artefato de timeout/kill, não medição.
- `qpdfview_baseline_open_first_page.json` — 327–336 ms / 112–120 MB:
  medido com `sleep 0.3` fixo e kill; o "tempo" é o próprio sleep.
- `qpdfview_baseline.txt` — mesmos valores do JSON, mesmo método.
- `qpdfview_open_baseline.txt` — zero dados: só erros de
  `/usr/bin/time` inexistente.

Ver `BENCHMARK_REFERENCE.md` e `docs/PROJECT_AUDIT.md` (§7).
