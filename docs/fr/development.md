# Développement

[English](../development.md) · **Français** · [Español](../es/development.md) · [Português](../pt/development.md)

## Prérequis

- macOS sur Apple silicon ou Intel, avec un GPU Metal ; ou Linux sous Wayland ou X11, avec un pilote
  Vulkan ou OpenGL (`mesa-vulkan-drivers` suffit, sans carte graphique). Sous X11, il faut aussi
  `libxkbcommon-x11`. Une clé API est gardée par le trousseau du bureau (Secret Service : GNOME
  Keyring, KWallet…) ; sans trousseau, comme sous WSL, il faut se connecter par Claude Code ou `ant`.
- Rust : la version est épinglée dans `rust-toolchain.toml` (rustup l'installe tout seul).
- Pour se connecter : un abonnement Claude via [Claude Code](https://claude.com/claude-code), un
  compte Anthropic via `ant`, ou une clé API Anthropic.

## Lancer

```bash
cargo run --release -- ~/mon-projet          # Dot ouvert sur un dossier
./crates/dot/macos/bundle.sh                 # l'app Mac : target/release/bundle/macos/Dot.app
./crates/dot/linux/bundle.sh                 # l'archive Linux : target/release/bundle/linux/*.tar.gz
```

Raccourcis : entrée envoie, maj+entrée va à la ligne, échap arrête la réponse, cmd+V colle du
texte ou une image, cmd+N commence une nouvelle conversation, ↑ et ↓ rappellent les prompts déjà
envoyés. Sous Linux, ctrl remplace cmd, et ctrl+Q quitte.

Avec un abonnement Claude, Claude ne voit vos skills et vos agents qu'une fois nommés dans un
prompt : `/nom` pour un skill, `@nom` pour un agent de Claude Code ou d'un conteneur (`@nom` trouve
aussi un skill), de ce prompt à la fin de la conversation ; les autres ne coûtent aucun jeton. Les
réglages Skills et Agents rendent la façon de faire de Claude Code : tous, à chaque requête.

Le journal est écrit dans `~/Library/Logs/Dot/dot.log` sur Mac, dans `~/.local/state/dot/dot.log`
sous Linux (1 Mio au plus, le précédent gardé dans `dot.log.1`) ; il ne contient jamais de clé ni
de jeton.

## Vérifier

```bash
cargo fmt --all --check
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo test --locked --workspace
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps
cargo deny check
cargo bench -p dot-desktop --features bench    # bancs criterion
```

L'intégration continue (`.github/workflows/ci.yml`) lance les mêmes vérifications à chaque push et
à chaque pull request. Pour contribuer, voir [`CONTRIBUTING.md`](CONTRIBUTING.md) ; pour
signaler une faille, [`SECURITY.md`](SECURITY.md).

## Organisation

Un crate par responsabilité dans `crates/`, leurs tests à part dans `tests/<crate>/` :

| Crate | Rôle |
|---|---|
| `dot` | le binaire : assemble les composants, tient le journal |
| `dot-api` | contrats et types partagés (conversation, outils, permissions, session, textes) |
| `dot-auth` | la connexion à Claude |
| `dot-compact` | raccourcit ce que Claude lit des commandes |
| `dot-container` | les agents qui vivent dans des conteneurs, et leur commande `dot-agents` |
| `dot-desktop` | l'app Mac et Linux : fenêtre, conversation, barre d'état (winit + wgpu) |
| `dot-i18n` | les traductions (Fluent, `crates/dot-i18n/locales/`) |
| `dot-model` | les réponses de Claude : API Messages ou Claude Code |
| `dot-process` | les programmes que Dot lance (environnement, groupe, arrêt, attente) et la lecture bornée, ligne par ligne, de ce qu'il en lit |
| `dot-session` | la session d'une fenêtre : dossier, branche git, consommation ; et ce qui est gardé entre deux lancements |
| `dot-shell` | remplace le shell des commandes de Claude Code, pour raccourcir ce qu'elles affichent |
| `dot-tool` | les outils de Claude sur la machine |
| `dot-transcript` | la conversation telle qu'on la lit, sans fenêtre ni GPU : historique, retour à la ligne, mouvements |
