### Dot texts in French.
### One line per text: `identifier = text`. Identifiers are never translated.
### `{ -app-name }` inserts the app name.

-app-name = Dot

## Window

window-title = { -app-name }

## App menu, in the macOS menu bar

menu-about = À propos de { -app-name }
menu-services = Services
menu-hide = Masquer { -app-name }
menu-hide-others = Masquer les autres
menu-show-all = Tout afficher
menu-quit = Quitter { -app-name }

## Errors that stop Dot

error-event-loop = La boucle d’évènements de { -app-name } n’a pas pu tourner.
error-window = { -system } a refusé d’ouvrir la fenêtre de { -app-name }.
error-surface = La fenêtre de { -app-name } n’a pas pu être reliée à la carte graphique.
error-adapter = Aucune carte graphique compatible n’a été trouvée.
error-device = La carte graphique n’a pas pu être ouverte.
error-unsupported-surface = La carte graphique ne sait pas dessiner dans la fenêtre de { -app-name }.
error-surface-lost = La surface de dessin de { -app-name } a été perdue.
error-text = { -app-name } n’a pas pu dessiner son texte.

## Sign-in screen, shown while nothing connects Dot to Claude

sign-in-title = Connexion à Claude
sign-in-intro = Choisis comment { -app-name } utilise Claude.
sign-in-claude-account = Compte Claude
sign-in-claude-account-detail = Ton abonnement Pro ou Max, via Claude Code
sign-in-anthropic-account = Compte Anthropic
sign-in-anthropic-account-detail = Facturé à l’usage, Console Anthropic, via ant
sign-in-api-key = Clé API
sign-in-api-key-detail = Facturée à l’usage, Console Anthropic
sign-in-choose-hint = ↑↓ choisir · entrée valider
sign-in-key-prompt = Colle ta clé API Anthropic.
sign-in-key-hint = { -command-key }+V coller · entrée connecter · échap retour
sign-in-checking-key = Vérification de la clé auprès d’Anthropic…
sign-in-waiting-for-claude-code = Connexion dans ton navigateur, via Claude Code…
sign-in-waiting-for-ant = Connexion dans ton navigateur, via ant…
sign-in-cancel-hint = Échap annuler
sign-in-key-malformed = Ce n’est pas une clé API Anthropic : elle commence par sk-ant-.
sign-in-key-rejected = Anthropic a refusé cette clé.
sign-in-anthropic-unreachable = Anthropic ne répond pas. Vérifie ta connexion, puis réessaie.
sign-in-claude-code-missing = Claude Code n’est pas installé. Installe-le, puis réessaie.
sign-in-claude-code-failed = La connexion via Claude Code n’a pas abouti.
sign-in-ant-missing = L’outil ant d’Anthropic n’est pas installé : brew install anthropics/tap/ant
sign-in-account-failed = La connexion au compte Anthropic via ant n’a pas abouti.
sign-in-not-connected = { -app-name } n’est plus connecté à Claude.
sign-in-storage-failed = Le trousseau de { -system } a refusé l’accès.
sign-in-crashed = { -app-name } a planté pendant la connexion. Réessaie.

## Status bar, at the bottom of a connected window

status-five-hour-limit = 5 h
status-weekly-limit = 7 j
effort-low = Faible
effort-medium = Moyen
effort-high = Élevé
effort-extra-high = Très élevé
effort-max = Max

## Prompter, above the status bar

suggestion-explain-project = Explique-moi ce projet
suggestion-fix-bug = Trouve et corrige un bug
suggestion-write-tests = Écris les tests qui manquent
suggestion-review-changes = Relis mes derniers changements
suggestion-simplify-code = Rends ce code plus simple
suggestion-find-startup = Où se fait le démarrage de l'app ?
suggestion-summarize-commits = Résume les derniers commits
suggestion-run-tests = Lance les tests et répare ce qui casse

## Key help, beside the reading line while nothing happens

help-send-key = Entrée
help-send = envoyer
help-new-line-key = Maj+entrée
help-new-line = aller à la ligne
help-pause-key = Tab
help-pause = pause
help-stop-key = Échap
help-stop = arrêter
help-review-key = Molette
help-review = relire
help-switch-key = { -command-sign }↑ { -command-sign }↓
help-switch = changer de session
help-settings-key = { -command-sign } molette
help-settings = réglages

## Images, in the prompter and the conversation

image-label = Image
image-pasted = Image collée
size-kilobytes = Ko
size-megabytes = Mo
decimal-separator = ,
unit-seconds = s
instrument-tokens = Jetons
instrument-time = Durée
instrument-agents = Agents
unit-tokens-per-second = j/s
unit-tokens = { $count ->
    [one] jeton
   *[other] jetons
}
state-thinking = Claude réfléchit
state-writing = Claude écrit
state-reading = Claude lit { $value }
state-searching = Claude cherche { $value }
state-editing = Claude modifie { $value }
state-creating = Claude crée { $value }
state-running = Claude lance { $value }
state-browsing = Claude consulte { $value }
state-using = Claude utilise { $value }
state-waiting-for-agents = { $count ->
    [one] Claude attend 1 agent
   *[other] Claude attend { $count } agents
}
state-waiting-for-answers = Claude attend tes réponses
session-waits-for-you = Attend ta réponse
thinking-reads = Lit
thinking-thinks = Réfléchit
thinking-compares = Compare
thinking-writes = Rédige
percent = { $value }{"\u00a0"}%
state-paused = En pause
state-queued = 1 prompt en attente
note-placeholder = Une indication pour Claude, puis entrée · tab reprend
queued-after-the-reply = Envoyé après la réponse
agents-at-work = { $count ->
    [one] 1 agent au travail
   *[other] { $count } agents en parallèle
}
agents-out-of-sight = { $count ->
    [one] 1 agent
   *[other] { $count } agents
}
agent-started-by-claude = Lancé par Claude · { $value }
agent-view-placeholder = Un agent au travail ne lit rien de ce qu’on écrit · échap revient
state-agent-working = { $value } · travaille
state-agent-done = { $value } · a fini
agent-read = { $count ->
    [one] 1 fichier lu
   *[other] { $count } fichiers lus
}
agent-searched = { $count ->
    [one] 1 recherche
   *[other] { $count } recherches
}
agent-edited = { $count ->
    [one] 1 fichier modifié
   *[other] { $count } fichiers modifiés
}
agent-created = { $count ->
    [one] 1 fichier créé
   *[other] { $count } fichiers créés
}
agent-ran = { $count ->
    [one] 1 commande
   *[other] { $count } commandes
}
agent-browsed = { $count ->
    [one] 1 page lue
   *[other] { $count } pages lues
}
agent-delegated = { $count ->
    [one] 1 agent lancé
   *[other] { $count } agents lancés
}
agent-used = { $count ->
    [one] 1 outil
   *[other] { $count } outils
}
session-name = Session { $value }
cost-dollars = { $value }{"\u00a0"}$
quote-open = «{"\u00a0"}
quote-close = {"\u00a0"}»
image-unsupported = Ce n’est pas une image que Claude lit : PNG, JPEG, GIF ou WebP.
image-too-large = Cette image dépasse 5 Mo, la limite de Claude.
image-too-many = Un envoi joint 20 images au plus, 20 Mo en tout.

## Conversation, when a reply does not end as Claude finished it

reply-stopped = Réponse arrêtée.
reply-unauthorized = Anthropic a refusé la clé ou le compte.
reply-rejected = Anthropic a refusé la demande. Si la conversation est trop longue, { -command-key }+N en commence une nouvelle.
reply-rate-limited = Limite d’utilisation atteinte. Réessaie plus tard.
reply-overloaded = Claude est surchargé. Réessaie dans un instant.
reply-unreachable = Anthropic ne répond pas. Vérifie ta connexion, puis réessaie.
reply-declined = Claude a refusé de répondre à cette demande.
reply-claude-code-failed = Claude Code n’a pas pu répondre.
reply-oversized = Une partie de la réponse dépasse 4 Mo, plus que { -app-name } ne lit : la réponse est coupée et rien n’en est gardé.
reply-crashed = { -app-name } a planté pendant cette réponse : la conversation repart de zéro.
reply-failed = La réponse ne s’est pas terminée.
conversation-restarted = Nouvelle conversation : Claude ne voit plus ce qui précède.
conversation-compacted = Conversation résumée pour Claude :

## Conversation, the tools Claude uses: what each one does, in front of what it works on

tool-read = Lire
tool-write = Écrire
tool-edit = Modifier
tool-run = $
tool-find-files = Trouver
tool-search-text = Chercher
tool-fetch = Ouvrir
tool-search-web = Web
tool-delegate = Déléguer
tool-message = Message
tool-skill = Skill
tool-other = Outil

## Conversation, how a tool ended, after what it worked on

tool-failed = Échec
tool-refused = Refusé
tool-stopped = Arrêté
tool-lines = { $count ->
    [one] ligne
   *[other] lignes
}
tool-files = { $count ->
    [one] fichier
   *[other] fichiers
}
tool-matches = { $count ->
    [one] résultat
   *[other] résultats
}
tool-exit = Code
gutter-lines = l.
code-new = Nouveau
code-fold = Replier
editor-by-claude = Claude :
editor-created-by-claude = Créé par Claude ·
editor-by-you = Toi :
editor-to-claude = La version de Claude
editor-to-before = Avant Claude
editor-to-yours = Tes retouches
editor-back = Revenir
editor-saved = Enregistré à chaque frappe
editor-not-saved = Pas enregistré
editor-outside = Ce fichier est hors du dossier de la session : Dot ne l’ouvre pas.
editor-not-a-file = Ce n’est pas un fichier.
editor-too-large = Ce fichier dépasse 1 Mio : trop grand pour être retouché ici.
editor-not-text = Ce fichier n’est pas du texte.
editor-changed = Ce fichier a changé sur le disque depuis que tu l’as ouvert : rouvre-le pour continuer.
editor-failed = Ce fichier ne s’ouvre pas.
editor-lost = Dot n’a pas pu enregistrer { $value } : tes dernières retouches n’y sont pas.

## Prompter, when Claude asks before it goes ahead

permission-run = Lancer cette commande ?
permission-change = Modifier ce fichier ?
permission-change-outside = Modifier ce fichier, hors du projet ?
permission-read-outside = Lire ceci, hors du projet ?
permission-fetch = Ouvrir cette page ?
permission-search-web = Chercher sur le web ?
permission-use = Utiliser cet outil ?
permission-trust-project = Lancer Claude Code avec les réglages de ce projet ? Ses hooks et serveurs lancent des programmes ; refusés, Claude travaille avec vos seuls réglages.
permission-allow = Entrée autoriser
permission-deny = Échap refuser
grant-command = Tab toujours cette commande
grant-changes = Tab tous les fichiers du projet
grant-file = Tab toujours celui-ci
grant-host = Tab toujours ce site
grant-search-web = Tab toujours le web
grant-tool = Tab toujours cet outil
grant-project = Tab toujours ce projet
questions-asked = { $count ->
    [one] Claude te pose 1 question
   *[other] Claude te pose { $count } questions
}
question-one-choice = Un choix
question-several-choices = Plusieurs choix
question-own-words = Autre…
question-next = Suivant →
question-send = Envoyer →
question-pick-one = Coche au moins un choix
question-recommended = ◆ recommandé
question-preview = Aperçu
question-previews = ▦ chaque choix a un aperçu : descends dessus pour le voir
question-keys-pick = ⏎ choisir · ↑↓ bouger · ←→ question · échap fermer
question-keys-check = ⏎ cocher · ↑↓ bouger · ←→ question · échap fermer
questions-missing = Il manque : { $value }
footnote-label = { $value }{"\u00a0"}:

## Settings
settings-title = Réglages
settings-saved = Enregistré à chaque changement
settings-unsaved = Les réglages n'ont pas pu être enregistrés.
settings-choose = choisir
settings-change = changer
settings-reset = défaut
settings-close = fermer
settings-default = Défaut
settings-rank = Réglage
settings-conversation = Conversation
settings-display = Affichage
setting-model = Modèle
setting-model-hint = Le modèle qui répond dans cette session, à partir du prochain envoi ; une nouvelle session reprend le même.
setting-effort = Effort
setting-effort-hint = Combien Claude réfléchit dans cette session avant de répondre. Plus haut : plus lent, plus cher.
setting-summaries = Résumé automatique
setting-summaries-hint = Dot résume la conversation quand la relire coûte plus qu'un résumé.
summaries-when-they-pay = Quand il paie
summaries-left-to-claude = Contexte plein
setting-skills = Skills
setting-skills-hint = Avec un abonnement Claude, Claude ne voit un skill qu'une fois nommé, /nom ou @nom, ou chargé dans la page des skills ({ -command-sign }K), pour le reste de la conversation ; toujours : tous, relus à chaque requête.
setting-skill-sprites = Pixel art des skills
setting-skill-sprites-hint = Un petit dessin au centre de chaque skill de la carte, en plus de la couleur de sa famille.
settings-sound = Son
setting-sound = Son
setting-sound-hint = Les sons de Dot, d'après Spaceship : des clics pour ta main, des tons pour Claude. Taper et réfléchir restent silencieux.
setting-volume = Volume
setting-volume-hint = La force des sons, par crans de 5 %. Chaque cran se fait entendre au nouveau volume.
volume-percent = { $value } %
setting-agents = Agents
setting-agents-hint = Avec un abonnement Claude, Claude ne voit un agent, de Claude Code ou d'un conteneur, qu'une fois nommé avec @nom, pour le reste de la conversation ; toujours : tous, à chaque requête.
listing-when-named = Quand nommés
listing-always = Toujours
setting-permissions = Actions de Claude
setting-permissions-hint = Lire, écrire, lancer une commande : sans question, ou une question à chaque fois.
permissions-bypass = Accordées d'office
permissions-ask = Demandées
setting-color = Couleur
setting-color-hint = La couleur de cette session : ce qui change en ce moment, sa vignette, les outils et la jauge. Chaque nouvelle session prend une couleur qu’aucune autre n’a.
hue-orange = Orange
hue-red = Rouge
hue-amber = Ambre
hue-green = Vert
hue-cyan = Cyan
hue-blue = Bleu
hue-violet = Violet
hue-pink = Rose
setting-language = Langue
setting-language-hint = La langue de tous les textes de Dot. Claude répond dans celle de ta question.
setting-column = Largeur de colonne
setting-column-hint = Le nombre de caractères par ligne, au plus. Une fenêtre étroite en met moins.
column-characters = { $value } col
setting-reading-line = Ligne de lecture
setting-reading-line-hint = La hauteur de la bande où l'on écrit. Elle bouge tout de suite.
reading-line-middle = Au centre
reading-line-third = Au tiers
setting-caret = Curseur _
setting-caret-hint = Le _ de la ligne d'écriture et de la réponse.
caret-blinking = Clignote
caret-steady = Fixe
setting-sessions-column = Colonne des sessions
setting-sessions-column-hint = Auto : affichée dès que la fenêtre est assez large.
sessions-column-auto = Auto
sessions-column-never = Jamais
setting-status-bar = Barre d’état
setting-status-bar-hint = La ligne du bas : modèle, dossier, contexte, coût. Cachée, elle ne revient que dans les réglages.
setting-state-colors = Couleurs des états
setting-state-colors-hint = ✓ en vert, ✗ en rouge ; la jauge du contexte dans la couleur de la session quand elle monte, et dès 80 %.
setting-tool-colors = Couleurs des outils
setting-tool-colors-hint = Le glyphe de chaque outil (▤ ⌕ ✎ ⌘ ⧉), dans la couleur de la session.
toggle-on = Oui
toggle-off = Non
setting-size = Taille
setting-size-hint = Taille de tout ce que Dot dessine : texte, marges, barre d'état, réglages ; 80 % était la taille d'avant.
size-percent = { $value } %
settings-outputs = Sorties des commandes
setting-output-cleaning = Nettoyage du terminal
setting-output-cleaning-hint = Couleurs et lignes redessinées sur place (barres de progression) retirées de ce que Claude lit ; une ligne redessinée est dite une fois.
setting-output-rewriting = Réécritures sans perte
setting-output-rewriting-hint = Chemins répétés écrits une fois, listes de fichiers repliées, JSON sans espaces, arbres, tables, git status et git log plus courts ; rien n'est perdu.
setting-output-progress = Progression comptée
setting-output-progress-hint = Progression des outils reconnus (builds, installations) et tests réussis comptés : [+12 lines: build progress] ; les erreurs restent entières.
setting-contents-cut = Coupe des fichiers et diffs
setting-contents-cut-hint = Un fichier ou un diff plus long que la première taille est ramené vers la seconde, gardé entier dans /tmp/dot-whole ; mesuré : 10 → 6 Ko.
setting-outputs-cut = Coupe des autres sorties
setting-outputs-cut-hint = Une autre sortie plus longue que la première taille est ramenée vers la seconde si la coupe retire 4 Ko au moins, gardée entière dans /tmp/dot-whole ; mesuré : 7 → 3 Ko.
cut-never = Jamais
cut-bounds = { $value } Ko
settings-connection = Connexion
setting-folder = Dossier
setting-folder-hint = Entrée ouvre le sélecteur de dossier ; une nouvelle session s'ouvre dans celui choisi.
folder-none = Aucun
folder-picker-prompt = Ouvrir une session ici
setting-account = Compte
setting-account-hint = Entrée change de connexion : abonnement Claude, compte Anthropic ou clé API.
account-none = Aucun
setting-api-key = Clé API
setting-api-key-hint = Entrée pour en coller une, entrée encore pour la vérifier. Elle va dans le trousseau, jamais en clair.
api-key-none = Aucune
api-key-kept = Dans le trousseau
api-key-checking = Vérification…
setting-sign-out = Se déconnecter
setting-sign-out-hint = Entrée, puis entrée encore pour confirmer. Dot oublie sa connexion ; Claude Code et ant restent connectés.
sign-out-confirm = Entrée encore pour confirmer
selection-label = Sélection
selection-characters = { $value } car.
selection-lines = { $value } lignes
selection-copy = Copier
selection-copied = Copié

## Wheel (right click): its sectors and what it says beside the pointer

fan-clear = Effacer
fan-effort = Effort
fan-model = Modèle
fan-pull-further = Tirer plus loin
fan-pass-the-circle = Passer le cercle
fan-right-click-closes = Clic droit ferme
fan-nothing-to-clear = Rien à effacer
fan-wait-for-reply = Attend la fin de la réponse
fan-exchanges = { $count ->
    [one] −1 échange
   *[other] −{ $count } échanges
}
fan-all = Tout
fan-current = Actuel
fan-skills = Skills

## Skills page: the map of the context and the skills to load

skills-title = Skills
skills-loaded = { $count ->
    [one] { $count } chargé
   *[other] { $count } chargés
}
skills-per-request = +{ $value } jetons par requête
skills-in-catalog = { $count } au catalogue
skills-drag-into-map = À glisser dans la carte
skills-no-match = Rien ne correspond · ⌫
skills-more-below = ↓ { $count } de plus · molette · taper filtre
skills-more-above = ↑ { $count } de plus
skills-favorites = Favoris
skills-others = Autres
skills-reading = Lecture des skills de Claude Code…
skills-only-through-claude-code = Les skills passent par Claude Code : connecte-toi avec un abonnement Claude
skills-claude-code-silent = Claude Code n'a pas dit quels skills il a
skills-stopped = Lecture des skills arrêtée
skills-always-listed = Réglage Skills : toujours · Claude les lit tous
skills-none-installed = Aucun skill à charger
skills-system = Système
skills-conversation = Conversation
skills-exchanges = { $count ->
    [one] { $count } échange
   *[other] { $count } échanges
}
skills-last-prompt = Dernier : { $value }
skills-tokens = jetons
skills-always-there = Toujours là
skills-click = Clic
skills-or-drag-out-unloads = ou glisser dehors décharge
skills-goes-to-last-exchange = va au dernier échange
skills-drag-out = Glisser dehors
skills-forgets-it-all = l'oublie entière
skills-used-of = utilisés sur { $value }
skills-area-note = L'aire vaut les jetons, sauf les skills, agrandis pour les attraper
skills-drop-to-load = Lâcher : charger { $value }
skills-drop-to-unload = Lâcher : décharger { $value }
skills-drop-to-forget = Lâcher : oublier toute la conversation
skills-drag-into-map-to-load = Glisser dans la carte pour charger
skills-wait-to-forget = Attend la fin de la réponse pour l'oublier
skills-key-drag = Glisser
skills-key-load = charger
skills-key-unload = décharger
skills-key-favorite = favori
skills-key-type = Taper
skills-key-search = chercher
status-skills = Skills
status-skills-listed = { $count ->
    [one] { $count } skill
   *[other] { $count } skills
}
