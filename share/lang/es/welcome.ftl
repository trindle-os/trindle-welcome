
# machine translated (Spanish), not yet reviewed by a person.

# Name of the welcome window, and the title of its first page.
welcome-title = Te damos la bienvenida a Trindle

# Title of the second page, about opening the ring.
welcome-page-ring = Abre el anillo
# Shown when the desktop has the bar, in place of the title above: the page about opening the menu.
welcome-page-ring-bar = Abre el menú

# Title of the third page, where the first apps are picked.
welcome-page-apps = Elegir aplicaciones

# Title of the fourth page, where more apps are picked.
welcome-page-more-apps = Más para elegir

# Title of the fifth page, about plugins.
welcome-page-plugins = Los complementos añaden más

# Title of the sixth page, about crash reports.
welcome-page-reports = Ayuda a mejorar Trindle

# Title of the last page, with a few things worth knowing.
welcome-page-know = Información útil

# Sentence under the title of the first page.
welcome-sentence-hello = Todo lo necesario está en un círculo, el anillo.
# Shown when the desktop has the bar, in place of the sentence above.
welcome-sentence-hello-bar = Todo lo necesario está en la barra o en su menú.

# Sentence under the title of the third page.
welcome-sentence-apps = Las aplicaciones de esta página son Flatpak de Flathub.

# Sentence under the title of the fourth page.
welcome-sentence-more-apps = Las aplicaciones de esta página son Flatpak de Flathub.

# Sentence under the title of the fifth page.
welcome-sentence-plugins = Los complementos son extras de Aplicaciones y solo pueden hacer lo que se permita.

# Sentence under the title of the last page.
welcome-sentence-know = Algunas cosas que hacen distinto a Trindle.

# Top right of every page: where the person is in the tour.
welcome-step = Paso { $n } de { $total }

# Read out by the screen reader when a page opens: its title, where it is in the tour, then its sentence.
welcome-page-spoken = { $title }. Paso { $n } de { $total }. { $sentence }

# Note written in the file that marks the tour as seen (welcome-done in the settings folder).
welcome-done-file-note = La guía de Bienvenida ya se ha visto y se abre desde Todas las aplicaciones. Borrar este archivo para verla otra vez en el próximo inicio de sesión.

# Name of the round button at the foot that closes the tour.
welcome-close = Cerrar

# Name of the round button at the foot that goes to the page before.
welcome-back = Atrás

# Name of the main button at the foot of most pages, that goes to the next page.
welcome-next = Siguiente

# Name of the main button at the foot of the apps page once some are picked.
welcome-install = Instalar las aplicaciones elegidas

# Name of the main button at the foot of the last page, that ends the tour.
welcome-start = Empezar a usar Trindle

# Foot of the apps pages while the computer is offline.
welcome-offline = Conéctate a internet para instalar aplicaciones.

# Name of the round button at the foot that installs the failed apps again.
welcome-retry = Reintentar

# Foot while apps are going in: their names.
welcome-installing = Instalando { $names }.

# Foot while apps are going in: their names, then how long is left.
welcome-installing-left = Instalando { $names }, { $left }.

# Foot after apps went in: they are in the ring now.
welcome-installed =
    { $n ->
        [one] { $names } ya está en el anillo.
       *[other] { $names } ya están en el anillo.
    }
# Foot after apps went in: they are in the menu now. Shown when the desktop has the bar, in place of the message above.
welcome-installed-bar =
    { $n ->
        [one] { $names } ya está en el menú.
       *[other] { $names } ya están en el menú.
    }

# Red line at the foot when the apps could not be installed, with what Flatpak said.
welcome-failed = Trindle no pudo instalar las aplicaciones. { $why }

# Said when Flatpak gave no reason for the apps not going in.
welcome-flatpak-refused = Flatpak no las instaló.

# Foot of the apps pages: the apps picked so far.
welcome-chosen = Elegidas: { $names }.

# Names of apps when there are more than three: the first two, then how many others.
welcome-named-more = { $first }, { $second } y { $more } más

# Head of a card of apps: web browsers.
welcome-kind-browser = Navegador web

# Head of a card of apps: email programs.
welcome-kind-email = Correo

# Head of a card of apps: chat programs.
welcome-kind-chat = Chat

# Head of a card of apps: office programs.
welcome-kind-office = Ofimática

# Head of a card of apps: music and video players.
welcome-kind-media = Música y vídeo

# Head of a card of apps: pictures and drawing.
welcome-kind-pictures = Imágenes y dibujo

# Head of a card of apps: notes and passwords.
welcome-kind-notes = Notas y contraseñas

# Head of a card of apps: PDF readers and games.
welcome-kind-pdf = PDF y juegos

# Shown in a card of apps when none of them is on Flathub.
welcome-kind-empty = Ninguna está en Flathub por ahora.

# Beside an app that has been installed.
welcome-app-installed = Instalada

welcome-flatpak-off = Flatpak está desactivado
welcome-flatpak-needed = Las aplicaciones de esta página necesitan Flatpak.
welcome-flatpak-switch = Flatpak
welcome-flatpak-not-on = Flatpak no se ha activado.
# Beside an app that is going in now.
welcome-app-installing = Instalando

# Name of the round button on an app's row that picks it, once picked.
welcome-app-picked = { $name }, elegida

# Name of the round button on an app's row that picks it.
welcome-app-pick = Elegir { $name }

# Head of the card that lists the plugins on offer.
welcome-plugins-card = Los complementos

# Name of the button that opens Apps at its Plugins page.
welcome-plugins-open = Abrir los complementos en Aplicaciones

# Said in the plugins card while there are none to show.
welcome-plugins-none = Los complementos disponibles están en Aplicaciones.

# The one question about crash reports.
welcome-reports-question = ¿Enviar un informe cuando se produzca un problema, para ayudar a corregir Trindle? El informe se muestra siempre antes.

# Second note under the question about crash reports.
welcome-reports-settings = Se puede cambiar en Ajustes, en Informes de problemas.

# The answer that turns crash reports off.
# SAFETY: needs a human review before it ships
welcome-reports-no = No

# The answer that turns crash reports on.
# SAFETY: needs a human review before it ships
welcome-reports-yes = Sí, revisar antes

# Name the screen reader gives to the choice between the two answers.
welcome-reports-choice = Enviar un informe cuando se produzca un problema

# Head of a card on the last page.
welcome-know-boxes = Las aplicaciones se ejecutan en sus propias cajas

# Line in that card.
welcome-know-boxes-line = Permisos, en Aplicaciones, muestra lo que puede usar cada aplicación.

# Head of a card on the last page.
welcome-know-updates = Las actualizaciones de seguridad se instalan solas

# Line in that card.
welcome-know-updates-line = Se instalan cada día sin preguntar. Las demás actualizaciones esperan a ser instaladas.

# Head of a card on the last page.
welcome-know-ring = Ajustes y Aplicaciones están en el anillo
# Head of a card on the last page. Shown when the desktop has the bar, in place of the head above.
welcome-know-ring-bar = Ajustes y Aplicaciones están en la barra

# Line in that card.
welcome-know-ring-line = Están en el centro del anillo, encima de la hora.
# Line in that card. Shown when the desktop has the bar, in place of the line above.
welcome-know-ring-line-bar = Están en la lista Herramientas, en el extremo izquierdo.

# Head of a card on the last page.
welcome-know-help = La ayuda está en Ajustes

# Line in that card.
welcome-know-help-line = La guía se abre otra vez desde Todas las aplicaciones, donde se llama Bienvenida.


# Title of the first page, which asks how much the person knows.
welcome-page-level = Nivel de experiencia

# Sentence under that title.
welcome-sentence-level = Elegir la opción más parecida, y la guía omite lo que ya se sabe.

# Name of the answer for someone who has not used Linux.
welcome-level-new = Nuevo en Linux

# Line in that answer's card.
welcome-level-new-line = Todas las páginas, incluido cómo funciona cualquier escritorio Linux.

# Name of the answer for someone who has used Linux.
welcome-level-linux = He usado Linux

# Line in that answer's card.
welcome-level-linux-line = Solo lo que es especial de Trindle. Se omiten los conceptos básicos de Linux.

# Name of the answer for someone who has used Trindle.
welcome-level-trindle = He usado Trindle

# Line in that answer's card.
welcome-level-trindle-line = Cierra la visita ahora y no vuelve a mostrarla.

# Title of the page about files and folders.
welcome-page-files = Archivos

# Sentence under that title.
welcome-sentence-files = Todos los archivos están en la carpeta personal.

# Title of the page about getting software.
welcome-page-software = Conseguir programas

# Sentence under that title.
welcome-sentence-software = Las aplicaciones se consiguen en Aplicaciones, no con instaladores descargados de la web.

# Title of the page about the administrator password.
# SAFETY: needs a human review before it ships
welcome-page-admin = La contraseña de administrador

# Sentence under that title.
welcome-sentence-admin = Antes de un cambio que afecte a todo el equipo, se pide una contraseña.

# Title of the page about snapshots.
welcome-page-snapshots = Instantáneas

# Sentence under that title.
welcome-sentence-snapshots = Trindle guarda copias del sistema, así que una actualización se puede deshacer.

# Title of the page about the person's own words.
welcome-page-words = Palabras propias

# Sentence under that title.
welcome-sentence-words = Se puede cambiar cualquier palabra que muestre Trindle o añadir otro idioma.

# Head of a card on the files page.
welcome-files-home = Una carpeta personal

# Line in that card.
welcome-files-home-line = Documentos, Descargas e Imágenes están dentro. Folders se abre ahí.

# Head of a card on the files page.
welcome-files-drives = Sin letras de unidad

# Line in that card.
welcome-files-drives-line = Una memoria USB u otro disco aparece en Folders al conectarlo.

# Head of a card on the files page.
welcome-files-hidden = Archivos ocultos

# Line in that card.
welcome-files-hidden-line = Los archivos y carpetas cuyo nombre empieza por un punto, como .config, están ocultos. Guardan los ajustes de una aplicación.

# Head of a card on the software page.
welcome-software-exe = Sin instaladores

# Line in that card.
welcome-software-exe-line = Los instaladores de Windows, que acaban en .exe, no se ejecutan aquí. Busca la aplicación en Aplicaciones.

# Head of a card on the software page.
welcome-software-updates = Actualizaciones en un solo lugar

# Line in that card.
welcome-software-updates-line = Aplicaciones y Ajustes lo mantienen todo al día, así que ninguna aplicación necesita su propio actualizador.

# Head of a card on the administrator password page.
# SAFETY: needs a human review before it ships
welcome-admin-why = Por qué la pide

# Line in that card.
# SAFETY: needs a human review before it ships
welcome-admin-why-line = Instalar algo para todos o cambiar un disco afecta a todos los usuarios. Por eso el equipo pide primero una contraseña.

# Head of a card on the administrator password page.
# SAFETY: needs a human review before it ships
welcome-admin-who = De quién es la contraseña

# Line in that card.
welcome-admin-who-line = La contraseña de un administrador, normalmente la que se usa para iniciar sesión.

# Head of a card on the administrator password page.
# SAFETY: needs a human review before it ships
welcome-admin-not = Cuándo no la pide

# Line in that card.
welcome-admin-not-line = No hace falta para las aplicaciones instaladas para una sola persona ni para los archivos personales.

# Head of a card on the snapshots page.
welcome-snap-taken = Hechas automáticamente

# Line in that card.
welcome-snap-taken-line = En un sistema Btrfs, Trindle hace una instantánea antes y otra después de cada cambio de programas.

# Head of a card on the snapshots page.
welcome-snap-boot = Si no arranca

# Line in that card.
welcome-snap-boot-line = En el menú de arranque, elige Trindle snapshots y luego una instantánea.

# Head of a card on the custom words page.
welcome-words-change = Cambiar una palabra

# Line in that card.
welcome-words-change-line = Buscar cualquier palabra que muestre Trindle y escribir otra en su lugar. Por ejemplo, sustituir «Haz clic aquí para abrir el archivo» por «Ábrelo, brew».

# Head of a card on the custom words page.
welcome-words-share = Compartir una hoja

# Line in that card.
welcome-words-share-line = Exportar las palabras a un archivo, o importar uno enviado por un amigo. Trindle lo comprueba antes de usarlo.

# Head of a card on the custom words page.
welcome-words-all = Todos los programas a la vez

# Line in that card.
welcome-words-all-line = Todo Trindle toma sus palabras de un solo lugar, así que un cambio se ve en todas partes.

# Line under the cards on the custom words page, saying where it is done.
welcome-words-where = Está en Ajustes, en Región e idioma. La Ayuda lo explica paso a paso.

# Name of the round button that opens that Settings page.
welcome-words-open = Abrir Región e idioma


# Sentence under the title of the open-the-ring page, when one click at the edge opens it.
welcome-sentence-ring-one = Empuja el puntero contra cualquier borde de la pantalla y haz clic una vez.

# Sentence under the title of the open-the-ring page, when the edge is set to a double click.
welcome-sentence-ring-two = Empuja el puntero contra cualquier borde de la pantalla y haz doble clic.
# Sentence under the title of the open-the-menu page. Shown when the desktop has the bar, in place of the two sentences above.
welcome-sentence-ring-bar = Haz clic en el botón del menú, en el extremo izquierdo de la barra.

# Sentence under the title of the crash reports page.
welcome-sentence-reports-plain = Los informes son anónimos, y cada uno ayuda a corregir el problema.

# Title of the page about the half circles at the top of the screen that show what is in use.
welcome-page-marks = Las marcas de arriba

# Sentence under that title.
welcome-sentence-marks = Un semicírculo arriba significa que un programa está usando algo privado.

# Under each answer on the first page: how many pages that answer shows.
welcome-level-pages =
    { $n ->
        [one] Una página
       *[other] { $n } páginas
    }

# Under the answer for someone who has used Trindle.
welcome-level-closes = Cierra la visita

# First point on the ring page, marked on the picture: the apps round the outside.
welcome-hello-apps = Aplicaciones

# Line under it.
welcome-hello-apps-line = Están por fuera. Haz clic derecho en una para dejarla ahí.
# Shown when the desktop has the bar, in place of the line above: the apps are in the menu, and keeping one puts it on the bar.
welcome-hello-apps-line-bar = Están en el menú. Haz clic derecho en una para dejarla en la barra.

# Second point: the round buttons in the middle.
welcome-hello-switches = Interruptores rápidos

# Line under it.
welcome-hello-switches-line = Sonido, Wi-Fi, Bluetooth y más. Cada uno con un solo clic.
# Second point on the first page, marked on the picture. Shown when the desktop has the bar, in place of the head of the quick switches: the sliders and switches in the menu's left column.
welcome-hello-switches-bar = Controles deslizantes e interruptores
# Line under it. Shown when the desktop has the bar, in place of the line above.
welcome-hello-switches-line-bar = Controles deslizantes para el sonido y el brillo, interruptores para el micrófono, Bluetooth y Wi-Fi.

# Third point: the clock.
welcome-hello-time = La hora y la fecha

# Line under it.
welcome-hello-time-line = Siempre está en el centro.
# Shown when the desktop has the bar, in place of the line above.
welcome-hello-time-line-bar = Está en el extremo derecho de la barra.

# Fourth point: the button at the bottom of the middle that lists every app.
welcome-hello-all = Todas las aplicaciones

# Line under it.
welcome-hello-all-line = El botón de abajo las muestra todas.
# Shown when the desktop has the bar, in place of the line above.
welcome-hello-all-line-bar = El botón del menú, en el extremo izquierdo de la barra, las muestra todas.

# First point on the open-the-ring page.
welcome-ring-edge = Empuja contra un borde

# Line under it.
welcome-ring-edge-line = Vale cualquier borde, incluso con una ventana que llene la pantalla.

# Second point, when one click opens the ring.
welcome-ring-click-one = Haz clic una vez

# Second point, when the edge is set to a double click.
welcome-ring-click-two = Haz doble clic

# Line under either.
welcome-ring-click-line = El anillo se abre en el centro de la pantalla.
# Second point on the open-the-menu page. Shown when the desktop has the bar, in place of the points about the edge and the clicks.
welcome-ring-menu-bar = Haz clic en el botón del menú
# Line under it.
welcome-ring-menu-line-bar = Está en el extremo izquierdo de la barra.

# Fourth point.
welcome-ring-super = O pulsa la tecla Super

# Line under it.
welcome-ring-super-line = A menudo lleva el logotipo de Windows.

# Last point.
welcome-ring-close = Ciérralo

# Line under it.
welcome-ring-close-line = Haz clic en cualquier sitio fuera de él, o pulsa Escape.
# First point on the open-the-ring page, beside a small picture of the ring with letters typed. All apps is the ring's button, as the desktop names it.
welcome-ring-type = El anillo guarda los favoritos. Escribe para encontrar cualquier aplicación o abre Todas las aplicaciones.
# First point on the open-the-menu page, beside a small picture of the menu with letters typed. Shown when the desktop has the bar.
welcome-ring-type-bar = Escribe para encontrar una aplicación
# Line under it.
welcome-ring-type-line-bar = El menú se reduce a las aplicaciones que coinciden. Intro abre la primera.

# Point on the files page, marked on the Trash.
welcome-files-trash = La Papelera

# Line under it.
welcome-files-trash-line = Un archivo eliminado se conserva ahí hasta que se vacíe la papelera.

# Point on the software page, marked on the search box in the picture of Apps.
welcome-software-search = Busca cualquier aplicación

# Line under it.
welcome-software-search-line = Escribe un nombre, o explora por tipo a la izquierda.

# Point on the software page, marked on an app's install button.
welcome-software-install = Un clic la instala

# Line under it.
welcome-software-install-line = Se instala solo para una persona, sin contraseña.

# Fourth point on the administrator password page.
welcome-admin-care = Solo para lo iniciado

# Line under it.
welcome-admin-care-line = Escribirla solo para un cambio pedido en persona, nunca porque una web o un mensaje lo diga.

# Head of the made-up password window in the picture on that page.
welcome-admin-sample-title = Contraseña de administrador

# What the made-up password window asks.
welcome-admin-sample-message = Se requiere autenticación para instalar un programa para todos los usuarios del equipo.

# The line under it in the made-up window.
welcome-admin-sample-note = Escribir la contraseña para permitirlo.

# The main button of the made-up window.
welcome-admin-sample-allow = Permitir

# First point on the crash reports page.
welcome-reports-anon = Anónimo

# Line under it.
welcome-reports-anon-line = Un informe nunca contiene un nombre, una dirección de correo ni el nombre del ordenador.

# Second point.
welcome-reports-private = Nada privado

# Line under it.
welcome-reports-private-line = Sin archivos, contraseñas ni nombres de Wi-Fi. Los nombres de carpetas, otros nombres y las direcciones de correo se borran.

# Point on the marks page, marked on the top edge of the picture.
welcome-marks-where = Arriba, en el centro de la pantalla

# Line under it.
welcome-marks-where-line = Se queda encima de todas las ventanas mientras un programa usa algo privado.

# Head of the key of colours on the marks page.
welcome-marks-key = Qué significa cada color

# Point on the snapshots page, marked on the list.
welcome-snap-back = Vuelve atrás con un clic

# Line under it.
welcome-snap-back-line = Deja el sistema como estaba en ese momento.

# Point on the snapshots page, marked on the camera button.
welcome-snap-take = Hacer una ahora

# Line under it.
welcome-snap-take-line = Hacerlo cuando se quiera, antes de probar algo nuevo.

# Head of the column of the made-up word sheet that holds what Trindle says.
welcome-words-sheet-said = Trindle dice

# Head of the column that holds the person's own words.
welcome-words-sheet-yours = Palabras propias

# Made-up own words in the sheet, in place of "Start using Trindle".
welcome-words-sheet-start = Empezar

# Made-up own words in the sheet, in place of "Install the chosen apps".
welcome-words-sheet-install = Consíguelas todas

# Made-up own words in the sheet, in place of "Close".
welcome-words-sheet-close = Finalizar

# What the screen reader says for the screenshot of the ring.
welcome-picture-ring-shot = El anillo abierto. Las aplicaciones están por fuera, los interruptores rápidos y la hora en el centro, y el botón de todas las aplicaciones abajo. Unos números marcan cada parte.
# Shown when the desktop has the bar, in place of the message above.
welcome-picture-ring-shot-bar = La barra de la pantalla, con su menú abierto. Las aplicaciones llenan el menú, los controles deslizantes e interruptores están en su columna izquierda, el botón del menú está en el extremo izquierdo de la barra y la hora en el extremo derecho. Unos números marcan cada parte.

# What the screen reader says for the moving picture of opening the ring.
welcome-picture-ring-open = Una pantalla. El puntero va al borde superior y hace clic, y el anillo se abre en el centro. Luego se pulsa la tecla Super y el anillo se abre otra vez.
# Shown when the desktop has the bar, in place of the message above.
welcome-picture-ring-open-bar = Una pantalla con la barra en la parte inferior y su menú abierto. El puntero está sobre el botón del menú, en el extremo izquierdo. Debajo de la pantalla está la tecla Super, que también abre el menú.

# What the screen reader says for the screenshot of Folders.
welcome-picture-folders = Folders mostrando la carpeta personal, con Documentos, Descargas, Música e Imágenes dentro. Unos números marcan cada parte.

# What the screen reader says for the screenshot of Apps.
welcome-picture-apps = Aplicaciones, abierta en Descubrir. Hay un cuadro de búsqueda y una lista de aplicaciones populares, cada una con un botón de instalar. Unos números marcan cada parte.

# What the screen reader says for the screenshot of the Plugins page in Apps.
welcome-picture-plugins-shot = Aplicaciones, abierta en Complementos. Cada complemento muestra lo que pide y tiene un botón de instalar.

# What the screen reader says for the screenshot of the report window.
welcome-picture-report = La ventana Informar de un problema o enviar comentarios. Tiene un cuadro para describir el problema y una línea que indica qué incluye el informe.

# What the screen reader says for the screenshot of Settings, Snapshots.
welcome-picture-snapshots = Ajustes, Instantáneas. Muestra una lista de instantáneas, cada una con un botón para volver a ella, y un botón para hacer una nueva. Unos números marcan cada parte.

# What the screen reader says for the picture of the password window.
welcome-picture-admin = La ventana de la contraseña de administrador sobre una pantalla atenuada. Pide la contraseña para instalar un programa para todos los usuarios.

# What the screen reader says for the picture of the marks at the top of the screen.
welcome-picture-marks = La parte superior de una pantalla con tres semicírculos colgando del centro del borde superior, cada uno de su propio color.

# What the screen reader says for the picture of a word sheet.
welcome-picture-sheet = Una hoja de palabras. Las palabras de Trindle están a la izquierda y las palabras de cada persona a la derecha.

# First point on the plugins page.
welcome-plugins-in-apps = En Aplicaciones, en Complementos

# Line under it.
welcome-plugins-in-apps-line = Cada complemento se prueba antes de aparecer en la lista, y un clic lo instala.

# Second point on the plugins page.
welcome-plugins-allowed = Solo lo permitido

# Line under it.
welcome-plugins-allowed-line = Cada complemento dice lo que necesita y se ejecuta en su propia caja.

# Head of the list of plugins on offer now, read from the catalogue.
welcome-plugins-now = Disponibles ahora

# Above the list of what an answer on the first page adds, for someone new to Linux.
welcome-level-adds = Añade lo básico:

# Above the list for someone who has used Linux.
welcome-level-shows = Muestra las partes propias de Trindle:

# In the card for someone who has used Trindle: where the tour is found again.
welcome-level-again = Abrir Bienvenida otra vez desde Todas las aplicaciones.
welcome-beta-heading = Trindle beta
welcome-beta-line = Los comentarios son muy bienvenidos.
welcome-beta-send = Informar de un problema o enviar comentarios

# What the screen reader says for the picture on the Good to know card about boxes.
welcome-picture-know-boxes = Aplicaciones, Permisos. Interruptores que muestran cuándo un programa usa la red o abre archivos.

# What the screen reader says for the picture on the Good to know card about updates.
welcome-picture-know-updates = Aplicaciones, Actualizaciones: el interruptor de actualizaciones de seguridad, activado, cada día.

# What the screen reader says for the picture on the Good to know card about the ring.
welcome-picture-know-ring = El centro del anillo: botones redondos de Ajustes, Aplicaciones y más encima de la hora.
# Shown when the desktop has the bar, in place of the message above.
welcome-picture-know-ring-bar = El extremo izquierdo de la barra. Ajustes y Aplicaciones están en la lista que abre el botón Herramientas.

# What the screen reader says for the picture on the Good to know card about Help.
welcome-picture-know-help = La lista de Ajustes, con la Ayuda al final.

# Title of the firewall page.
welcome-page-firewall = Cortafuegos

# The one sentence under the firewall page's title.
welcome-sentence-firewall = Elegir si otros ordenadores pueden conectarse.

# Heading of the first point on the firewall page.
welcome-firewall-on = Bloquea las conexiones entrantes

# Line under it.
welcome-firewall-on-line = Otros dispositivos de la red no pueden llegar al ordenador salvo que este los haya contactado antes. Navegar, actualizar e imprimir siguen funcionando.

# Heading of the second point on the firewall page.
welcome-firewall-ports = Los puertos están cerrados

# Line under it.
welcome-firewall-ports-line = Si otras personas se conectan a un programa del ordenador, como un servidor de juegos, su puerto debe abrirse en Ajustes, en Cortafuegos y bloqueo.

# The question on the firewall page.
welcome-firewall-question = ¿Activar el cortafuegos?

# Answer: switch the firewall on.
welcome-firewall-yes = Activarlo

# Answer: leave the firewall off.
welcome-firewall-no = Dejarlo desactivado

# Tooltip of the two answers.
welcome-firewall-choice = El cortafuegos

# Small note under the answers.
welcome-firewall-settings = Se puede cambiar más tarde en Ajustes, en Cortafuegos y bloqueo.

# Red words when the firewall could not be switched and no reason was given.
welcome-firewall-not-changed = No se cambió.

# What the firewall page's picture shows, for the screen reader.
welcome-picture-firewall = Ajustes, Cortafuegos y bloqueo: el interruptor del cortafuegos y un puerto abierto.



# Title of the closing step shown when the computer has no internet connection.
welcome-connect-title = Conectarse a internet

# The one line under that title.
welcome-connect-line = Hace falta conexión para las actualizaciones y las aplicaciones nuevas.

# Small button of that step that opens the network settings.
welcome-connect-choose = Ajustes de red

# Main button of that step, that ends the tour without a connection.
welcome-connect-skip = Omitir

# Shown on that step while the Wi-Fi networks nearby are being found.
welcome-wifi-looking = Buscando redes

# Shown on that step when the computer has no Wi-Fi.
welcome-wifi-none = El ordenador no tiene Wi-Fi.

# Shown on that step when Wi-Fi is switched off.
welcome-wifi-off = El Wi-Fi está apagado.

# Button that switches Wi-Fi on.
welcome-wifi-turn-on = Activar el Wi-Fi

# Line at the bottom of that step.
welcome-wifi-cable = Un cable de red también sirve.

# Button beside a Wi-Fi network that joins it. $name is the network's name.
welcome-wifi-connect = Conectar a { $name }

# Beside the spinner on a network while it is being joined.
welcome-wifi-joining = Conectando

# Beside the network the computer is joined to.
welcome-wifi-connected = Conectado

# The box for a Wi-Fi network's password.
welcome-wifi-password = Contraseña

# Buttons beside the password box.
welcome-wifi-join = Conectar

welcome-wifi-cancel = Cancelar

# Shown in red under the password box when the password was wrong.
welcome-wifi-wrong-password = Contraseña incorrecta.

# Shown in red when a network could not be joined. $name is the network's name.
welcome-wifi-failed = No se pudo conectar a { $name }.

welcome-page-style = Anillo o barra
welcome-sentence-style = Elige una; Ajustes puede cambiarla después.
welcome-style-ring = Anillo
welcome-style-ring-line = Aplicaciones en un círculo, en el centro de la pantalla.
welcome-style-bar = Barra
welcome-style-bar-line = Aplicaciones en una barra en la parte inferior de la pantalla.
welcome-connect-button = Conectar
welcome-offline-title = Sin conexión
welcome-offline-line = Para instalar aplicaciones, conéctate a internet.
welcome-app-image-viewer = Visor de imágenes
welcome-app-document-viewer = Visor de documentos
welcome-app-video-player = Reproductor de vídeo
welcome-wifi-failed-timed-out = { $name }: Tiempo agotado.
welcome-wifi-failed-refused = { $name }: El router lo rechazó.
welcome-wifi-failed-weak = { $name }: Señal muy débil.
# At the foot of an apps page once Firefox, which is installed, has been unticked.
welcome-browser-goes = Se quitará Firefox.
# The main button when taking Firefox off is all there is to do.
welcome-browser-remove = Quitar Firefox
# In red at the foot when Firefox did not come off. $why is the reason, in Flatpak's words.
welcome-browser-kept = Trindle no pudo quitar Firefox. { $why }
# Name in the list of what starts at login, there only while Firefox still has to be installed.
welcome-browser-login = Instalar Firefox
