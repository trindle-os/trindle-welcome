
# machine translated (Brazilian Portuguese), not yet reviewed by a person.

# Name of the welcome window, and the title of its first page.
welcome-title = Boas-vindas ao Trindle

# Title of the second page, about opening the ring.
welcome-page-ring = Abra o anel
# Shown when the desktop has the bar, in place of the title above: the page about opening the menu.
welcome-page-ring-bar = Abra o menu

# Title of the third page, where the first apps are picked.
welcome-page-apps = Escolha aplicativos

# Title of the fourth page, where more apps are picked.
welcome-page-more-apps = Mais opções

# Title of the fifth page, about plugins.
welcome-page-plugins = Plugins acrescentam mais

# Title of the sixth page, about crash reports.
welcome-page-reports = Ajude a corrigir o Trindle

# Title of the last page, with a few things worth knowing.
welcome-page-know = Informações úteis

# Sentence under the title of the first page.
welcome-sentence-hello = Tudo o que é preciso está em um só círculo, chamado anel.
# Shown when the desktop has the bar, in place of the sentence above.
welcome-sentence-hello-bar = Tudo o que é preciso está na barra ou no menu dela.

# Sentence under the title of the third page.
welcome-sentence-apps = Os aplicativos desta página são Flatpaks do Flathub.

# Sentence under the title of the fourth page.
welcome-sentence-more-apps = Os aplicativos desta página são Flatpaks do Flathub.

# Sentence under the title of the fifth page.
welcome-sentence-plugins = Plugins são extras de Aplicativos e só podem fazer o que é permitido.

# Sentence under the title of the last page.
welcome-sentence-know = Algumas coisas que tornam o Trindle diferente.

# Top right of every page: where the person is in the tour.
welcome-step = Passo { $n } de { $total }

# Read out by the screen reader when a page opens: its title, where it is in the tour, then its sentence.
welcome-page-spoken = { $title }. Passo { $n } de { $total }. { $sentence }

# Note written in the file that marks the tour as seen (welcome-done in the settings folder).
welcome-done-file-note = O tour de boas-vindas já foi visto e abre em Todos os aplicativos. Apague o arquivo para vê-lo de novo no próximo login.

# Name of the round button at the foot that closes the tour.
welcome-close = Fechar

# Name of the round button at the foot that goes to the page before.
welcome-back = Voltar

# Name of the main button at the foot of most pages, that goes to the next page.
welcome-next = Avançar

# Name of the main button at the foot of the apps page once some are picked.
welcome-install = Instalar os aplicativos escolhidos

# Name of the main button at the foot of the last page, that ends the tour.
welcome-start = Começar a usar o Trindle

# Foot of the apps pages while the computer is offline.
welcome-offline = Conecte-se à internet para instalar aplicativos.

# Name of the round button at the foot that installs the failed apps again.
welcome-retry = Tentar de novo

# Foot while apps are going in: their names.
welcome-installing = Instalando { $names }.

# Foot while apps are going in: their names, then how long is left.
welcome-installing-left = Instalando { $names }, { $left }.

# Foot after apps went in: they are in the ring now.
welcome-installed =
    { $n ->
        [one] { $names } já está no anel.
        [many] { $names } já estão no anel.
       *[other] { $names } já estão no anel.
    }
# Foot after apps went in: they are in the menu now. Shown when the desktop has the bar, in place of the message above.
welcome-installed-bar =
    { $n ->
        [one] { $names } já está no menu.
       *[other] { $names } já estão no menu.
    }

# Red line at the foot when the apps could not be installed, with what Flatpak said.
welcome-failed = O Trindle não conseguiu instalar os aplicativos. { $why }

# Said when Flatpak gave no reason for the apps not going in.
welcome-flatpak-refused = O Flatpak não os instalou.

# Foot of the apps pages: the apps picked so far.
welcome-chosen = Escolhidos: { $names }.

# Names of apps when there are more than three: the first two, then how many others.
welcome-named-more = { $first }, { $second } e mais { $more }

# Head of a card of apps: web browsers.
welcome-kind-browser = Navegador

# Head of a card of apps: email programs.
welcome-kind-email = E-mail

# Head of a card of apps: chat programs.
welcome-kind-chat = Bate-papo

# Head of a card of apps: office programs.
welcome-kind-office = Escritório

# Head of a card of apps: music and video players.
welcome-kind-media = Música e vídeo

# Head of a card of apps: pictures and drawing.
welcome-kind-pictures = Imagens e desenho

# Head of a card of apps: notes and passwords.
welcome-kind-notes = Notas e senhas

# Head of a card of apps: PDF readers and games.
welcome-kind-pdf = PDF e jogos

# Shown in a card of apps when none of them is on Flathub.
welcome-kind-empty = Nenhum deles está no Flathub no momento.

# Beside an app that has been installed.
welcome-app-installed = Instalado

welcome-flatpak-off = O Flatpak está desativado
welcome-flatpak-needed = Os aplicativos desta página precisam do Flatpak.
welcome-flatpak-switch = Flatpak
welcome-flatpak-not-on = O Flatpak não foi ativado.
# Beside an app that is going in now.
welcome-app-installing = Instalando

# Name of the round button on an app's row that picks it, once picked.
welcome-app-picked = { $name }, escolhido

# Name of the round button on an app's row that picks it.
welcome-app-pick = Escolher { $name }

# Head of the card that lists the plugins on offer.
welcome-plugins-card = Os plugins

# Name of the button that opens Apps at its Plugins page.
welcome-plugins-open = Abrir plugins em Aplicativos

# Said in the plugins card while there are none to show.
welcome-plugins-none = Os plugins disponíveis ficam em Aplicativos.

# The one question about crash reports.
welcome-reports-question = Enviar um relatório quando ocorrer um problema, para ajudar a corrigir o Trindle? O relatório sempre é mostrado antes.

# Second note under the question about crash reports.
welcome-reports-settings = Pode ser mudado em Configurações, em Relatórios de problemas.

# The answer that turns crash reports off.
welcome-reports-no = Não

# The answer that turns crash reports on.
welcome-reports-yes = Sim, perguntar

# Name the screen reader gives to the choice between the two answers.
welcome-reports-choice = Enviar um relatório quando ocorrer um problema

# Head of a card on the last page.
welcome-know-boxes = Os aplicativos rodam em caixas próprias

# Line in that card.
welcome-know-boxes-line = Permissões, em Aplicativos, mostra o que cada aplicativo pode usar.

# Head of a card on the last page.
welcome-know-updates = As atualizações de segurança se instalam automaticamente

# Line in that card.
welcome-know-updates-line = Elas se instalam todos os dias, sem perguntar. As outras atualizações esperam para ser instaladas.

# Head of a card on the last page.
welcome-know-ring = Configurações e Aplicativos estão no anel
# Head of a card on the last page. Shown when the desktop has the bar, in place of the head above.
welcome-know-ring-bar = Configurações e Aplicativos estão na barra

# Line in that card.
welcome-know-ring-line = Elas ficam no meio do anel, acima da hora.
# Line in that card. Shown when the desktop has the bar, in place of the line above.
welcome-know-ring-line-bar = Estão na lista Ferramentas, na ponta esquerda.

# Head of a card on the last page.
welcome-know-help = A ajuda está em Configurações

# Line in that card.
welcome-know-help-line = O tour abre de novo em Todos os aplicativos, onde se chama Boas-vindas.



# Title of the first page, which asks how much the person knows.
welcome-page-level = Nível de experiência

# Sentence under that title.
welcome-sentence-level = Escolha o mais próximo, e o tour pula o que já é conhecido.

# Name of the answer for someone who has not used Linux.
welcome-level-new = Novo no Linux

# Line in that answer's card.
welcome-level-new-line = Todas as páginas, inclusive como funciona qualquer desktop Linux.

# Name of the answer for someone who has used Linux.
welcome-level-linux = Já usei Linux

# Line in that answer's card.
welcome-level-linux-line = Só o que é especial no Trindle. O básico do Linux é pulado.

# Name of the answer for someone who has used Trindle.
welcome-level-trindle = Já usei o Trindle

# Line in that answer's card.
welcome-level-trindle-line = Fecha o tour agora e não o mostrará de novo.

# Title of the page about files and folders.
welcome-page-files = Arquivos

# Sentence under that title.
welcome-sentence-files = Todos os arquivos ficam na pasta pessoal.

# Title of the page about getting software.
welcome-page-software = Como obter programas

# Sentence under that title.
welcome-sentence-software = Os aplicativos vêm de Aplicativos, não de arquivos de instalação baixados da web.

# Title of the page about the administrator password.
# SAFETY: needs a human review before it ships
welcome-page-admin = A senha do administrador

# Sentence under that title.
welcome-sentence-admin = Antes de uma mudança que afeta o computador inteiro, uma senha é pedida.

# Title of the page about snapshots.
welcome-page-snapshots = Instantâneos

# Sentence under that title.
welcome-sentence-snapshots = O Trindle salva cópias do sistema, para que uma atualização possa ser desfeita.

# Title of the page about the person's own words.
welcome-page-words = Palavras personalizadas

# Sentence under that title.
welcome-sentence-words = Mude qualquer palavra que o Trindle mostra, ou adicione outro idioma.

# Head of a card on the files page.
welcome-files-home = Uma pasta pessoal

# Line in that card.
welcome-files-home-line = Documentos, Downloads e Imagens ficam dentro dela. O Folders abre ali.

# Head of a card on the files page.
welcome-files-drives = Sem letras de unidade

# Line in that card.
welcome-files-drives-line = Um pen drive USB ou outro disco aparece no Folders quando é conectado.

# Head of a card on the files page.
welcome-files-hidden = Arquivos ocultos

# Line in that card.
welcome-files-hidden-line = Arquivos e pastas com nome que começa com ponto, como .config, ficam ocultos. Eles guardam as configurações de um aplicativo.

# Head of a card on the software page.
welcome-software-exe = Sem arquivos de instalação

# Line in that card.
welcome-software-exe-line = Arquivos de instalação do Windows, que terminam em .exe, não rodam aqui. Procure o aplicativo em Aplicativos.

# Head of a card on the software page.
welcome-software-updates = Atualizações em um só lugar

# Line in that card.
welcome-software-updates-line = Aplicativos e Configurações mantêm tudo atualizado, então nenhum aplicativo precisa de atualizador próprio.

# Head of a card on the administrator password page.
# SAFETY: needs a human review before it ships
welcome-admin-why = Por que ela pergunta

# Line in that card.
# SAFETY: needs a human review before it ships
welcome-admin-why-line = Instalar algo para todos ou mexer em um disco afeta todos os usuários. Por isso o computador pede uma senha antes.

# Head of a card on the administrator password page.
# SAFETY: needs a human review before it ships
welcome-admin-who = De quem é a senha

# Line in that card.
welcome-admin-who-line = A senha de um administrador, normalmente a usada para entrar.

# Head of a card on the administrator password page.
# SAFETY: needs a human review before it ships
welcome-admin-not = Quando ela não pergunta

# Line in that card.
welcome-admin-not-line = Desnecessária para aplicativos instalados para uma só pessoa e para arquivos pessoais.

# Head of a card on the snapshots page.
welcome-snap-taken = Feitos automaticamente

# Line in that card.
welcome-snap-taken-line = Em um sistema Btrfs, o Trindle faz um instantâneo antes e depois de cada mudança de programas.

# Head of a card on the snapshots page.
welcome-snap-boot = Se o sistema não iniciar

# Line in that card.
welcome-snap-boot-line = No menu de inicialização, escolha Trindle snapshots e depois um instantâneo.

# Head of a card on the custom words page.
welcome-words-change = Mudar uma palavra

# Line in that card.
welcome-words-change-line = Encontre qualquer palavra que o Trindle mostra e digite a substituta. Por exemplo, troque "Clique aqui para abrir o arquivo" por "Abrir, pronto".

# Head of a card on the custom words page.
# SAFETY: needs a human review before it ships
welcome-words-share = Compartilhar uma folha

# Line in that card.
welcome-words-share-line = Exporte as palavras para um arquivo, ou importe um de um amigo. O Trindle o verifica antes de usá-lo.

# Head of a card on the custom words page.
welcome-words-all = Todos os programas de uma vez

# Line in that card.
welcome-words-all-line = Todo o Trindle pega suas palavras de um só lugar, então uma mudança aparece em tudo.

# Line under the cards on the custom words page, saying where it is done.
welcome-words-where = Fica em Configurações, em Região e idioma. A Ajuda explica passo a passo.

# Name of the round button that opens that Settings page.
welcome-words-open = Abrir Região e idioma


# Sentence under the title of the open-the-ring page, when one click at the edge opens it.
welcome-sentence-ring-one = Empurre o ponteiro contra qualquer borda da tela e clique uma vez.

# Sentence under the title of the open-the-ring page, when the edge is set to a double click.
welcome-sentence-ring-two = Empurre o ponteiro contra qualquer borda da tela e clique duas vezes.
# Sentence under the title of the open-the-menu page. Shown when the desktop has the bar, in place of the two sentences above.
welcome-sentence-ring-bar = Clique no botão do menu, na ponta esquerda da barra.

# Sentence under the title of the crash reports page.
welcome-sentence-reports-plain = Os relatórios são anônimos, e cada um ajuda a corrigir o problema.

# Title of the page about the half circles at the top of the screen that show what is in use.
welcome-page-marks = As marcas no alto

# Sentence under that title.
welcome-sentence-marks = Um semicírculo no alto significa que um programa está usando algo privado.

# Under each answer on the first page: how many pages that answer shows.
welcome-level-pages =
    { $n ->
        [one] Uma página
       *[other] { $n } páginas
    }

# Under the answer for someone who has used Trindle.
welcome-level-closes = Fecha o tour

# First point on the ring page, marked on the picture: the apps round the outside.
welcome-hello-apps = Aplicativos

# Line under it.
welcome-hello-apps-line = Eles ficam em volta. Clique com o botão direito em um para mantê-lo ali.
# Shown when the desktop has the bar, in place of the line above: the apps are in the menu, and keeping one puts it on the bar.
welcome-hello-apps-line-bar = Eles ficam no menu. Clique com o botão direito em um para mantê-lo na barra.

# Second point: the round buttons in the middle.
welcome-hello-switches = Interruptores rápidos

# Line under it.
welcome-hello-switches-line = Som, Wi-Fi, Bluetooth e mais. Cada um leva um clique.
# Second point on the first page, marked on the picture. Shown when the desktop has the bar, in place of the head of the quick switches: the sliders and switches in the menu's left column.
welcome-hello-switches-bar = Controles deslizantes e interruptores
# Line under it. Shown when the desktop has the bar, in place of the line above.
welcome-hello-switches-line-bar = Controles deslizantes para o som e o brilho, interruptores para o microfone, Bluetooth e Wi-Fi.

# Third point: the clock.
welcome-hello-time = A hora e a data

# Line under it.
welcome-hello-time-line = Fica sempre no meio.
# Shown when the desktop has the bar, in place of the line above.
welcome-hello-time-line-bar = Fica na ponta direita da barra.

# Fourth point: the button at the bottom of the middle that lists every app.
welcome-hello-all = Todos os aplicativos

# Line under it.
welcome-hello-all-line = O botão de baixo mostra todos eles.
# Shown when the desktop has the bar, in place of the line above.
welcome-hello-all-line-bar = O botão do menu, na ponta esquerda da barra, mostra todos eles.

# First point on the open-the-ring page.
welcome-ring-edge = Empurre contra uma borda

# Line under it.
welcome-ring-edge-line = Qualquer borda serve, mesmo com uma janela ocupando a tela toda.

# Second point, when one click opens the ring.
welcome-ring-click-one = Clique uma vez

# Second point, when the edge is set to a double click.
welcome-ring-click-two = Clique duas vezes

# Line under either.
welcome-ring-click-line = O anel abre no meio da tela.
# Second point on the open-the-menu page. Shown when the desktop has the bar, in place of the points about the edge and the clicks.
welcome-ring-menu-bar = Clique no botão do menu
# Line under it.
welcome-ring-menu-line-bar = Fica na ponta esquerda da barra.

# Fourth point.
welcome-ring-super = Ou pressione a tecla Super

# Line under it.
welcome-ring-super-line = Muitas vezes ela tem o logotipo do Windows.

# Last point.
welcome-ring-close = Feche-o

# Line under it.
welcome-ring-close-line = Clique em qualquer lugar fora dele, ou pressione Esc.
# First point on the open-the-ring page, beside a small picture of the ring with letters typed. All apps is the ring's button, as the desktop names it.
welcome-ring-type = O anel guarda os favoritos. Digite para achar qualquer aplicativo ou abra Todos os aplicativos.
# First point on the open-the-menu page, beside a small picture of the menu with letters typed. Shown when the desktop has the bar.
welcome-ring-type-bar = Digite para achar um aplicativo
# Line under it.
welcome-ring-type-line-bar = O menu se reduz aos aplicativos que combinam. Enter abre o primeiro.

# Point on the files page, marked on the Trash.
welcome-files-trash = A Lixeira

# Line under it.
welcome-files-trash-line = Um arquivo excluído fica ali até a lixeira ser esvaziada.

# Point on the software page, marked on the search box in the picture of Apps.
welcome-software-search = Procure qualquer aplicativo

# Line under it.
welcome-software-search-line = Digite um nome, ou navegue por tipo à esquerda.

# Point on the software page, marked on an app's install button.
welcome-software-install = Um clique instala

# Line under it.
welcome-software-install-line = Instala-se só para uma pessoa, sem senha.

# Fourth point on the administrator password page.
welcome-admin-care = Só para o que foi iniciado

# Line under it.
welcome-admin-care-line = Digite-a só para uma mudança pedida pessoalmente, nunca porque um site ou mensagem manda.

# Head of the made-up password window in the picture on that page.
welcome-admin-sample-title = Senha do administrador

# What the made-up password window asks.
welcome-admin-sample-message = É necessária autenticação para instalar um programa para todos os usuários do computador.

# The line under it in the made-up window.
welcome-admin-sample-note = Digite a senha para permitir.

# The main button of the made-up window.
welcome-admin-sample-allow = Permitir

# First point on the crash reports page.
welcome-reports-anon = Anônimo

# Line under it.
welcome-reports-anon-line = Um relatório nunca contém nome, endereço de e-mail nem o nome do computador.

# Second point.
welcome-reports-private = Nada privado

# Line under it.
welcome-reports-private-line = Nada de arquivos, senhas ou nomes de Wi-Fi. Nomes de pastas, outros nomes e endereços de e-mail são apagados.

# Point on the marks page, marked on the top edge of the picture.
welcome-marks-where = Meio do alto da tela

# Line under it.
welcome-marks-where-line = Ela fica sobre todas as janelas enquanto um programa usa algo privado.

# Head of the key of colours on the marks page.
welcome-marks-key = O que cada cor significa

# Point on the snapshots page, marked on the list.
welcome-snap-back = Volte com um clique

# Line under it.
welcome-snap-back-line = Põe o sistema de volta como estava naquele momento.

# Point on the snapshots page, marked on the camera button.
welcome-snap-take = Faça um agora

# Line under it.
welcome-snap-take-line = Pode ser feito a qualquer hora, antes de tentar algo novo.

# Head of the column of the made-up word sheet that holds what Trindle says.
welcome-words-sheet-said = O Trindle diz

# Head of the column that holds the person's own words.
welcome-words-sheet-yours = Palavras personalizadas

# Made-up own words in the sheet, in place of "Start using Trindle".
welcome-words-sheet-start = Começar

# Made-up own words in the sheet, in place of "Install the chosen apps".
welcome-words-sheet-install = Pegar todos

# Made-up own words in the sheet, in place of "Close".
welcome-words-sheet-close = Concluir

# What the screen reader says for the screenshot of the ring.
welcome-picture-ring-shot = O anel aberto. Os aplicativos ficam em volta, os interruptores rápidos e a hora ficam no meio, e o botão de todos os aplicativos fica embaixo. Números marcam cada parte.
# Shown when the desktop has the bar, in place of the message above.
welcome-picture-ring-shot-bar = A barra ao longo da parte de baixo da tela, com o menu aberto. Os aplicativos preenchem o menu, os controles deslizantes e interruptores ficam na coluna da esquerda, o botão do menu fica na ponta esquerda da barra e a hora na ponta direita. Números marcam cada parte.

# What the screen reader says for the moving picture of opening the ring.
welcome-picture-ring-open = Uma tela. O ponteiro vai até a borda de cima e clica, e o anel abre no meio. Depois a tecla Super é pressionada, e o anel abre de novo.
# Shown when the desktop has the bar, in place of the message above.
welcome-picture-ring-open-bar = Uma tela com a barra na parte de baixo e o menu aberto. O ponteiro está no botão do menu, na ponta esquerda. Abaixo da tela fica a tecla Super, que também abre o menu.

# What the screen reader says for the screenshot of Folders.
welcome-picture-folders = O Folders mostrando a pasta pessoal, com Documentos, Downloads, Música e Imagens dentro. Números marcam cada parte.

# What the screen reader says for the screenshot of Apps.
welcome-picture-apps = Aplicativos, aberto em Descobrir. Há uma caixa de busca e uma lista de aplicativos populares, cada um com um botão de instalar. Números marcam cada parte.

# What the screen reader says for the screenshot of the Plugins page in Apps.
welcome-picture-plugins-shot = Aplicativos, aberto em Plugins. Cada plugin mostra o que pede e tem um botão de instalar.

# What the screen reader says for the screenshot of the report window.
welcome-picture-report = A janela Relatar um problema ou enviar feedback. Ela tem uma caixa para descrever o problema e uma linha dizendo o que o relatório contém.

# What the screen reader says for the screenshot of Settings, Snapshots.
welcome-picture-snapshots = Configurações, Instantâneos. Mostra uma lista de instantâneos, cada um com um botão para voltar a ele, e um botão para fazer um novo. Números marcam cada parte.

# What the screen reader says for the picture of the password window.
welcome-picture-admin = A janela da senha do administrador sobre uma tela escurecida. Ela pede a senha para instalar um programa para todos.

# What the screen reader says for the picture of the marks at the top of the screen.
welcome-picture-marks = O alto de uma tela com três semicírculos pendurados no meio da borda de cima, cada um com sua cor.

# What the screen reader says for the picture of a word sheet.
welcome-picture-sheet = Uma folha de palavras. As palavras do Trindle ficam à esquerda, e as palavras de alguém ficam à direita.

# First point on the plugins page.
welcome-plugins-in-apps = Em Aplicativos, em Plugins

# Line under it.
welcome-plugins-in-apps-line = Cada plugin é testado antes de ser listado, e um clique o instala.

# Second point on the plugins page.
welcome-plugins-allowed = Só o que é permitido

# Line under it.
welcome-plugins-allowed-line = Cada plugin diz do que precisa e roda em uma caixa própria.

# Head of the list of plugins on offer now, read from the catalogue.
welcome-plugins-now = Disponíveis agora

# Above the list of what an answer on the first page adds, for someone new to Linux.
welcome-level-adds = Acrescenta o básico:

# Above the list for someone who has used Linux.
welcome-level-shows = Mostra as partes do Trindle:

# In the card for someone who has used Trindle: where the tour is found again.
welcome-level-again = Boas-vindas abre de novo em Todos os aplicativos.
welcome-beta-heading = Trindle beta
welcome-beta-line = Seu feedback é muito bem-vindo.
welcome-beta-send = Relatar um problema ou enviar feedback

# What the screen reader says for the picture on the Good to know card about boxes.
welcome-picture-know-boxes = Aplicativos, Permissões. Interruptores que avisam quando um programa usa a rede ou abre arquivos.

# What the screen reader says for the picture on the Good to know card about updates.
welcome-picture-know-updates = Aplicativos, Atualizações. O interruptor de atualizações de segurança está ligado, em todos os dias.

# What the screen reader says for the picture on the Good to know card about the ring.
welcome-picture-know-ring = O meio do anel. Botões redondos de Configurações, Aplicativos e mais ficam acima da hora.
# Shown when the desktop has the bar, in place of the message above.
welcome-picture-know-ring-bar = A ponta esquerda da barra. Configurações e Aplicativos estão na lista que o botão Ferramentas abre.

# What the screen reader says for the picture on the Good to know card about Help.
welcome-picture-know-help = A lista em Configurações, com Ajuda no final.

# Title of the firewall page.
welcome-page-firewall = Firewall

# The one sentence under the firewall page's title.
welcome-sentence-firewall = Escolha se outros computadores podem se conectar.

# Heading of the first point on the firewall page.
welcome-firewall-on = Bloqueia conexões de entrada

# Line under it.
welcome-firewall-on-line = Outros dispositivos na rede não alcançam o computador, a menos que ele os tenha contatado antes. Navegar, atualizações e impressoras continuam funcionando.

# Heading of the second point on the firewall page.
welcome-firewall-ports = As portas ficam fechadas

# Line under it.
welcome-firewall-ports-line = Se outras pessoas se conectam a um programa do computador, como um servidor de jogo, a porta dele precisa ser aberta em Configurações, em Firewall e bloqueio.

# The question on the firewall page.
welcome-firewall-question = Ligar o firewall?

# Answer: switch the firewall on.
welcome-firewall-yes = Ligar

# Answer: leave the firewall off.
welcome-firewall-no = Deixar desligado

# Tooltip of the two answers.
welcome-firewall-choice = O firewall

# Small note under the answers.
welcome-firewall-settings = Pode ser mudado depois em Configurações, em Firewall e bloqueio.

# Red words when the firewall could not be switched and no reason was given.
welcome-firewall-not-changed = O Trindle não conseguiu alterar o firewall.

# What the firewall page's picture shows, for the screen reader.
welcome-picture-firewall = Configurações, Firewall e bloqueio. Mostra o interruptor do firewall e uma porta aberta.



# Title of the closing step shown when the computer has no internet connection.
welcome-connect-title = Conectar à internet

# The one line under that title.
welcome-connect-line = Uma conexão é necessária para atualizações e novos aplicativos.

# Small button of that step that opens the network settings.
welcome-connect-choose = Configurações de rede

# Main button of that step, that ends the tour without a connection.
welcome-connect-skip = Pular

# Shown on that step while the Wi-Fi networks nearby are being found.
welcome-wifi-looking = Procurando redes

# Shown on that step when the computer has no Wi-Fi.
welcome-wifi-none = O computador não tem Wi-Fi.

# Shown on that step when Wi-Fi is switched off.
welcome-wifi-off = O Wi-Fi está desligado.

# Button that switches Wi-Fi on.
welcome-wifi-turn-on = Ligar o Wi-Fi

# Line at the bottom of that step.
welcome-wifi-cable = Um cabo de rede também funciona.

# Button beside a Wi-Fi network that joins it. $name is the network's name.
welcome-wifi-connect = Conectar a { $name }

# Beside the spinner on a network while it is being joined.
welcome-wifi-joining = Conectando

# Beside the network the computer is joined to.
welcome-wifi-connected = Conectado

# The box for a Wi-Fi network's password.
welcome-wifi-password = Senha

# Buttons beside the password box.
welcome-wifi-join = Entrar

welcome-wifi-cancel = Cancelar

# Shown in red under the password box when the password was wrong.
welcome-wifi-wrong-password = Senha incorreta.

# Shown in red when a network could not be joined. $name is the network's name.
welcome-wifi-failed = Não foi possível conectar a { $name }.

welcome-page-style = Anel ou barra
welcome-sentence-style = Escolha um; Configurações pode mudar depois.
welcome-style-ring = Anel
welcome-style-ring-line = Aplicativos em um círculo, no meio da tela.
welcome-style-bar = Barra
welcome-style-bar-line = Aplicativos em uma barra na parte de baixo da tela.
welcome-connect-button = Conectar
welcome-offline-title = Sem conexão
welcome-offline-line = Para instalar aplicativos, conecte-se à internet.
welcome-app-image-viewer = Visualizador de imagens
welcome-app-document-viewer = Visualizador de documentos
welcome-app-video-player = Reprodutor de vídeo
welcome-wifi-failed-timed-out = { $name }: Tempo esgotado.
welcome-wifi-failed-refused = { $name }: Recusado pelo roteador.
welcome-wifi-failed-weak = { $name }: Sinal muito fraco.
# At the foot of an apps page once Firefox, which is installed, has been unticked.
welcome-browser-goes = O Firefox será removido.
# The main button when taking Firefox off is all there is to do.
welcome-browser-remove = Remover o Firefox
# In red at the foot when Firefox did not come off. $why is the reason, in Flatpak's words.
welcome-browser-kept = O Trindle não conseguiu remover o Firefox. { $why }
# Name in the list of what starts at login, there only while Firefox still has to be installed.
welcome-browser-login = Instalar o Firefox
