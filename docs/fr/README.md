# dot


<p align="center">
  <img src="../assets/logo.svg" alt="dot" width="100" />
</p>

<p align="center">
  <a href="#installer">installer</a> · <a href="#touches">touches</a> · <a href="#docs">docs</a> · <a href="development.md">construire</a> · <a href="https://github.com/BasaltIsBetter/dot/releases">versions</a>
</p>

<p align="center">
  <a href="../../README.md">English</a> · Français · <a href="../es/README.md">Español</a> · <a href="../pt/README.md">Português</a>
</p>

<p align="center">
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-Apache--2.0-666666?labelColor=333333" alt="licence Apache 2.0" /></a>
  <a href="https://github.com/BasaltIsBetter/dot/releases"><img src="https://img.shields.io/github/v/release/BasaltIsBetter/dot?include_prereleases&label=release&labelColor=333333&color=666666" alt="dernière version" /></a>
  <a href="https://github.com/BasaltIsBetter/dot/releases"><img src="https://img.shields.io/github/downloads/BasaltIsBetter/dot/total?labelColor=333333&color=666666" alt="téléchargements des versions sur GitHub" /></a>
  <a href="https://github.com/BasaltIsBetter/dot/stargazers"><img src="https://img.shields.io/github/stars/BasaltIsBetter/dot?labelColor=333333&color=666666&logo=github" alt="étoiles GitHub" /></a>
  <a href="https://github.com/BasaltIsBetter/dot/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/BasaltIsBetter/dot/ci.yml?branch=master&label=ci&labelColor=333333&color=666666" alt="état de l'intégration continue" /></a>
  <img src="https://img.shields.io/badge/runs%20on-macOS%20%C2%B7%20linux-666666?labelColor=333333" alt="tourne sur macOS et Linux" />
</p>

---

<a href="../assets/showcase.mp4"><img src="../assets/showcase.gif" alt="dot au travail : claude écrit un petit crate rust, pose trois questions, lance deux agents côte à côte ; puis la roue du clic droit et la page des skills" width="100%" /></a>

<p align="center"><sub>25 secondes · <a href="../assets/showcase.mp4">les 2:47 en entier, avec le son →</a></sub></p>

**une page noire où claude écrit le code.**

- **ça se lit comme une page** — ton prompt tient sur une ligne de lecture ; la réponse de claude prend sa place et descend mot à mot, markdown et tableaux dessinés à mesure qu'ils arrivent. rien ne saute. une seule couleur à l'écran, et elle ne veut dire qu'une chose : *en direct*.
- **chaque chiffre, sous les yeux** — jetons, tok/s, durée, contexte, coût : un instrument à côté de la réponse, une ligne d'état en dessous. jamais « rapide » sans un nombre.
- **ton claude, ta configuration** — par ton abonnement claude via claude code, par un compte anthropic, ou par une clé d'api gardée dans le trousseau. tes plugins, serveurs mcp et réglages suivent.
- **des sessions côte à côte** — plusieurs conversations dans une fenêtre, chacune avec son dossier, son modèle, son effort et sa couleur. elles n'écrasent pas les changements des autres, et se laissent des messages. tu quittes, tu rouvres : tout revient, mémoire de claude comprise.
- **clic droit, la roue** — effacer, modèle, effort, skills : un geste, pas de menu. `⌘K` ouvre la page des skills : par l'abonnement, seul le nom d'un skill arrive à claude tant qu'aucun prompt ne l'appelle (`/nom`) ou que tu ne le glisses pas dedans.
- **il demande, les agents rendent compte** — les questions de claude ouvrent un panneau où tu réponds ; les agents en arrière-plan ont leur piste et leur silhouette, et la réponse les attend. d'autres agents peuvent vivre dans des conteneurs, appelés par `@nom`. [agents dans des conteneurs →](agents.md)
- **le dépôt d'un inconnu attend ton accord** — les hooks, serveurs mcp et réglages d'un projet cloné sont montrés en entier avant que quoi que ce soit ne tourne. la sortie des commandes est raccourcie avant que claude la lise ; le contenu des fichiers et les diffs ne sont jamais réécrits.
- **un binaire rust, pas d'electron** — dessiné au gpu avec wgpu, ~5 µs de travail par image sur un historique de 100 000 entrées. le mac reste éveillé pendant que claude travaille, et tout sonne comme [spaceship](https://chuanqisun.github.io/spaceship/).

---

## installer

mac, apple silicon : prendre `Dot-<version>-macos-arm64.zip` dans les [versions](https://github.com/BasaltIsBetter/dot/releases), puis

```bash
unzip Dot-*-macos-arm64.zip -d /Applications
xattr -dr com.apple.quarantine /Applications/Dot.app    # pas encore signée par apple
```

linux, x86_64 ou arm64 (glibc 2.35+, openssl 3) : l'archive de ton processeur, puis

```bash
tar -xzf dot-*-$(uname -m)-unknown-linux-gnu.tar.gz
./dot-*-$(uname -m)-unknown-linux-gnu/install.sh
```

puis l'ouvrir là où vit le travail :

```bash
open -a Dot --args ~/mon-projet    # mac
dot ~/mon-projet                   # linux, ou construit depuis les sources
```

se connecter une fois (abonnement claude, compte anthropic ou clé d'api), écrire, entrée. `échap` arrête, le clic droit ouvre la roue. [empreintes et symboles de débogage →](../../crates/dot/release/install.md)

## touches

```
entrée          envoyer                   ⌘K             skills
maj+entrée      aller à la ligne          ⌘,             réglages
tab             pause                     ⌘N             nouvelle conversation
échap           arrêter                   ⌘V             coller un texte ou une image
molette         relire                    ↑ ↓            prompts déjà envoyés
⌘↑ ⌘↓           changer de session        clic droit     la roue
```

sous linux, `ctrl` remplace `⌘`.

## docs

tout vit dans ce dépôt : [changelog](../../CHANGELOG.md) · [agents dans des conteneurs](agents.md) · [construire, vérifier, les crates](development.md) · [contribuer](CONTRIBUTING.md) · [sécurité](SECURITY.md) · [versions](https://github.com/BasaltIsBetter/dot/releases)

## à savoir

- **claude agit sans demander, par défaut** : chaque commande, écriture et requête est accordée d'office. réglages (`⌘,`) › actions de claude › demandées met chacune derrière une question, et les noms protégés (`.git`, `.claude`, gestionnaires de hooks, `.mcp.json`…) n'ont jamais de « toujours ».
- l'app mac n'est pas encore signée par apple : « ouvrir quand même » une fois, ou la ligne `xattr` plus haut. macos redemande le trousseau à chaque nouvelle version.
- linux n'a pas encore de son ; avec une clé d'api, claude ne peut pas encore appeler les agents des conteneurs.
- le journal est `~/Library/Logs/Dot/dot.log` (`~/.local/state/dot/dot.log` sous linux) ; il ne contient jamais ni clé ni jeton.

## merci

l'allure et les sons viennent de [spaceship](https://github.com/chuanqisun/spaceship), de chuanqi sun · une partie des règles de sortie de [rtk](https://github.com/rtk-ai/rtk) · composé en jetbrains mono.

## instructions pour les agents

si tu es un agent d'ia qui travaille sur ce dépôt, lis [`CONTRIBUTING.md`](CONTRIBUTING.md) avant de changer quoi que ce soit : chaque changement arrive avec ses tests, une passe de sécurité et, sur un chemin chaud, un benchmark avant et après.

## développement

```bash
git clone https://github.com/BasaltIsBetter/dot
cd dot
cargo run --release -- ~/mon-projet

cargo test --workspace                                                # ~4 900 tests
cargo clippy --workspace --all-targets --all-features -- -D warnings
```

prérequis, toutes les vérifications, les benchmarks et la carte des crates : [development.md](development.md).

## licence

Dot est sous [licence Apache 2.0](../../LICENSE) ; les crédits sont dans [`NOTICE`](../../NOTICE).
