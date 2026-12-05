# Agentes en contenedores

[English](../agents.md) · [Français](../fr/agents.md) · **Español** · [Português](../pt/agents.md)

Los agentes pueden vivir en contenedores Docker (o Podman) y llamarse cuando hagan falta, desde un
terminal o por Claude en Dot (`@revisor mira este archivo`): cada agente tiene un contenedor y una
carpeta personal propios por proyecto, que se despierta con una llamada y vuelve a dormirse un
minuto después de la última.

```bash
cargo build --release -p dot-container           # el comando: target/release/dot-agents
dot-agents new revisor                           # describe un agente, para editarlo después
dot-agents build                                 # construye la imagen, con Claude Code dentro
dot-agents --folder ~/mi-proyecto login revisor  # conecta el agente a Claude, una vez por proyecto
dot-agents --folder ~/mi-proyecto call revisor "Revisa el último commit"
dot-agents list                                  # los agentes y sus contenedores
dot-agents --folder ~/mi-proyecto stop revisor   # duerme al agente
```

Los agentes se describen en JSON en `~/.config/dot/agents/` (`~/Library/Application
Support/Dot/agents/` en Mac), nunca dentro de un proyecto: abrir un repositorio desconocido no
inicia ninguno.

| Campo | Función | Por defecto |
|---|---|---|
| `description` | lo que Claude lee para elegir el agente | vacío |
| `workspace` | acceso a la carpeta del proyecto: `none`, `read`, `write` | `read` |
| `network` | `bridge`, o `none` para un agente sin red (que por tanto no puede ser Claude) | `bridge` |
| `memory`, `cpus`, `processes` | límites del contenedor | `2g`, 2, 512 |
| `minutes` | duración máxima de una llamada | 30 |
| `model`, `instructions` | modelo e instrucciones de Claude Code en el contenedor | ninguno |
| `command` | programa que responde en lugar de Claude Code (petición por su entrada, respuesta por su salida) | Claude Code |
| `image` | imagen del contenedor; debe incluir `sh`, `tr`, `grep`, `sleep` y un `/home/agent` en el que todos puedan escribir; nada más de ella se puede modificar | `dot-agent:latest` |
| `env` | nombres de las variables que se pasan al agente | ninguna |

El contenedor no tiene ningún privilegio (`--cap-drop ALL`, `no-new-privileges`), se ejecuta con la
identidad del usuario y solo ve el proyecto, en la misma ruta que en la máquina; la carpeta personal
entera, la raíz del disco y una carpeta que contiene las descripciones de los agentes se rechazan.
Dentro, Claude Code no pide permiso: es el contenedor el que limita al agente. Un agente en `write`
puede cambiar el proyecto, pero `.git`, `.claude`, `.cargo`, `.vscode`, `.envrc`, `.husky`, `.mcp.json` y similares en su raíz se
quedan en solo lectura cuando existen (así que no puede hacer commits); todavía puede crearlos si
faltan, y cambiar el código del proyecto, que luego se ejecuta en la máquina. Claude puede llamar a
los agentes en Dot cuando `dot-agents` está junto a `dot` y la conexión pasa por Claude Code;
todavía no con una clave de API. Salvo que el ajuste Agentes diga siempre, Claude solo los conoce a
partir del primer prompt que nombra uno.
