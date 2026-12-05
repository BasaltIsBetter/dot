# Desenvolvimento

[English](../development.md) · [Français](../fr/development.md) · [Español](../es/development.md) · **Português**

## Requisitos

- macOS em Apple silicon ou Intel, com uma GPU Metal; ou Linux com Wayland ou X11, com um driver
  Vulkan ou OpenGL (`mesa-vulkan-drivers` basta, sem placa de vídeo). Com X11, também é preciso o
  `libxkbcommon-x11`. Uma chave de API fica no chaveiro da área de trabalho (Secret Service: GNOME
  Keyring, KWallet…); sem chaveiro, como no WSL, é preciso se conectar pelo Claude Code ou pelo
  `ant`.
- Rust: a versão está fixada em `rust-toolchain.toml` (o rustup a instala sozinho).
- Para se conectar: um plano Claude pelo [Claude Code](https://claude.com/claude-code), uma conta
  Anthropic pelo `ant`, ou uma chave de API da Anthropic.

## Executar

```bash
cargo run --release -- ~/meu-projeto         # Dot aberto em uma pasta
./crates/dot/macos/bundle.sh                 # o app de Mac: target/release/bundle/macos/Dot.app
./crates/dot/linux/bundle.sh                 # o arquivo de Linux: target/release/bundle/linux/*.tar.gz
```

Atalhos: enter envia, shift+enter quebra a linha, esc interrompe a resposta, cmd+V cola texto ou
uma imagem, cmd+N começa uma nova conversa, ↑ e ↓ trazem de volta os prompts já enviados. No Linux,
ctrl substitui cmd, e ctrl+Q encerra.

Com uma assinatura do Claude, o Claude só vê seus skills e seus agentes quando você os nomeia em um
prompt: `/nome` para um skill, `@nome` para um agente do Claude Code ou de um contêiner (`@nome`
também encontra um skill), desse prompt até o fim da conversa; os outros não custam nenhum token.
Os ajustes Skills e Agentes trazem de volta o jeito do Claude Code: todos, a cada requisição.

O log é gravado em `~/Library/Logs/Dot/dot.log` no Mac e em `~/.local/state/dot/dot.log` no Linux
(1 MiB no máximo, o anterior guardado em `dot.log.1`); ele nunca contém uma chave nem um token.

## Verificar

```bash
cargo fmt --all --check
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo test --locked --workspace
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps
cargo deny check
cargo bench -p dot-desktop --features bench    # benchmarks do criterion
```

A integração contínua (`.github/workflows/ci.yml`) executa as mesmas verificações a cada push e a
cada pull request. Para contribuir, veja [`CONTRIBUTING.md`](CONTRIBUTING.md); para relatar
uma vulnerabilidade, [`SECURITY.md`](SECURITY.md).

## Organização

Um crate por responsabilidade em `crates/`, com os testes à parte em `tests/<crate>/`:

| Crate | Função |
|---|---|
| `dot` | o binário: monta os componentes e mantém o log |
| `dot-api` | contratos e tipos compartilhados (conversa, ferramentas, permissões, sessão, textos) |
| `dot-auth` | a conexão com o Claude |
| `dot-compact` | encurta o que o Claude lê dos comandos |
| `dot-container` | os agentes que vivem em contêineres, e o comando `dot-agents` |
| `dot-desktop` | o app de Mac e Linux: janela, conversa, barra de status (winit + wgpu) |
| `dot-i18n` | as traduções (Fluent, `crates/dot-i18n/locales/`) |
| `dot-model` | as respostas do Claude: API Messages ou Claude Code |
| `dot-process` | os programas que o Dot inicia (ambiente, grupo, parada, espera) e a leitura limitada, linha a linha, do que ele lê deles |
| `dot-session` | a sessão de uma janela: pasta, branch do git, consumo; e o que é guardado entre duas execuções |
| `dot-shell` | substitui o shell dos comandos do Claude Code, para encurtar o que eles mostram |
| `dot-tool` | as ferramentas do Claude na máquina |
| `dot-transcript` | a conversa como é lida, sem janela nem GPU: histórico, quebra de linha, movimento |
