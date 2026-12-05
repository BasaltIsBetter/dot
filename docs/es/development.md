# Desarrollo

[English](../development.md) · [Français](../fr/development.md) · **Español** · [Português](../pt/development.md)

## Requisitos

- macOS en Apple silicon o Intel, con una GPU Metal; o Linux con Wayland o X11, con un controlador
  Vulkan u OpenGL (basta con `mesa-vulkan-drivers`, sin tarjeta gráfica). Con X11 también hace
  falta `libxkbcommon-x11`. Una clave de API se guarda en el llavero del escritorio (Secret Service:
  GNOME Keyring, KWallet…); sin llavero, como en WSL, hay que conectarse con Claude Code o `ant`.
- Rust: la versión está fijada en `rust-toolchain.toml` (rustup la instala solo).
- Para conectarse: un plan de Claude a través de [Claude Code](https://claude.com/claude-code), una
  cuenta de Anthropic a través de `ant`, o una clave de API de Anthropic.

## Ejecutar

```bash
cargo run --release -- ~/mi-proyecto         # Dot abierto sobre una carpeta
./crates/dot/macos/bundle.sh                 # la app de Mac: target/release/bundle/macos/Dot.app
./crates/dot/linux/bundle.sh                 # el archivo de Linux: target/release/bundle/linux/*.tar.gz
```

Atajos: intro envía, mayús+intro salta de línea, esc detiene la respuesta, cmd+V pega texto o una
imagen, cmd+N empieza una conversación nueva, ↑ y ↓ recuperan los prompts ya enviados. En Linux,
ctrl sustituye a cmd, y ctrl+Q sale.

Con una suscripción de Claude, Claude solo ve tus skills y tus agentes cuando los nombras en un
prompt: `/nombre` para un skill, `@nombre` para un agente de Claude Code o de un contenedor
(`@nombre` también encuentra un skill), desde ese prompt hasta el final de la conversación; los
demás no cuestan ningún token. Los ajustes Skills y Agentes devuelven la forma de Claude Code:
todos, en cada petición.

El registro se escribe en `~/Library/Logs/Dot/dot.log` en Mac y en `~/.local/state/dot/dot.log` en
Linux (1 MiB como máximo, el anterior se guarda en `dot.log.1`); nunca contiene una clave ni un
token.

## Comprobar

```bash
cargo fmt --all --check
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo test --locked --workspace
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps
cargo deny check
cargo bench -p dot-desktop --features bench    # benchmarks de criterion
```

La integración continua (`.github/workflows/ci.yml`) ejecuta las mismas comprobaciones en cada push
y en cada pull request. Para contribuir, consulta [`CONTRIBUTING.md`](CONTRIBUTING.md); para
informar de una vulnerabilidad, [`SECURITY.md`](SECURITY.md).

## Organización

Un crate por responsabilidad en `crates/`, con sus pruebas aparte en `tests/<crate>/`:

| Crate | Función |
|---|---|
| `dot` | el binario: ensambla los componentes y lleva el registro |
| `dot-api` | contratos y tipos compartidos (conversación, herramientas, permisos, sesión, textos) |
| `dot-auth` | la conexión con Claude |
| `dot-compact` | acorta lo que Claude lee de los comandos |
| `dot-container` | los agentes que viven en contenedores, y su comando `dot-agents` |
| `dot-desktop` | la app de Mac y Linux: ventana, conversación, barra de estado (winit + wgpu) |
| `dot-i18n` | las traducciones (Fluent, `crates/dot-i18n/locales/`) |
| `dot-model` | las respuestas de Claude: API Messages o Claude Code |
| `dot-process` | los programas que Dot lanza (entorno, grupo, parada, espera) y la lectura acotada, línea a línea, de lo que lee de ellos |
| `dot-session` | la sesión de una ventana: carpeta, rama de git, consumo; y lo que se guarda entre dos arranques |
| `dot-shell` | sustituye al shell de los comandos de Claude Code, para acortar lo que muestran |
| `dot-tool` | las herramientas de Claude en la máquina |
| `dot-transcript` | la conversación tal como se lee, sin ventana ni GPU: historial, saltos de línea, movimiento |
