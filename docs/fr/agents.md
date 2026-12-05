# Agents dans des conteneurs

[English](../agents.md) · **Français** · [Español](../es/agents.md) · [Português](../pt/agents.md)

Des agents peuvent vivre dans des conteneurs Docker (ou Podman) et être appelés à la demande, depuis
un terminal ou par Claude dans Dot (`@relecteur regarde ce fichier`) : chaque agent a un conteneur
et un dossier personnel à lui par projet, réveillé par un appel et rendormi une minute après le
dernier.

```bash
cargo build --release -p dot-container             # la commande : target/release/dot-agents
dot-agents new relecteur                           # décrit un agent, à modifier ensuite
dot-agents build                                   # construit l'image, avec Claude Code dedans
dot-agents --folder ~/mon-projet login relecteur   # connecte l'agent à Claude, une fois par projet
dot-agents --folder ~/mon-projet call relecteur "Relis le dernier commit"
dot-agents list                                    # les agents et leurs conteneurs
dot-agents --folder ~/mon-projet stop relecteur    # endort l'agent
```

Les agents sont décrits en JSON dans `~/.config/dot/agents/` (`~/Library/Application
Support/Dot/agents/` sur Mac), jamais dans un projet : ouvrir un dépôt inconnu n'en lance aucun.

| Champ | Rôle | Défaut |
|---|---|---|
| `description` | ce que Claude lit pour choisir l'agent | vide |
| `workspace` | accès au dossier du projet : `none`, `read`, `write` | `read` |
| `network` | `bridge`, ou `none` pour un agent sans réseau (qui ne peut donc pas être Claude) | `bridge` |
| `memory`, `cpus`, `processes` | limites du conteneur | `2g`, 2, 512 |
| `minutes` | durée maximale d'un appel | 30 |
| `model`, `instructions` | modèle et consignes de Claude Code dans le conteneur | aucun |
| `command` | programme qui répond à la place de Claude Code (demande sur l'entrée, réponse sur la sortie) | Claude Code |
| `image` | image du conteneur ; elle doit fournir `sh`, `tr`, `grep`, `sleep` et un `/home/agent` que tous peuvent écrire ; rien d'autre n'y est modifiable | `dot-agent:latest` |
| `env` | noms des variables transmises à l'agent | aucune |

Le conteneur n'a aucun privilège (`--cap-drop ALL`, `no-new-privileges`), tourne sous l'identité de
l'utilisateur et ne voit que le projet, au même chemin que sur la machine ; le dossier personnel
entier, la racine du disque et un dossier qui contient les descriptions des agents sont refusés.
Dedans, Claude Code ne demande pas de permission : c'est le conteneur qui borne l'agent. Un agent en
`write` peut changer le projet, mais `.git`, `.claude`, `.cargo`, `.vscode`, `.envrc`, `.husky`, `.mcp.json` et leurs semblables à sa racine
restent en lecture seule quand ils existent (il ne peut donc pas commiter) ; il peut encore les créer
s'ils manquent, et changer le code du projet, qui tourne ensuite sur la machine. Claude peut appeler
les agents dans Dot quand `dot-agents` est à côté de `dot` et que la connexion passe par Claude
Code ; pas encore avec une clé API. Sauf si le réglage Agents dit toujours, Claude ne les connaît
qu'à partir du premier prompt qui en nomme un.
