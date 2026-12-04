### Dot texts in Brazilian Portuguese.
### One line per text: `identifier = text`. Identifiers are never translated.
### `{ -app-name }` inserts the app name.

-app-name = Dot

## Window

window-title = { -app-name }

## App menu, in the macOS menu bar

menu-about = Sobre o { -app-name }
menu-services = Serviços
menu-hide = Ocultar { -app-name }
menu-hide-others = Ocultar Outros
menu-show-all = Mostrar Tudo
menu-quit = Encerrar { -app-name }

## Errors that stop Dot

error-event-loop = O laço de eventos do { -app-name } não pôde ser executado.
error-window = O { -system } se recusou a abrir a janela do { -app-name }.
error-surface = Não foi possível ligar a janela do { -app-name } à placa de vídeo.
error-adapter = Nenhuma placa de vídeo compatível foi encontrada.
error-device = Não foi possível abrir a placa de vídeo.
error-unsupported-surface = A placa de vídeo não consegue desenhar na janela do { -app-name }.
error-surface-lost = A superfície de desenho do { -app-name } foi perdida.
error-text = O { -app-name } não conseguiu desenhar seu texto.

## Sign-in screen, shown while nothing connects Dot to Claude

sign-in-title = Conectar ao Claude
sign-in-intro = Escolha como o { -app-name } usa o Claude.
sign-in-claude-account = Conta Claude
sign-in-claude-account-detail = Seu plano Pro ou Max, pelo Claude Code
sign-in-anthropic-account = Conta Anthropic
sign-in-anthropic-account-detail = Cobrado por uso, Console da Anthropic, pelo ant
sign-in-api-key = Chave de API
sign-in-api-key-detail = Cobrada por uso, Console da Anthropic
sign-in-choose-hint = ↑↓ escolher · enter confirmar
sign-in-key-prompt = Cole sua chave de API da Anthropic.
sign-in-key-hint = { -command-key }+V colar · enter conectar · esc voltar
sign-in-checking-key = Verificando a chave com a Anthropic…
sign-in-waiting-for-claude-code = Entrando pelo navegador, pelo Claude Code…
sign-in-waiting-for-ant = Entrando pelo navegador, pelo ant…
sign-in-cancel-hint = Esc cancelar
sign-in-key-malformed = Esta não é uma chave de API da Anthropic: ela começa com sk-ant-.
sign-in-key-rejected = A Anthropic recusou esta chave.
sign-in-anthropic-unreachable = A Anthropic não está respondendo. Verifique sua conexão e tente de novo.
sign-in-claude-code-missing = O Claude Code não está instalado. Instale-o e tente de novo.
sign-in-claude-code-failed = O login pelo Claude Code não foi concluído.
sign-in-ant-missing = A ferramenta ant da Anthropic não está instalada: brew install anthropics/tap/ant
sign-in-account-failed = O login na conta Anthropic pelo ant não foi concluído.
sign-in-not-connected = O { -app-name } não está mais conectado ao Claude.
sign-in-storage-failed = O chaveiro do { -system } negou o acesso.
sign-in-crashed = O { -app-name } travou ao conectar. Tente de novo.

## Status bar, at the bottom of a connected window

status-five-hour-limit = 5 h
status-weekly-limit = 7 d
effort-low = Baixo
effort-medium = Médio
effort-high = Alto
effort-extra-high = Muito alto
effort-max = Máx.

## Prompter, above the status bar

suggestion-explain-project = Explique este projeto para mim
suggestion-fix-bug = Encontre e corrija um bug
suggestion-write-tests = Escreva os testes que faltam
suggestion-review-changes = Revise minhas últimas mudanças
suggestion-simplify-code = Deixe este código mais simples
suggestion-find-startup = Onde o app é iniciado?
suggestion-summarize-commits = Resuma os commits recentes
suggestion-run-tests = Rode os testes e corrija o que quebrar

## Key help, beside the reading line while nothing happens

help-send-key = Enter
help-send = enviar
help-new-line-key = Shift+enter
help-new-line = nova linha
help-pause-key = Tab
help-pause = pausar
help-stop-key = Esc
help-stop = parar
help-review-key = Rolagem
help-review = reler
help-switch-key = { -command-sign }↑ { -command-sign }↓
help-switch = trocar de sessão
help-settings-key = { -command-sign } rolagem
help-settings = ajustes

## Images, in the prompter and the conversation

image-label = Imagem
image-pasted = Imagem colada
size-kilobytes = KB
size-megabytes = MB
decimal-separator = ,
unit-seconds = s
instrument-tokens = Tokens
instrument-time = Tempo
instrument-agents = Agentes
unit-tokens-per-second = tok/s
unit-tokens = { $count ->
    [one] token
   *[other] tokens
}
state-thinking = Claude está pensando
state-writing = Claude está escrevendo
state-reading = Claude lê { $value }
state-searching = Claude busca { $value }
state-editing = Claude edita { $value }
state-creating = Claude cria { $value }
state-running = Claude executa { $value }
state-browsing = Claude consulta { $value }
state-using = Claude usa { $value }
state-waiting-for-agents = { $count ->
    [one] Claude espera 1 agente
   *[other] Claude espera { $count } agentes
}
state-waiting-for-answers = Claude espera suas respostas
session-waits-for-you = Espera sua resposta
thinking-reads = Lê
thinking-thinks = Pensa
thinking-compares = Compara
thinking-writes = Redige
percent = { $value }%
state-paused = Em pausa
state-queued = 1 prompt na fila
note-placeholder = Uma indicação para o Claude, depois enter · tab retoma
queued-after-the-reply = Enviado após a resposta
agents-at-work = { $count ->
    [one] 1 agente trabalhando
   *[other] { $count } agentes em paralelo
}
agents-out-of-sight = { $count ->
    [one] 1 agente
   *[other] { $count } agentes
}
agent-started-by-claude = Iniciado pelo Claude · { $value }
agent-view-placeholder = Um agente trabalhando não lê nada do que você digita aqui · esc volta
state-agent-working = { $value } · trabalhando
state-agent-done = { $value } · concluído
agent-read = { $count ->
    [one] 1 arquivo lido
   *[other] { $count } arquivos lidos
}
agent-searched = { $count ->
    [one] 1 busca
   *[other] { $count } buscas
}
agent-edited = { $count ->
    [one] 1 arquivo alterado
   *[other] { $count } arquivos alterados
}
agent-created = { $count ->
    [one] 1 arquivo criado
   *[other] { $count } arquivos criados
}
agent-ran = { $count ->
    [one] 1 comando
   *[other] { $count } comandos
}
agent-browsed = { $count ->
    [one] 1 página lida
   *[other] { $count } páginas lidas
}
agent-delegated = { $count ->
    [one] 1 agente iniciado
   *[other] { $count } agentes iniciados
}
agent-used = { $count ->
    [one] 1 ferramenta
   *[other] { $count } ferramentas
}
session-name = Sessão { $value }
cost-dollars = US${" "}{ $value }
quote-open = “
quote-close = ”
image-unsupported = O Claude não lê este tipo de imagem: PNG, JPEG, GIF ou WebP.
image-too-large = Esta imagem passa de 5 MB, o limite do Claude.
image-too-many = Uma mensagem leva no máximo 20 imagens, 20 MB no total.

## Conversation, when a reply does not end as Claude finished it

reply-stopped = Resposta interrompida.
reply-unauthorized = A Anthropic recusou a chave ou a conta.
reply-rejected = A Anthropic recusou o pedido. Se a conversa estiver longa demais, { -command-key }+N começa uma nova.
reply-rate-limited = Limite de uso atingido. Tente de novo mais tarde.
reply-overloaded = O Claude está sobrecarregado. Tente de novo em instantes.
reply-unreachable = A Anthropic não está respondendo. Verifique sua conexão e tente de novo.
reply-declined = O Claude se recusou a responder a este pedido.
reply-claude-code-failed = O Claude Code não conseguiu responder.
reply-oversized = Uma parte da resposta passa de 4 MB, mais do que o { -app-name } lê: a resposta é cortada e nada dela é guardado.
reply-crashed = O { -app-name } travou durante esta resposta: a conversa recomeça do zero.
reply-failed = A resposta não terminou.
conversation-restarted = Nova conversa: o Claude não vê mais o que veio antes.
conversation-compacted = Conversa resumida para o Claude:

## Conversation, the tools Claude uses: what each one does, in front of what it works on

tool-read = Ler
tool-write = Escrever
tool-edit = Editar
tool-run = $
tool-find-files = Encontrar
tool-search-text = Buscar
tool-fetch = Abrir
tool-search-web = Web
tool-delegate = Delegar
tool-message = Mensagem
tool-skill = Skill
tool-other = Ferramenta

## Conversation, how a tool ended, after what it worked on

tool-failed = Falhou
tool-refused = Recusado
tool-stopped = Interrompido
tool-lines = { $count ->
    [one] linha
   *[other] linhas
}
tool-files = { $count ->
    [one] arquivo
   *[other] arquivos
}
tool-matches = { $count ->
    [one] resultado
   *[other] resultados
}
tool-exit = Código
gutter-lines = lin.
code-new = Novo
code-fold = Recolher
editor-by-claude = Claude:
editor-created-by-claude = Criado pelo Claude ·
editor-by-you = Você:
editor-to-claude = A versão do Claude
editor-to-before = Antes do Claude
editor-to-yours = Suas alterações
editor-back = Voltar
editor-saved = Salvo a cada tecla
editor-not-saved = Não salvo
editor-outside = Este arquivo está fora da pasta da sessão: o Dot não o abre.
editor-not-a-file = Isto não é um arquivo.
editor-too-large = Este arquivo passa de 1 MiB: grande demais para ser editado aqui.
editor-not-text = Este arquivo não é texto.
editor-changed = Este arquivo mudou no disco desde que você o abriu: abra-o de novo para continuar.
editor-failed = Este arquivo não abre.
editor-lost = O Dot não conseguiu salvar { $value }: suas últimas edições não estão nele.

## Prompter, when Claude asks before it goes ahead

permission-run = Executar este comando?
permission-change = Alterar este arquivo?
permission-change-outside = Alterar este arquivo, fora do projeto?
permission-read-outside = Ler isto, fora do projeto?
permission-fetch = Abrir esta página?
permission-search-web = Buscar na web?
permission-use = Usar esta ferramenta?
permission-trust-project = Iniciar o Claude Code com as configurações deste projeto? Os hooks e servidores dele executam programas; recusados, o Claude trabalha só com as suas configurações.
permission-allow = Enter permitir
permission-deny = Esc recusar
grant-command = Tab sempre este comando
grant-changes = Tab todos os arquivos do projeto
grant-file = Tab sempre este
grant-host = Tab sempre este site
grant-search-web = Tab sempre a web
grant-tool = Tab sempre esta ferramenta
grant-project = Tab sempre este projeto
questions-asked = { $count ->
    [one] Claude te faz 1 pergunta
   *[other] Claude te faz { $count } perguntas
}
question-one-choice = Uma opção
question-several-choices = Várias opções
question-own-words = Outra…
question-next = Próxima →
question-send = Enviar →
question-pick-one = Marque ao menos uma opção
question-recommended = ◆ recomendada
question-preview = Prévia
question-previews = ▦ cada opção tem uma prévia: desça até ela para vê-la
question-keys-pick = ⏎ escolher · ↑↓ mover · ←→ pergunta · esc fechar
question-keys-check = ⏎ marcar · ↑↓ mover · ←→ pergunta · esc fechar
questions-missing = Falta: { $value }
footnote-label = { $value }:

## Settings
settings-title = Ajustes
settings-saved = Salvo a cada mudança
settings-unsaved = Não foi possível salvar os ajustes.
settings-choose = escolher
settings-change = mudar
settings-reset = padrão
settings-close = fechar
settings-default = Padrão
settings-rank = Ajuste
settings-conversation = Conversa
settings-display = Tela
setting-model = Modelo
setting-model-hint = O modelo que responde nesta sessão, a partir do próximo envio; uma sessão nova começa com o mesmo.
setting-effort = Esforço
setting-effort-hint = Quanto o Claude pensa nesta sessão antes de responder. Mais alto: mais lento e mais caro.
setting-summaries = Resumo automático
setting-summaries-hint = O Dot resume a conversa quando relê-la custa mais do que um resumo.
summaries-when-they-pay = Quando compensa
summaries-left-to-claude = Contexto cheio
setting-skills = Skills
setting-skills-hint = Com uma assinatura do Claude, o Claude só vê um skill quando você o nomeia, /nome ou @nome, ou o carrega na página de skills ({ -command-sign }K), pelo resto da conversa; sempre: todos, relidos a cada requisição.
setting-skill-sprites = Pixel art dos skills
setting-skill-sprites-hint = Um pequeno desenho no centro de cada skill do mapa, além da cor da sua família.
settings-sound = Som
setting-sound = Som
setting-sound-hint = Os sons do Dot, a partir do Spaceship: cliques para a sua mão, tons para o Claude. Digitar e pensar ficam em silêncio.
setting-volume = Volume
setting-volume-hint = A força dos sons, em passos de 5%. Cada passo soa no novo volume.
volume-percent = { $value }%
setting-agents = Agentes
setting-agents-hint = Com uma assinatura do Claude, o Claude só vê um agente, do Claude Code ou de um contêiner, quando você o nomeia com @nome, pelo resto da conversa; sempre: todos, a cada requisição.
listing-when-named = Ao nomeá-los
listing-always = Sempre
setting-permissions = Ações do Claude
setting-permissions-hint = Ler, escrever, executar um comando: sem perguntar, ou com uma pergunta a cada vez.
permissions-bypass = Permitidas de cara
permissions-ask = Perguntadas
setting-color = Cor
setting-color-hint = A cor desta sessão: o que muda neste momento, seu cartão, as ferramentas e o medidor. Cada sessão nova pega uma cor que nenhuma outra tem.
hue-orange = Laranja
hue-red = Vermelho
hue-amber = Âmbar
hue-green = Verde
hue-cyan = Ciano
hue-blue = Azul
hue-violet = Violeta
hue-pink = Rosa
setting-language = Idioma
setting-language-hint = O idioma de todos os textos do Dot. O Claude responde no idioma da sua pergunta.
setting-column = Largura da coluna
setting-column-hint = O máximo de caracteres por linha. Uma janela estreita mostra menos.
column-characters = { $value } col
setting-reading-line = Linha de leitura
setting-reading-line-hint = A altura da faixa onde você escreve. Ela se move na hora.
reading-line-middle = No meio
reading-line-third = A um terço
setting-caret = Cursor _
setting-caret-hint = O _ da linha de escrita e da resposta.
caret-blinking = Pisca
caret-steady = Fixo
setting-sessions-column = Coluna de sessões
setting-sessions-column-hint = Auto: aparece assim que a janela fica larga o bastante.
sessions-column-auto = Auto
sessions-column-never = Nunca
setting-status-bar = Barra de status
setting-status-bar-hint = A linha de baixo: modelo, pasta, contexto, custo. Oculta, só volta nas configurações.
setting-state-colors = Cores de estado
setting-state-colors-hint = ✓ em verde, ✗ em vermelho; o medidor de contexto na cor da sessão quando sobe, e a partir de 80%.
setting-tool-colors = Cores das ferramentas
setting-tool-colors-hint = O glifo de cada ferramenta (▤ ⌕ ✎ ⌘ ⧉), na cor da sessão.
toggle-on = Sim
toggle-off = Não
setting-size = Tamanho
setting-size-hint = Tamanho de tudo o que o Dot desenha: texto, margens, barra de status, ajustes; 80% era o tamanho anterior.
size-percent = { $value }%
settings-outputs = Saídas de comandos
setting-output-cleaning = Limpeza do terminal
setting-output-cleaning-hint = Cores e linhas redesenhadas no lugar (barras de progresso) retiradas do que o Claude lê; uma linha redesenhada é contada uma vez.
setting-output-rewriting = Reescrita sem perda
setting-output-rewriting-hint = Caminhos repetidos escritos uma vez, listas de arquivos recolhidas, JSON sem espaços, árvores, tabelas, git status e git log mais curtos; nada se perde.
setting-output-progress = Progresso contado
setting-output-progress-hint = Progresso de ferramentas conhecidas (builds, instalações) e testes aprovados contados: [+12 lines: build progress]; os erros ficam inteiros.
setting-contents-cut = Corte de arquivos e diffs
setting-contents-cut-hint = Um arquivo ou diff maior que o primeiro tamanho é reduzido para o segundo, guardado inteiro em /tmp/dot-whole; medido: 10 → 6 KB.
setting-outputs-cut = Corte de outras saídas
setting-outputs-cut-hint = Qualquer outra saída maior que o primeiro tamanho é reduzida para o segundo se o corte tirar 4 KB ou mais, guardada inteira em /tmp/dot-whole; medido: 7 → 3 KB.
cut-never = Nunca
cut-bounds = { $value } KB
settings-connection = Conexão
setting-folder = Pasta
setting-folder-hint = Enter abre o seletor de pastas; uma sessão nova abre na escolhida.
folder-none = Nenhuma
folder-picker-prompt = Abrir uma sessão aqui
setting-account = Conta
setting-account-hint = Enter muda a conexão: plano Claude, conta Anthropic ou chave de API.
account-none = Nenhuma
setting-api-key = Chave de API
setting-api-key-hint = Enter para colar uma, enter de novo para verificá-la. Ela vai para o chaveiro, nunca em texto puro.
api-key-none = Nenhuma
api-key-kept = No chaveiro
api-key-checking = Verificando…
setting-sign-out = Sair
setting-sign-out-hint = Enter e depois enter de novo para confirmar. O Dot esquece sua conexão; o Claude Code e o ant continuam conectados.
sign-out-confirm = Enter de novo para confirmar
selection-label = Seleção
selection-characters = { $value } car.
selection-lines = { $value } linhas
selection-copy = Copiar
selection-copied = Copiado

## Wheel (right click): its sectors and what it says beside the pointer

fan-clear = Apagar
fan-effort = Esforço
fan-model = Modelo
fan-pull-further = Puxe mais longe
fan-pass-the-circle = Passe o círculo
fan-right-click-closes = Clique direito fecha
fan-nothing-to-clear = Nada para apagar
fan-wait-for-reply = Espera o fim da resposta
fan-exchanges = { $count ->
    [one] −1 troca
   *[other] −{ $count } trocas
}
fan-all = Tudo
fan-current = Atual
fan-skills = Skills

## Skills page: the map of the context and the skills to load

skills-title = Skills
skills-loaded = { $count ->
    [one] { $count } carregado
   *[other] { $count } carregados
}
skills-per-request = +{ $value } tokens por requisição
skills-in-catalog = { $count } no catálogo
skills-drag-into-map = Arraste para o mapa
skills-no-match = Nada corresponde · ⌫
skills-more-below = ↓ mais { $count } · roda · digitar filtra
skills-more-above = ↑ mais { $count }
skills-favorites = Favoritos
skills-others = Outros
skills-reading = Lendo os skills do Claude Code…
skills-only-through-claude-code = Os skills passam pelo Claude Code: entre com um plano do Claude
skills-claude-code-silent = O Claude Code não disse quais skills tem
skills-stopped = Leitura dos skills interrompida
skills-always-listed = Ajuste Skills: sempre · o Claude lê todos
skills-none-installed = Nenhum skill para carregar
skills-system = Sistema
skills-conversation = Conversa
skills-exchanges = { $count ->
    [one] { $count } troca
   *[other] { $count } trocas
}
skills-last-prompt = Última: { $value }
skills-tokens = tokens
skills-always-there = Sempre lá
skills-click = Clique
skills-or-drag-out-unloads = ou arrastar para fora descarrega
skills-goes-to-last-exchange = vai à última troca
skills-drag-out = Arrastar para fora
skills-forgets-it-all = a esquece inteira
skills-used-of = usados de { $value }
skills-area-note = A área vale os tokens, menos os skills, ampliados para pegá-los
skills-drop-to-load = Soltar: carregar { $value }
skills-drop-to-unload = Soltar: descarregar { $value }
skills-drop-to-forget = Soltar: esquecer toda a conversa
skills-drag-into-map-to-load = Arraste para o mapa para carregar
skills-wait-to-forget = Espera a resposta terminar para esquecê-la
skills-key-drag = Arrastar
skills-key-load = carregar
skills-key-unload = descarregar
skills-key-favorite = favorito
skills-key-type = Digitar
skills-key-search = buscar
status-skills = Skills
status-skills-listed = { $count ->
    [one] { $count } skill
   *[other] { $count } skills
}
