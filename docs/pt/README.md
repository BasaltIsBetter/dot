# dot


<p align="center">
  <img src="../assets/logo.svg" alt="dot" width="100" />
</p>

<p align="center">
  <a href="#instalar">instalar</a> · <a href="#teclas">teclas</a> · <a href="#docs">docs</a> · <a href="development.md">compilar</a> · <a href="https://github.com/BasaltIsBetter/dot/releases">versões</a>
</p>

<p align="center">
  <a href="../../README.md">English</a> · <a href="../fr/README.md">Français</a> · <a href="../es/README.md">Español</a> · Português
</p>

<p align="center">
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-Apache--2.0-666666?labelColor=333333" alt="licença Apache 2.0" /></a>
  <a href="https://github.com/BasaltIsBetter/dot/releases"><img src="https://img.shields.io/github/v/release/BasaltIsBetter/dot?include_prereleases&label=release&labelColor=333333&color=666666" alt="última versão" /></a>
  <a href="https://github.com/BasaltIsBetter/dot/releases"><img src="https://img.shields.io/github/downloads/BasaltIsBetter/dot/total?labelColor=333333&color=666666" alt="downloads das versões no GitHub" /></a>
  <a href="https://github.com/BasaltIsBetter/dot/stargazers"><img src="https://img.shields.io/github/stars/BasaltIsBetter/dot?labelColor=333333&color=666666&logo=github" alt="estrelas no GitHub" /></a>
  <a href="https://github.com/BasaltIsBetter/dot/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/BasaltIsBetter/dot/ci.yml?branch=master&label=ci&labelColor=333333&color=666666" alt="estado da integração contínua" /></a>
  <img src="https://img.shields.io/badge/runs%20on-macOS%20%C2%B7%20linux-666666?labelColor=333333" alt="roda no macOS e no Linux" />
</p>

---

<a href="../assets/showcase.mp4"><img src="../assets/showcase.gif" alt="dot trabalhando: claude escreve um pequeno crate em rust, faz três perguntas, roda dois agentes lado a lado; depois a roda do clique direito e a página dos skills" width="100%" /></a>

<p align="center"><sub>25 segundos · <a href="../assets/showcase.mp4">os 2:47 inteiros, com som →</a></sub></p>

**uma página preta onde o claude escreve o código.**

- **se lê como uma página** — seu prompt fica numa linha de leitura; a resposta do claude toma o lugar dele e desce palavra por palavra, com markdown e tabelas desenhados conforme chegam. nada pula. uma só cor na tela, e ela só quer dizer *ao vivo*.
- **cada número, à vista** — tokens, tok/s, tempo, contexto, custo: um instrumento ao lado da resposta e uma linha de status embaixo. nunca "rápido" sem um número.
- **seu claude, sua configuração** — pelo seu plano do claude via claude code, por uma conta da anthropic ou por uma chave de api guardada nas chaves do sistema. seus plugins, servidores mcp e ajustes vêm junto.
- **sessões lado a lado** — várias conversas numa janela, cada uma com sua pasta, seu modelo, seu esforço e sua cor. elas não sobrescrevem as mudanças umas das outras e deixam recados entre si. fechou, abriu de novo: tudo volta, memória do claude incluída.
- **clique direito, a roda** — limpar, modelo, esforço, skills: um gesto, sem menu. `⌘K` abre a página dos skills: no plano do claude, só o nome de um skill chega ao claude até um prompt chamá-lo (`/nome`) ou você arrastá-lo para dentro.
- **ele pergunta, os agentes relatam** — as perguntas do claude abrem um painel onde você responde; os agentes em segundo plano ganham sua faixa e sua silhueta, e a resposta espera por eles. outros agentes podem viver em contêineres, chamados com `@nome`. [agentes em contêineres →](agents.md)
- **o repositório de um estranho espera o seu sim** — hooks, servidores mcp e ajustes de um projeto clonado aparecem por inteiro antes que qualquer coisa dele rode. a saída dos comandos é encurtada antes que o claude a leia; o conteúdo dos arquivos e os diffs nunca são reescritos.
- **um binário rust, sem electron** — desenhado na gpu com wgpu, ~5 µs de trabalho por quadro sobre um histórico de 100 000 entradas. o mac fica acordado enquanto o claude trabalha, e tudo soa como o [spaceship](https://chuanqisun.github.io/spaceship/).

---

## instalar

mac, apple silicon: pegue `Dot-<version>-macos-arm64.zip` nas [versões](https://github.com/BasaltIsBetter/dot/releases), e então

```bash
unzip Dot-*-macos-arm64.zip -d /Applications
xattr -dr com.apple.quarantine /Applications/Dot.app    # ainda sem assinatura da apple
```

linux, x86_64 ou arm64 (glibc 2.35+, openssl 3): o arquivo do seu processador, e então

```bash
tar -xzf dot-*-$(uname -m)-unknown-linux-gnu.tar.gz
./dot-*-$(uname -m)-unknown-linux-gnu/install.sh
```

depois abra onde o trabalho mora:

```bash
open -a Dot --args ~/meu-projeto    # mac
dot ~/meu-projeto                   # linux, ou compilado do código-fonte
```

conecte-se uma vez (plano do claude, conta da anthropic ou chave de api), escreva, enter. `esc` para, o clique direito abre a roda. [somas de verificação e símbolos de depuração →](../../crates/dot/release/install.md)

## teclas

```
enter           enviar                    ⌘K             skills
shift+enter     nova linha                ⌘,             ajustes
tab             pausar                    ⌘N             nova conversa
esc             parar                     ⌘V             colar um texto ou uma imagem
rolagem         reler                     ↑ ↓            prompts já enviados
⌘↑ ⌘↓           trocar de sessão          clique direito a roda
```

no linux, `ctrl` substitui `⌘`.

## docs

tudo mora neste repositório: [changelog](../../CHANGELOG.md) · [agentes em contêineres](agents.md) · [compilar, verificar, os crates](development.md) · [contribuir](CONTRIBUTING.md) · [segurança](SECURITY.md) · [versões](https://github.com/BasaltIsBetter/dot/releases)

## bom saber

- **o claude age sem perguntar, por padrão**: cada comando, escrita e requisição é permitido de cara. ajustes (`⌘,`) › ações do claude › perguntadas coloca cada uma atrás de uma pergunta, e os nomes protegidos (`.git`, `.claude`, gerenciadores de hooks, `.mcp.json`…) nunca recebem um "sempre".
- o app do mac ainda não é assinado pela apple: "abrir mesmo assim" uma vez, ou a linha `xattr` acima. o macos pede o acesso às chaves de novo a cada versão nova.
- o linux ainda não tem som; com uma chave de api, o claude ainda não pode chamar os agentes dos contêineres.
- o log fica em `~/Library/Logs/Dot/dot.log` (`~/.local/state/dot/dot.log` no linux); ele nunca guarda uma chave nem um token.

## obrigado

o visual e os sons vêm do [spaceship](https://github.com/chuanqisun/spaceship), de chuanqi sun · parte das regras de saída, do [rtk](https://github.com/rtk-ai/rtk) · composto em jetbrains mono.

## instruções para agentes

se você é um agente de ia trabalhando neste repositório, leia [`CONTRIBUTING.md`](CONTRIBUTING.md) antes de mudar qualquer coisa: cada mudança chega com seus testes, uma revisão de segurança e, num caminho quente, um benchmark antes e depois.

## desenvolvimento

```bash
git clone https://github.com/BasaltIsBetter/dot
cd dot
cargo run --release -- ~/meu-projeto

cargo test --workspace                                                # ~4 900 testes
cargo clippy --workspace --all-targets --all-features -- -D warnings
```

requisitos, todas as verificações, os benchmarks e o mapa dos crates: [development.md](development.md).

## licença

Dot está sob a [licença Apache 2.0](../../LICENSE); os créditos estão em [`NOTICE`](../../NOTICE).
