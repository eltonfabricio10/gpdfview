> **⚠️ Documento histórico — arquivado em 2026-12-06 (Fase 1).** Este
> plano foi escrito antes da auditoria de 2026-11-03 e não reflete o
> estado atual do programa: quase todos os blocos contradizem
> `docs/FEATURE_PARITY.md` (ex.: menu bar "Pendente", diálogo de
> configurações "Não existe", contador de página "1 / 1"), e a estimativa
> de "20–25 horas" não se confirmou. Não use este arquivo como plano
> vigente. A fonte da verdade sobre o que está implementado é
> `docs/FEATURE_PARITY.md`; a sequência de trabalho vigente é
> `docs/PLANO-MELHORIAS-2026-12-05.md`. O conteúdo original foi
> preservado abaixo, sem alterações.

# Plano de Desenvolvimento — gpdfview

Objetivo: transformar o gpdfview em um leitor de PDF sólido e completo, chegando o mais próximo possível da experiência do qpdfview.

---

## Bloco 1 — Unificar dependências e limpar warnings

**Status:** Pronto para começar

**Arquivos:** `Cargo.toml`, `src/sidebar.rs`, `src/window.rs`

**Tarefas:**
- Remover `glib = "0.20"` do `Cargo.toml`
- Atualizar todos os imports `glib::` para `gtk4::glib::`
- Verificar compilação sem warnings
- Remover `#[allow(deprecated)]` quando possível

---

## Bloco 2 — Menu bar completa

**Status:** Pendente

**Referência:** Screenshots do qpdfview — menus Arquivo, Editar, Exibir, Abas, Marcadores, Ajuda

**Arquivos:** `src/window.rs` (menu_bar já existe, expandir)

**Tarefas:**
- **Arquivo:** Abrir (Ctrl+O), Fechar aba (Ctrl+W), Sair (Ctrl+Q)
- **Editar:** Copiar (Ctrl+C), Selecionar tudo, Configurações
- **Exibir:** Submenu Layout (Contínuo/Páginas duplas/Duas páginas com capa/Várias páginas), Submenu Zoom (Ampliar/Reduzir/Tamanho original/Ajustar largura/Ajustar tamanho), Tela cheia (F11), Apresentação (F12)
- **Abas:** Aba anterior (Ctrl+PgUp), Próxima aba (Ctrl+PgDown), Fechar aba, Fechar todas, Fechar todas exceto atual
- **Marcadores:** Anterior/Próximo, Adicionar (Ctrl+B), Remover, Remover todos
- **Ajuda:** Conteúdo (F1), Sobre

---

## Bloco 3 — Toolbar

**Status:** Parcial (básicos existem, faltam zoom presets e page counter)

**Arquivos:** `src/window.rs`

**Tarefas:**
- Page counter: "1 / 152" (atual: "1 / 1")
- Zoom combobox: 50%, 75%, 100%, 150%, 200%, Fit Width, Fit Page
- Zoom in/out buttons
- Separadores visuais entre grupos de botões
- Fullscreen e presentation buttons já existem

---

## Bloco 4 — Context menu (right-click)

**Status:** Não existe

**Arquivos:** `src/window.rs`

**Tarefas:**
- Menu no canvas com grupos separados
- Navegação: Página anterior/Próxima/Primeira/Última, Pular para página...
- Busca: Localizar anterior/próxima, Cancelar busca
- Ações: Copiar para área de transferência, Selecionar tudo
- Configurações link

---

## Bloco 5 — Dialog de configurações

**Status:** Não existe

**Arquivos:** `src/dialogs.rs` (criar), `src/session.rs` (persistência)

**Tarefas:**
- Dialog com 5 abas (gtk4::Notebook)
- **Comportamento:** restaurar abas/marcadores/config, intervalo de salvamento, sync
- **Gráficos:** renderização, cache size (32MB), pré-busca, thumbnail size (150px)
- **Interface:** tema, largura da sidebar, mostrar toolbar
- **Atalhos:** tabela editável de shortcuts (reutilizar sistema existente)
- **Modificadores:** scroll wheel zoom modifier, botão do meio
- Botões: Padrões, OK, Cancelar

---

## Bloco 6 — Search bar inferior

**Status:** Parcial (busca existe, faltam filtros e UX)

**Arquivos:** `src/window.rs`, `src/rendering.rs`

**Tarefas:**
- Checkbox: Diferenciar maiúsculas/minúsculas
- Checkbox: Palavras inteiras
- Checkbox: Destacar tudo
- Botões: prev/next result
- Contador de ocorrências (ex: "3/12")
- Fechar barra (X)
- Navegação com F3/Shift+F3

---

## Bloco 7 — Ícones e tema visual

**Status:** Ícones disponíveis em `/home/elton/Downloads/qpdfview/icons/`

**Arquivos:** `src/ui_helpers.rs`, `src/window.rs`

**Tarefas:**
- Copiar SVGs para `gpdfview/icons/`
- Aplicar ícones em toolbar buttons
- Aplicar ícones em menu items
- Aplicar ícones em tabs da sidebar
- Garantir compatibilidade com tema Adwaita (usar `icon_name` quando possível)

---

## Bloco 8 — Polish visual e layout

**Status:** Pendente

**Arquivos:** `src/window.rs`, `src/sidebar.rs`, CSS

**Tarefas:**
- CSS para page number display (monospace, centralizado)
- CSS para zoom combobox
- CSS para FlowBox thumbnails (spacing, hover, selected)
- CSS para StackSwitcher da sidebar
- CSS para search bar
- Ajustar larguras padrão: sidebar 220px, min 136px
- Garantir responsividade

---

## Bloco 9 — Correção de bugs e estabilidade

**Status:** Em andamento (thumbnails scroll bug em fixação)

**Arquivos:** `src/sidebar.rs`, `src/rendering.rs`, `src/app.rs`

**Tarefas:**
- Thumbnail scroll ao clicar (prioridade)
- Resize debounce da sidebar
- Tab switching atualiza sidebars
- Fechar documento limpa estado
- Zoom Fit em todos os modos
- Busca highlight no canvas
- Impressão: não perder trabalhos ao trocar de aba

---

## Bloco 10 — Teste de integração

**Status:** Pendente

**Tarefas:**
- Fluxo completo: abrir → navegar → thumbnails → busca → zoom → layout → marcadores → abas → config → context menu → fullscreen → persistência
- Testar PDFs grandes (>100 páginas)
- Testar PDFs pequenos (1-5 páginas)
- Testar troca de abas
- Testar fechar e reabrir (persistência)

---

## Prioridade

| Bloco | Prioridade | Esforço |
|-------|-----------|---------|
| 1 — Dependências | **Crítica** | 1-2h |
| 2 — Menu bar | Alta | 3-4h |
| 3 — Toolbar zoom | Alta | 2h |
| 4 — Context menu | Média | 2h |
| 5 — Configurações | Média | 3-4h |
| 6 — Search bar UX | Média | 2h |
| 7 — Ícones | Baixa | 1-2h |
| 8 — Polish CSS | Baixa | 2-3h |
| 9 — Bugs | **Crítica** | 2-3h |
| 10 — Testes | Alta | 2h |

**Esforço total estimado:** 20-25 horas
