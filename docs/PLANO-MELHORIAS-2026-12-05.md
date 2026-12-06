# Plano de melhorias e correções — gpdfview

**Repositório:** `eltonfabricio10/gpdfview` — visualizador de PDF para Linux, Rust + GTK4/libadwaita + Poppler.
**Base:** análise profunda de 2026-12-05, commit `51c6aa3` (ver `docs/ANALISE-2026-12-05.md`).
**Premissa central: o programa não abre atualmente.** Por isso a Fase 0 vem antes de tudo: nada de novas funcionalidades enquanto o programa não abrir, e cada fase só começa depois da anterior provada em execução — não em documento.

## Fase 0 — Fazer o programa abrir (diagnóstico, antes de qualquer correção)

Objetivo: o programa abre, mostra a janela e abre um PDF simples. Sem isso, nada mais conta.

1. Rodar `cargo build` e anotar o primeiro erro (dependência, versão do Rust, `pkg-config` do GTK4/libadwaita/poppler-glib). Resolver só o que impede o build.
2. Rodar `cargo test` e anotar o que falha. Testes falhando indicam o que quebrou desde o último commit.
3. Rodar o binário com `RUST_BACKTRACE=1` e anotar onde ele morre: inicialização do GTK/Adwaita, criação da janela, leitura da sessão ou abertura do último documento.
4. Checar as causas mais prováveis de não abrir, nesta ordem:
   - Dependências do sistema ausentes (GTK4, libadwaita, poppler-glib, CUPS/`lp`).
   - Sessão corrompida: apagar (com backup) os arquivos em `~/.local/share/gpdfview/` (`recent.txt`, `last_document.txt`, `document_state.txt`, `window_state.txt`) e tentar abrir de novo. Um caminho inválido nos recentes é reaberto automaticamente na inicialização e pode travar a abertura.
   - Wayland vs. X11: tentar com `GDK_BACKEND=x11` e com `GDK_BACKEND=wayland` e anotar a diferença.
   - PDF padrão corrompido sendo reaberto: abrir com um PDF simples conhecido, sem restaurar sessão.
5. Registrar o erro exato encontrado e a correção, neste arquivo, antes de seguir.

**Critério de saída:** `cargo run -- tests/fixtures/small.pdf` abre a janela e mostra a primeira página.

## Fase 1 — Legalidade e confiança (antes de qualquer feature)

1. Decidir a licença: o README declara MIT, mas o Poppler é GPL. Resolver com revisão legal — ou relicenciar como GPL, ou trocar o motor de PDF. Até decidir, colocar a ressalva no README e não distribuir binário.
2. Arquivar `PLANO_DESENVOLVIMENTO.md` com banner de histórico (ou reescrevê-lo a partir de `FEATURE_PARITY.md`); consolidar os planos duplicados num único índice em `docs/README.md` com fonte da verdade.
3. Rotular as medições atuais de benchmark como inválidas e tirar os números comparativos do README até existir um protocolo confiável.

**Critério de saída:** README sem afirmação falsa de licença e sem número de benchmark inválido.

## Fase 2 — Thread-safety do Poppler

1. Cobrir `find_text_in_page` e `find_text_rectangles_in_page` com o lock global (ou removê-las, já que hoje são código morto).
2. Recuperar lock envenenado com `into_inner()` em vez de matar o Poppler até reiniciar.
3. Guardar o `JoinHandle` do worker, tratar `Disconnected` no `poll()` com erro visível + tentativa de recuperação, e dar timeout ao estado "Renderizando…".

**Critério de saída:** busca e render concorrentes não travam nem derrubam o worker; worker morto vira erro visível, não tela congelada.

## Fase 3 — Abertura, senha e validação

1. Suporte a PDF com senha: passar a senha a `Document::from_file`, com prompt na interface e erro distinto entre "precisa de senha" e "arquivo corrompido", mais fixture criptografado nos testes.
2. Validar conteúdo na abertura (magic `%PDF` / tentativa de parse) e só registrar em recentes e em último documento **após** a primeira abertura bem-sucedida.

**Critério de saída:** PDF corrompido não entra nos recentes nem é reaberto na inicialização; PDF com senha pede a senha.

## Fase 4 — Documento ativo e fechamento

1. Registro de documento ativo com id estável; sem documento ativo, as ações ficam desabilitadas em vez de agir no documento inicial.
2. Unificar os dois "fechar documento" num só caminho (o que limpa tudo).
3. Quebrar o `Rc` forte do controlador inicial nas closures e trocar o timer de 16 ms por aba por poll sob demanda.

**Critério de saída:** fechar a última aba não deixa estado fantasma nem timer rodando; abrir/fechar 20 abas não acumula threads.

## Fase 5 — Impressão

1. Validar a faixa de páginas contra `n_pages` e chamar `validate_pdf_path` antes do envio direto; corrigir `normalize_print_page_range("range")`.
2. Detectar `lp`/CUPS ausente na inicialização, com mensagem clara; timeout e cancelamento no worker de impressão.
3. Testar `submit_to_cups` com `lp` mockado.

**Critério de saída:** imprimir sem CUPS dá erro claro em vez de travar; faixa inválida é recusada antes do envio.

## Fase 6 — Sessão e cache

1. Versionar os arquivos de sessão, escapar `\t`/`\n` nos nomes (ou trocar o formato), corrigir o `?` em `last_window_state_for_home`, não engolir erros de persistência, respeitar `XDG_DATA_HOME` e podar entradas de documentos deletados.
2. Cache: `clear()` ao fechar documento, invalidar por `(caminho, mtime, tamanho)` e alinhar a chave de inserção e busca na escala efetiva. Limitar `recently_closed`.

**Critério de saída:** sessão corrompida não derruba a abertura; arquivo substituído no disco não devolve raster antigo.

## Fase 7 — Escopo explícito na matriz de paridade

Usar o status `NÃO APLICÁVEL` para o que é decisão de não fazer (DjVu/PostScript, SyncTeX, etc.) e acrescentar linhas para assinatura digital, seleção/cópia de texto, menu de contexto, busca avançada, detecção de mudança externa e Ajuda/Sobre — hoje invisíveis ao rastreamento.

**Critério de saída:** cada recurso tem dono, status e decisão registrada; nada é "não faremos" sem estar escrito.

## Fase 8 — Desempenho

1. Compartilhar um `Document` (ou ao menos o parse) entre render, outline, propriedades e miniaturas.
2. Pré-buscar ±2 no modo contínuo e corrigir a geometria de altura uniforme para PDFs heterogêneos.
3. Cancelamento cooperativo do render em curso e limite no canal de respostas.

**Critério de saída:** abrir um PDF de 477 páginas não parseia o arquivo 12 vezes; rolar rápido não enfileira renders obsoletos.

## Fase 9 — Testes e prova de runtime

1. Testes de integração com os fixtures reais (abertura, corrompido, criptografado, arquivo grande), corrupção de sessão e caminho direto de impressão.
2. Remover ou reescrever `test_poppler.rs` como teste real.
3. Sessão gráfica controlada com os roteiros de `UI_REFERENCE.md` antes de declarar fechado qualquer P0 da auditoria.

**Critério de saída:** `cargo test` cobre os fluxos reais; nenhum P0 marcado como resolvido sem evidência de execução.

## Fase 10 — Só depois: expansão de escopo

Spike técnico de anotações e formulários (viabilidade no `poppler-rs`) e de assinatura digital, antes de prometê-los no README ou no roadmap. SyncTeX e backends adicionais somente após decisão de produto.

## Ordem resumida

0. Fazer abrir → 1. Licença e documentos → 2. Thread-safety → 3. Senha e validação → 4. Documento ativo e fechamento → 5. Impressão → 6. Sessão e cache → 7. Escopo explícito → 8. Desempenho → 9. Testes e prova de runtime → 10. Expansão.

## O que não foi verificado na análise

Nenhuma execução real (build, testes ou GUI). Tempo até a primeira página e memória não medidos. Comportamento real do `lp`/CUPS e rotação no fallback de impressão não confirmados. Ver `docs/ANALISE-2026-12-05.md`.
