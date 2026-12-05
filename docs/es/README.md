# dot


<p align="center">
  <img src="../assets/logo.svg" alt="dot" width="100" />
</p>

<p align="center">
  <a href="#instalar">instalar</a> · <a href="#teclas">teclas</a> · <a href="#docs">docs</a> · <a href="development.md">compilar</a> · <a href="https://github.com/BasaltIsBetter/dot/releases">versiones</a>
</p>

<p align="center">
  <a href="../../README.md">English</a> · <a href="../fr/README.md">Français</a> · Español · <a href="../pt/README.md">Português</a>
</p>

<p align="center">
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-Apache--2.0-666666?labelColor=333333" alt="licencia Apache 2.0" /></a>
  <a href="https://github.com/BasaltIsBetter/dot/releases"><img src="https://img.shields.io/github/v/release/BasaltIsBetter/dot?include_prereleases&label=release&labelColor=333333&color=666666" alt="última versión" /></a>
  <a href="https://github.com/BasaltIsBetter/dot/releases"><img src="https://img.shields.io/github/downloads/BasaltIsBetter/dot/total?labelColor=333333&color=666666" alt="descargas de las versiones en GitHub" /></a>
  <a href="https://github.com/BasaltIsBetter/dot/stargazers"><img src="https://img.shields.io/github/stars/BasaltIsBetter/dot?labelColor=333333&color=666666&logo=github" alt="estrellas en GitHub" /></a>
  <a href="https://github.com/BasaltIsBetter/dot/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/BasaltIsBetter/dot/ci.yml?branch=master&label=ci&labelColor=333333&color=666666" alt="estado de la integración continua" /></a>
  <img src="https://img.shields.io/badge/runs%20on-macOS%20%C2%B7%20linux-666666?labelColor=333333" alt="funciona en macOS y Linux" />
</p>

---

<a href="../assets/showcase.mp4"><img src="../assets/showcase.gif" alt="dot trabajando: claude escribe un pequeño crate de rust, hace tres preguntas, lanza dos agentes en paralelo; luego la rueda del clic derecho y la página de los skills" width="100%" /></a>

<p align="center"><sub>25 segundos · <a href="../assets/showcase.mp4">los 2:47 enteros, con sonido →</a></sub></p>

**una página negra donde claude escribe el código.**

- **se lee como una página** — tu prompt ocupa una línea de lectura; la respuesta de claude toma su lugar y baja palabra a palabra, con markdown y tablas dibujados a medida que llegan. nada salta. un solo color en pantalla, y solo quiere decir *en directo*.
- **cada cifra, a la vista** — tokens, tok/s, tiempo, contexto, coste: un instrumento junto a la respuesta y una línea de estado debajo. nunca «rápido» sin un número.
- **tu claude, tu configuración** — con tu plan de claude a través de claude code, con una cuenta de anthropic o con una clave de api guardada en el llavero. tus plugins, servidores mcp y ajustes vienen contigo.
- **sesiones lado a lado** — varias conversaciones en una ventana, cada una con su carpeta, su modelo, su esfuerzo y su color. no pisan los cambios de las demás y se dejan mensajes. sales, vuelves a abrir: todo regresa, memoria de claude incluida.
- **clic derecho, la rueda** — borrar, modelo, esfuerzo, skills: un gesto, sin menú. `⌘K` abre la página de los skills: con el plan de claude, solo el nombre de un skill llega a claude hasta que un prompt lo llama (`/nombre`) o lo arrastras dentro.
- **pregunta, y los agentes informan** — las preguntas de claude abren un panel donde respondes; los agentes en segundo plano tienen su pista y su silueta, y la respuesta los espera. otros agentes pueden vivir en contenedores, llamados con `@nombre`. [agentes en contenedores →](agents.md)
- **el repositorio de un extraño espera tu sí** — los hooks, servidores mcp y ajustes de un proyecto clonado se muestran enteros antes de que nada suyo se ejecute. la salida de los comandos se acorta antes de que claude la lea; el contenido de los archivos y los diffs nunca se reescriben.
- **un binario de rust, sin electron** — dibujado en la gpu con wgpu, ~5 µs de trabajo por imagen sobre un historial de 100 000 entradas. el mac sigue despierto mientras claude trabaja, y todo suena como [spaceship](https://chuanqisun.github.io/spaceship/).

---

## instalar

mac, apple silicon: toma `Dot-<version>-macos-arm64.zip` de las [versiones](https://github.com/BasaltIsBetter/dot/releases), y luego

```bash
unzip Dot-*-macos-arm64.zip -d /Applications
xattr -dr com.apple.quarantine /Applications/Dot.app    # aún sin firma de apple
```

linux, x86_64 o arm64 (glibc 2.35+, openssl 3): el archivo de tu procesador, y luego

```bash
tar -xzf dot-*-$(uname -m)-unknown-linux-gnu.tar.gz
./dot-*-$(uname -m)-unknown-linux-gnu/install.sh
```

después ábrelo donde vive el trabajo:

```bash
open -a Dot --args ~/mi-proyecto    # mac
dot ~/mi-proyecto                   # linux, o compilado desde el código
```

conéctate una vez (plan de claude, cuenta de anthropic o clave de api), escribe, intro. `esc` detiene, el clic derecho abre la rueda. [sumas de control y símbolos de depuración →](../../crates/dot/release/install.md)

## teclas

```
intro           enviar                    ⌘K             skills
mayús+intro     nueva línea               ⌘,             ajustes
tab             pausa                     ⌘N             conversación nueva
esc             detener                   ⌘V             pegar un texto o una imagen
rueda           releer                    ↑ ↓            prompts ya enviados
⌘↑ ⌘↓           cambiar de sesión         clic derecho   la rueda
```

en linux, `ctrl` sustituye a `⌘`.

## docs

todo vive en este repositorio: [changelog](../../CHANGELOG.md) · [agentes en contenedores](agents.md) · [compilar, comprobar, los crates](development.md) · [contribuir](CONTRIBUTING.md) · [seguridad](SECURITY.md) · [versiones](https://github.com/BasaltIsBetter/dot/releases)

## conviene saber

- **claude actúa sin preguntar, por defecto**: cada comando, escritura y petición se permite de entrada. ajustes (`⌘,`) › acciones de claude › preguntadas pone cada una detrás de una pregunta, y los nombres protegidos (`.git`, `.claude`, gestores de hooks, `.mcp.json`…) nunca reciben un «siempre».
- la app de mac aún no está firmada por apple: «abrir igualmente» una vez, o la línea `xattr` de arriba. macos vuelve a pedir el llavero con cada versión nueva.
- linux aún no tiene sonido; con una clave de api, claude aún no puede llamar a los agentes de los contenedores.
- el registro está en `~/Library/Logs/Dot/dot.log` (`~/.local/state/dot/dot.log` en linux); nunca contiene una clave ni un token.

## gracias

el aspecto y los sonidos vienen de [spaceship](https://github.com/chuanqisun/spaceship), de chuanqi sun · parte de las reglas de salida, de [rtk](https://github.com/rtk-ai/rtk) · compuesto en jetbrains mono.

## instrucciones para agentes

si eres un agente de ia que trabaja en este repositorio, lee [`CONTRIBUTING.md`](CONTRIBUTING.md) antes de cambiar nada: cada cambio llega con sus tests, una revisión de seguridad y, en un camino caliente, un benchmark antes y después.

## desarrollo

```bash
git clone https://github.com/BasaltIsBetter/dot
cd dot
cargo run --release -- ~/mi-proyecto

cargo test --workspace                                                # ~4 900 tests
cargo clippy --workspace --all-targets --all-features -- -D warnings
```

requisitos, todas las comprobaciones, los benchmarks y el mapa de los crates: [development.md](development.md).

## licencia

Dot tiene [licencia Apache 2.0](../../LICENSE); los créditos están en [`NOTICE`](../../NOTICE).
