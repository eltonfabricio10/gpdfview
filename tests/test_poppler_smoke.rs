//! Executa o binário de smoke test `test_poppler` (B60): ele abre de
//! verdade o fixture `tests/fixtures/small.pdf` via Poppler-glib, confere
//! o número de páginas, renderiza a primeira página em Cairo e valida o
//! modelo de concorrência do aplicativo. O teste falha se o binário sair
//! com código diferente de zero.

#[test]
fn test_poppler_smoke_binary_opens_and_renders_the_fixture() {
    let binary = env!("CARGO_BIN_EXE_test_poppler");
    let output = std::process::Command::new(binary)
        .output()
        .expect("executar o binário de smoke test test_poppler");
    assert!(
        output.status.success(),
        "test_poppler falhou (status: {}):\nstdout:\n{}\nstderr:\n{}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("tudo certo"),
        "test_poppler não concluiu o smoke test:\n{stdout}"
    );
}
