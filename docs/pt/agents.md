# Agentes em contêineres

[English](../agents.md) · [Français](../fr/agents.md) · [Español](../es/agents.md) · **Português**

Agentes podem viver em contêineres Docker (ou Podman) e ser chamados sob demanda, de um terminal ou
pelo Claude no Dot (`@revisor olhe este arquivo`): cada agente tem um contêiner e uma pasta pessoal
próprios por projeto, acordado por uma chamada e adormecido de novo um minuto depois da última.

```bash
cargo build --release -p dot-container            # o comando: target/release/dot-agents
dot-agents new revisor                            # descreve um agente, para editar depois
dot-agents build                                  # constrói a imagem, com o Claude Code dentro
dot-agents --folder ~/meu-projeto login revisor   # conecta o agente ao Claude, uma vez por projeto
dot-agents --folder ~/meu-projeto call revisor "Revise o último commit"
dot-agents list                                   # os agentes e seus contêineres
dot-agents --folder ~/meu-projeto stop revisor    # põe o agente para dormir
```

Os agentes são descritos em JSON em `~/.config/dot/agents/` (`~/Library/Application
Support/Dot/agents/` no Mac), nunca dentro de um projeto: abrir um repositório desconhecido não
inicia nenhum.

| Campo | Função | Padrão |
|---|---|---|
| `description` | o que o Claude lê para escolher o agente | vazio |
| `workspace` | acesso à pasta do projeto: `none`, `read`, `write` | `read` |
| `network` | `bridge`, ou `none` para um agente sem rede (que, portanto, não pode ser o Claude) | `bridge` |
| `memory`, `cpus`, `processes` | limites do contêiner | `2g`, 2, 512 |
| `minutes` | duração máxima de uma chamada | 30 |
| `model`, `instructions` | modelo e instruções do Claude Code no contêiner | nenhum |
| `command` | programa que responde no lugar do Claude Code (pedido na entrada, resposta na saída) | Claude Code |
| `image` | imagem do contêiner; ela precisa ter `sh`, `tr`, `grep`, `sleep` e um `/home/agent` em que todos possam escrever; nada mais nela pode ser alterado | `dot-agent:latest` |
| `env` | nomes das variáveis repassadas ao agente | nenhuma |

O contêiner não tem nenhum privilégio (`--cap-drop ALL`, `no-new-privileges`), roda com a
identidade do usuário e só enxerga o projeto, no mesmo caminho que na máquina; a pasta pessoal
inteira, a raiz do disco e uma pasta que contém as descrições dos agentes são recusadas. Lá dentro,
o Claude Code não pede permissão: é o contêiner que limita o agente. Um agente em `write` pode mudar
o projeto, mas `.git`, `.claude`, `.cargo`, `.vscode`, `.envrc`, `.husky`, `.mcp.json` e afins na raiz dele ficam somente leitura
quando existem (então ele não pode fazer commits); ainda pode criá-los se faltarem, e mudar o código
do projeto, que depois roda na máquina. O Claude pode chamar os agentes no Dot quando `dot-agents`
está ao lado de `dot` e a conexão passa pelo Claude Code; ainda não com uma chave de API. A menos
que o ajuste Agentes diga sempre, o Claude só os conhece a partir do primeiro prompt que nomeia um.
