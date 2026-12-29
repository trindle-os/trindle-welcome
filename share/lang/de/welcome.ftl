
# machine translated (German), not yet reviewed by a person.

# Name of the welcome window, and the title of its first page.
welcome-title = Willkommen bei Trindle

# Title of the second page, about opening the ring.
welcome-page-ring = Den Ring öffnen
# Shown when the desktop has the bar, in place of the title above: the page about opening the menu.
welcome-page-ring-bar = Das Menü öffnen

# Title of the third page, where the first apps are picked.
welcome-page-apps = Apps auswählen

# Title of the fourth page, where more apps are picked.
welcome-page-more-apps = Mehr zur Auswahl

# Title of the fifth page, about plugins.
welcome-page-plugins = Plugins bringen mehr

# Title of the sixth page, about crash reports.
welcome-page-reports = Hilf, Trindle zu verbessern

# Title of the last page, with a few things worth knowing.
welcome-page-know = Nützliche Informationen

# Sentence under the title of the first page.
welcome-sentence-hello = Alles Nötige befindet sich in einem Kreis, dem Ring.
# Shown when the desktop has the bar, in place of the sentence above.
welcome-sentence-hello-bar = Alles Nötige befindet sich in der Leiste oder in ihrem Menü.

# Sentence under the title of the third page.
welcome-sentence-apps = Die Apps hier sind Flatpaks von Flathub.

# Sentence under the title of the fourth page.
welcome-sentence-more-apps = Die Apps hier sind Flatpaks von Flathub.

# Sentence under the title of the fifth page.
welcome-sentence-plugins = Plugins sind Erweiterungen aus Apps und können nur tun, was erlaubt ist.

# Sentence under the title of the last page.
welcome-sentence-know = Ein paar Dinge, die Trindle besonders machen.

# Top right of every page: where the person is in the tour.
welcome-step = Schritt { $n } von { $total }

# Read out by the screen reader when a page opens: its title, where it is in the tour, then its sentence.
welcome-page-spoken = { $title }. Schritt { $n } von { $total }. { $sentence }

# Note written in the file that marks the tour as seen (welcome-done in the settings folder).
welcome-done-file-note = Der Willkommen-Rundgang wurde gesehen und lässt sich unter Alle Apps öffnen. Die Datei löschen, um ihn bei der nächsten Anmeldung noch einmal zu sehen.

# Name of the round button at the foot that closes the tour.
welcome-close = Schließen

# Name of the round button at the foot that goes to the page before.
welcome-back = Zurück

# Name of the main button at the foot of most pages, that goes to the next page.
welcome-next = Weiter

# Name of the main button at the foot of the apps page once some are picked.
welcome-install = Gewählte Apps installieren

# Name of the main button at the foot of the last page, that ends the tour.
welcome-start = Trindle verwenden

# Foot of the apps pages while the computer is offline.
welcome-offline = Verbinde dich mit dem Internet, um Apps zu installieren.

# Name of the round button at the foot that installs the failed apps again.
welcome-retry = Noch einmal versuchen

# Foot while apps are going in: their names.
welcome-installing = { $names } wird installiert.

# Foot while apps are going in: their names, then how long is left.
welcome-installing-left = { $names } wird installiert, { $left }.

# Foot after apps went in: they are in the ring now.
welcome-installed =
    { $n ->
        [one] { $names } ist jetzt im Ring.
       *[other] { $names } sind jetzt im Ring.
    }
# Foot after apps went in: they are in the menu now. Shown when the desktop has the bar, in place of the message above.
welcome-installed-bar =
    { $n ->
        [one] { $names } ist jetzt im Menü.
       *[other] { $names } sind jetzt im Menü.
    }

# Red line at the foot when the apps could not be installed, with what Flatpak said.
welcome-failed = Trindle konnte die Apps nicht installieren. { $why }

# Said when Flatpak gave no reason for the apps not going in.
welcome-flatpak-refused = Flatpak hat sie nicht installiert.

# Foot of the apps pages: the apps picked so far.
welcome-chosen = Gewählt: { $names }.

# Names of apps when there are more than three: the first two, then how many others.
welcome-named-more = { $first }, { $second } und { $more } weitere

# Head of a card of apps: web browsers.
welcome-kind-browser = Webbrowser

# Head of a card of apps: email programs.
welcome-kind-email = E-Mail

# Head of a card of apps: chat programs.
welcome-kind-chat = Chat

# Head of a card of apps: office programs.
welcome-kind-office = Büro

# Head of a card of apps: music and video players.
welcome-kind-media = Musik und Video

# Head of a card of apps: pictures and drawing.
welcome-kind-pictures = Bilder und Zeichnen

# Head of a card of apps: notes and passwords.
welcome-kind-notes = Notizen und Passwörter

# Head of a card of apps: PDF readers and games.
welcome-kind-pdf = PDF und Spiele

# Shown in a card of apps when none of them is on Flathub.
welcome-kind-empty = Im Moment ist keine davon auf Flathub.

# Beside an app that has been installed.
welcome-app-installed = Installiert

welcome-flatpak-off = Flatpak ist aus
welcome-flatpak-needed = Die Apps auf dieser Seite benötigen Flatpak.
welcome-flatpak-switch = Flatpak
welcome-flatpak-not-on = Flatpak wurde nicht eingeschaltet.
# Beside an app that is going in now.
welcome-app-installing = Wird installiert

# Name of the round button on an app's row that picks it, once picked.
welcome-app-picked = { $name }, gewählt

# Name of the round button on an app's row that picks it.
welcome-app-pick = { $name } wählen

# Head of the card that lists the plugins on offer.
welcome-plugins-card = Die Plugins

# Name of the button that opens Apps at its Plugins page.
welcome-plugins-open = Plugins in Apps öffnen

# Said in the plugins card while there are none to show.
welcome-plugins-none = Verfügbare Plugins stehen in Apps.

# The one question about crash reports.
welcome-reports-question = Bei einem Problem einen Bericht senden, damit Trindle verbessert werden kann? Der Bericht wird immer zuerst angezeigt.

# Second note under the question about crash reports.
welcome-reports-settings = Änderbar in den Einstellungen unter Problemberichte.

# The answer that turns crash reports off.
# SAFETY: needs a human review before it ships
welcome-reports-no = Nein

# The answer that turns crash reports on.
# SAFETY: needs a human review before it ships
welcome-reports-yes = Ja, vorher fragen

# Name the screen reader gives to the choice between the two answers.
welcome-reports-choice = Bei einem Problem einen Bericht senden

# Head of a card on the last page.
# SAFETY: needs a human review before it ships
welcome-know-boxes = Apps laufen in ihren eigenen Boxen

# Line in that card.
welcome-know-boxes-line = „Berechtigungen“ in Apps zeigt, was jede App nutzen darf.

# Head of a card on the last page.
welcome-know-updates = Sicherheitsupdates installieren sich automatisch

# Line in that card.
welcome-know-updates-line = Sie werden jeden Tag ohne Nachfrage installiert. Andere Updates warten auf die Installation.

# Head of a card on the last page.
welcome-know-ring = Einstellungen und Apps sind im Ring
# Head of a card on the last page. Shown when the desktop has the bar, in place of the head above.
welcome-know-ring-bar = Einstellungen und Apps sind in der Leiste

# Line in that card.
welcome-know-ring-line = Sie sind in der Mitte des Rings, über der Uhrzeit.
# Line in that card. Shown when the desktop has the bar, in place of the line above.
welcome-know-ring-line-bar = In der Liste „Werkzeuge“ am linken Ende.

# Head of a card on the last page.
welcome-know-help = Hilfe gibt es in den Einstellungen

# Line in that card.
welcome-know-help-line = Der Rundgang lässt sich unter Alle Apps erneut öffnen, dort heißt er Willkommen.

# Title of the first page, which asks how much the person knows.
welcome-page-level = Erfahrungsstufe

# Sentence under that title.
welcome-sentence-level = Die passendste wählen, dann lässt der Rundgang Bekanntes aus.

# Name of the answer for someone who has not used Linux.
welcome-level-new = Neu bei Linux

# Line in that answer's card.
welcome-level-new-line = Jede Seite, auch wie jeder Linux-Desktop funktioniert.

# Name of the answer for someone who has used Linux.
welcome-level-linux = Linux schon benutzt

# Line in that answer's card.
welcome-level-linux-line = Nur, was an Trindle besonders ist. Die Linux-Grundlagen werden übersprungen.

# Name of the answer for someone who has used Trindle.
welcome-level-trindle = Trindle schon benutzt

# Line in that answer's card.
welcome-level-trindle-line = Beendet die Tour jetzt und zeigt sie nicht mehr an.

# Title of the page about files and folders.
welcome-page-files = Dateien

# Sentence under that title.
welcome-sentence-files = Alle Dateien liegen im Home-Ordner.

# Title of the page about getting software.
welcome-page-software = Software bekommen

# Sentence under that title.
welcome-sentence-software = Apps kommen aus „Apps“, nicht aus heruntergeladenen Setup-Dateien.

# Title of the page about the administrator password.
# SAFETY: needs a human review before it ships
welcome-page-admin = Das Administratorpasswort

# Sentence under that title.
welcome-sentence-admin = Bevor sich etwas am ganzen Computer ändert, wird ein Passwort verlangt.

# Title of the page about snapshots.
welcome-page-snapshots = Snapshots

# Sentence under that title.
welcome-sentence-snapshots = Trindle speichert Kopien des Systems, damit sich ein Update rückgängig machen lässt.

# Title of the page about the person's own words.
welcome-page-words = Eigene Wörter

# Sentence under that title.
welcome-sentence-words = Jedes Wort, das Trindle zeigt, ändern oder eine weitere Sprache hinzufügen.

# Head of a card on the files page.
welcome-files-home = Ein Home-Ordner

# Line in that card.
welcome-files-home-line = Dokumente, Downloads und Bilder liegen darin. Folders öffnet sich dort.

# Head of a card on the files page.
welcome-files-drives = Keine Laufwerksbuchstaben

# Line in that card.
welcome-files-drives-line = Ein USB-Stick oder ein anderer Datenträger erscheint in Folders, sobald er eingesteckt wird.

# Head of a card on the files page.
welcome-files-hidden = Versteckte Dateien

# Line in that card.
welcome-files-hidden-line = Dateien und Ordner, deren Name mit einem Punkt beginnt, etwa .config, sind versteckt. Darin liegen die Einstellungen einer App.

# Head of a card on the software page.
welcome-software-exe = Keine Setup-Dateien

# Line in that card.
welcome-software-exe-line = Windows-Setup-Dateien mit der Endung .exe laufen hier nicht. Suche die App stattdessen in „Apps“.

# Head of a card on the software page.
welcome-software-updates = Updates an einem Ort

# Line in that card.
welcome-software-updates-line = „Apps“ und „Einstellungen“ halten alles aktuell, daher braucht keine App ihren eigenen Updater.

# Head of a card on the administrator password page.
welcome-admin-why = Warum gefragt wird

# Line in that card.
# SAFETY: needs a human review before it ships
welcome-admin-why-line = Wenn etwas für alle installiert oder ein Datenträger geändert wird, betrifft das jeden Benutzer. Deshalb fragt der Computer zuerst nach einem Passwort.

# Head of a card on the administrator password page.
welcome-admin-who = Wessen Passwort

# Line in that card.
welcome-admin-who-line = Das Passwort eines Administrators, meist das der Anmeldung.

# Head of a card on the administrator password page.
welcome-admin-not = Wann nicht gefragt wird

# Line in that card.
welcome-admin-not-line = Nicht nötig für Apps, die nur für eine Person installiert werden, und für persönliche Dateien.

# Head of a card on the snapshots page.
welcome-snap-taken = Automatisch erstellt

# Line in that card.
welcome-snap-taken-line = Auf einem Btrfs-System erstellt Trindle vor und nach jeder Softwareänderung einen Snapshot.

# Head of a card on the snapshots page.
welcome-snap-boot = Wenn das System nicht startet

# Line in that card.
welcome-snap-boot-line = Wähle im Startmenü „Trindle snapshots“, dann einen Snapshot.

# Head of a card on the custom words page.
welcome-words-change = Ein Wort ändern

# Line in that card.
welcome-words-change-line = Ein beliebiges Wort, das Trindle zeigt, suchen und einen Ersatz eintippen. Zum Beispiel „Click here to open the file“ durch „Open it, brew“ ersetzen.

# Head of a card on the custom words page.
welcome-words-share = Ein Blatt teilen

# Line in that card.
welcome-words-share-line = Die Wörter in eine Datei exportieren oder eine Datei von einem Freund importieren. Trindle prüft sie vor der Verwendung.

# Head of a card on the custom words page.
welcome-words-all = Jedes Programm auf einmal

# Line in that card.
welcome-words-all-line = Ganz Trindle bezieht seine Wörter von einer Stelle, daher zeigt sich eine Änderung überall.

# Line under the cards on the custom words page, saying where it is done.
welcome-words-where = Zu finden unter „Einstellungen“, „Region und Sprache“. Die Hilfe erklärt es Schritt für Schritt.

# Name of the round button that opens that Settings page.
welcome-words-open = „Region und Sprache“ öffnen

# Sentence under the title of the open-the-ring page, when one click at the edge opens it.
welcome-sentence-ring-one = Schiebe den Mauszeiger an einen beliebigen Rand des Bildschirms und klicke einmal.

# Sentence under the title of the open-the-ring page, when the edge is set to a double click.
welcome-sentence-ring-two = Schiebe den Mauszeiger an einen beliebigen Rand des Bildschirms und doppelklicke.
# Sentence under the title of the open-the-menu page. Shown when the desktop has the bar, in place of the two sentences above.
welcome-sentence-ring-bar = Auf die Menü-Schaltfläche am linken Ende der Leiste klicken.

# Sentence under the title of the crash reports page.
welcome-sentence-reports-plain = Berichte sind anonym, und jeder hilft, das Problem zu beheben.

# Title of the page about the half circles at the top of the screen that show what is in use.
welcome-page-marks = Die Markierungen oben

# Sentence under that title.
welcome-sentence-marks = Ein Halbkreis oben bedeutet, dass ein Programm etwas Privates nutzt.

# Under the answer for someone who has used Trindle.
welcome-level-closes = Beendet die Tour

# First point on the ring page, marked on the picture: the apps round the outside.
welcome-hello-apps = Apps

# Line under it.
welcome-hello-apps-line = Sie sitzen außen herum. Mit einem Rechtsklick auf eine bleibt sie dort.
# Shown when the desktop has the bar, in place of the line above: the apps are in the menu, and keeping one puts it on the bar.
welcome-hello-apps-line-bar = Sie sind im Menü. Mit einem Rechtsklick auf eine bleibt sie in der Leiste.

# Second point: the round buttons in the middle.
welcome-hello-switches = Schnellschalter

# Line under it.
welcome-hello-switches-line = Ton, Wi-Fi, Bluetooth und mehr. Jedes braucht nur einen Klick.
# Second point on the first page, marked on the picture. Shown when the desktop has the bar, in place of the head of the quick switches: the sliders and switches in the menu's left column.
welcome-hello-switches-bar = Regler und Schalter
# Line under it. Shown when the desktop has the bar, in place of the line above.
welcome-hello-switches-line-bar = Regler für Ton und Helligkeit, Schalter für Mikrofon, Bluetooth und Wi-Fi.

# Third point: the clock.
welcome-hello-time = Uhrzeit und Datum

# Line under it.
welcome-hello-time-line = Immer in der Mitte.
# Shown when the desktop has the bar, in place of the line above.
welcome-hello-time-line-bar = Am rechten Ende der Leiste.

# Fourth point: the button at the bottom of the middle that lists every app.
welcome-hello-all = Alle Apps

# Line under it.
welcome-hello-all-line = Die Schaltfläche unten zeigt alle an.
# Shown when the desktop has the bar, in place of the line above.
welcome-hello-all-line-bar = Die Menü-Schaltfläche am linken Ende der Leiste zeigt alle an.

# First point on the open-the-ring page.
welcome-ring-edge = An einen Rand schieben

# Line under it.
welcome-ring-edge-line = Jeder Rand geht, auch wenn ein Fenster den Bildschirm füllt.

# Second point, when one click opens the ring.
welcome-ring-click-one = Einmal klicken

# Second point, when the edge is set to a double click.
welcome-ring-click-two = Doppelklicken

# Line under either.
welcome-ring-click-line = Der Ring öffnet sich in der Mitte des Bildschirms.
# Second point on the open-the-menu page. Shown when the desktop has the bar, in place of the points about the edge and the clicks.
welcome-ring-menu-bar = Auf die Menü-Schaltfläche klicken
# Line under it.
welcome-ring-menu-line-bar = Sie ist am linken Ende der Leiste.

# Fourth point.
welcome-ring-super = Oder die Super-Taste drücken

# Line under it.
welcome-ring-super-line = Oft ist ein Windows-Logo darauf.

# Last point.
welcome-ring-close = Schließen

# Line under it.
welcome-ring-close-line = Klicke irgendwo außerhalb oder drücke Escape.
# First point on the open-the-ring page, beside a small picture of the ring with letters typed. All apps is the ring's button, as the desktop names it.
welcome-ring-type = Im Ring sind die Favoriten. Tippen findet jede App, ebenso „Alle Apps“.
# First point on the open-the-menu page, beside a small picture of the menu with letters typed. Shown when the desktop has the bar.
welcome-ring-type-bar = Tippen, um eine App zu finden
# Line under it.
welcome-ring-type-line-bar = Das Menü zeigt nur noch die passenden Apps. Die Eingabetaste öffnet die erste.

# Point on the files page, marked on the Trash.
welcome-files-trash = Der Papierkorb

# Line under it.
welcome-files-trash-line = Eine gelöschte Datei bleibt dort, bis der Papierkorb geleert wird.

# Point on the software page, marked on the search box in the picture of Apps.
welcome-software-search = Nach jeder App suchen

# Line under it.
welcome-software-search-line = Tippe einen Namen oder stöbere links nach Art.

# Point on the software page, marked on an app's install button.
welcome-software-install = Ein Klick installiert sie

# Line under it.
welcome-software-install-line = Wird nur für eine Person installiert, ohne Passwort.

# Fourth point on the administrator password page.
welcome-admin-care = Nur für Selbstgestartetes

# Line under it.
welcome-admin-care-line = Nur für eine Änderung eingeben, die persönlich verlangt wurde, nie wegen einer Website oder Nachricht.

# Head of the made-up password window in the picture on that page.
welcome-admin-sample-title = Administratorpasswort

# What the made-up password window asks.
welcome-admin-sample-message = Zum Installieren eines Programms für alle auf dem Computer ist eine Authentifizierung erforderlich.

# The line under it in the made-up window.
welcome-admin-sample-note = Zum Erlauben das Passwort eingeben.

# The main button of the made-up window.
welcome-admin-sample-allow = Erlauben

# First point on the crash reports page.
welcome-reports-anon = Anonym

# Line under it.
welcome-reports-anon-line = Ein Bericht enthält nie einen Namen, eine E-Mail-Adresse oder den Namen des Computers.

# Second point.
welcome-reports-private = Nichts Privates

# Line under it.
welcome-reports-private-line = Keine Dateien, Passwörter oder Wi-Fi-Namen. Ordnernamen, andere Namen und E-Mail-Adressen werden unkenntlich gemacht.

# Point on the marks page, marked on the top edge of the picture.
welcome-marks-where = Oben in der Mitte des Bildschirms

# Line under it.
welcome-marks-where-line = Es bleibt über jedem Fenster sichtbar, solange ein Programm etwas Privates nutzt.

# Head of the key of colours on the marks page.
welcome-marks-key = Was jede Farbe bedeutet

# Point on the snapshots page, marked on the list.
welcome-snap-back = Mit einem Klick zurückgehen

# Line under it.
welcome-snap-back-line = Setzt das System so zurück, wie es in diesem Moment war.

# Point on the snapshots page, marked on the camera button.
welcome-snap-take = Jetzt einen erstellen

# Line under it.
welcome-snap-take-line = Jederzeit möglich, bevor etwas Neues ausprobiert wird.

# Head of the column of the made-up word sheet that holds what Trindle says.
welcome-words-sheet-said = Trindle sagt

# Head of the column that holds the person's own words.
welcome-words-sheet-yours = Eigene Wörter

# Made-up own words in the sheet, in place of "Start using Trindle".
welcome-words-sheet-start = Start

# Made-up own words in the sheet, in place of "Install the chosen apps".
welcome-words-sheet-install = Alle holen

# Made-up own words in the sheet, in place of "Close".
welcome-words-sheet-close = Beenden

# What the screen reader says for the screenshot of the ring.
welcome-picture-ring-shot = Der geöffnete Ring. Die Apps sind außen herum, die Schnellschalter und die Uhrzeit in der Mitte, und unten ist die Schaltfläche für alle Apps. Zahlen markieren jeden Teil.
# Shown when the desktop has the bar, in place of the message above.
welcome-picture-ring-shot-bar = Die Leiste am unteren Bildschirmrand mit geöffnetem Menü. Die Apps füllen das Menü, die Regler und Schalter sind in seiner linken Spalte, die Menü-Schaltfläche ist am linken Ende der Leiste und die Uhrzeit am rechten Ende. Zahlen markieren jeden Teil.

# What the screen reader says for the moving picture of opening the ring.
welcome-picture-ring-open = Ein Bildschirm. Der Mauszeiger bewegt sich an den obersten Rand und klickt, und der Ring öffnet sich in der Mitte. Dann wird die Super-Taste gedrückt, und er öffnet sich wieder.
# Shown when the desktop has the bar, in place of the message above.
welcome-picture-ring-open-bar = Ein Bildschirm mit der Leiste am unteren Rand und geöffnetem Menü. Der Mauszeiger ist auf der Menü-Schaltfläche am linken Ende. Unter dem Bildschirm ist die Super-Taste, die das Menü ebenfalls öffnet.

# What the screen reader says for the screenshot of Folders.
welcome-picture-folders = Folders zeigt den Home-Ordner mit Dokumenten, Downloads, Musik und Bildern darin. Zahlen markieren jeden Teil.

# What the screen reader says for the screenshot of Apps.
welcome-picture-apps = „Apps“, geöffnet bei „Entdecken“. Es gibt ein Suchfeld und eine Liste beliebter Apps, jede mit einer Schaltfläche zum Installieren. Zahlen markieren jeden Teil.

# What the screen reader says for the screenshot of the Plugins page in Apps.
welcome-picture-plugins-shot = „Apps“, geöffnet bei „Plugins“. Jedes Plugin zeigt, was es verlangt, und hat eine Schaltfläche zum Installieren.

# What the screen reader says for the screenshot of the report window.
welcome-picture-report = Das Fenster „Problem melden oder Feedback geben“. Es hat ein Feld zur Beschreibung des Problems und eine Zeile, die angibt, was der Bericht enthält.

# What the screen reader says for the screenshot of Settings, Snapshots.
welcome-picture-snapshots = „Einstellungen“, „Snapshots“. Es zeigt die Liste der Snapshots, jeder mit einer Schaltfläche, um dorthin zurückzugehen, und eine Schaltfläche, um einen neuen zu erstellen. Zahlen markieren jeden Teil.

# What the screen reader says for the picture of the password window.
welcome-picture-admin = Das Fenster für das Administratorpasswort über einem abgedunkelten Bildschirm. Es fragt nach dem Passwort, um ein Programm für alle zu installieren.

# What the screen reader says for the picture of the marks at the top of the screen.
welcome-picture-marks = Die Oberseite eines Bildschirms mit drei Halbkreisen, die von der Mitte des oberen Rands hängen, jeder in einer eigenen Farbe.

# What the screen reader says for the picture of a word sheet.
welcome-picture-sheet = Ein Wörterblatt. Links stehen die Wörter von Trindle, rechts die eigenen Wörter einer Person.

# First point on the plugins page.
welcome-plugins-in-apps = In „Apps“, unter „Plugins“

# Line under it.
welcome-plugins-in-apps-line = Jedes Plugin wird getestet, bevor es aufgelistet wird, und ein Klick installiert es.

# Second point on the plugins page.
welcome-plugins-allowed = Nur Erlaubtes

# Line under it.
welcome-plugins-allowed-line = Jedes Plugin sagt, was es braucht, und läuft in einer eigenen Box.

# Head of the list of plugins on offer now, read from the catalogue.
welcome-plugins-now = Jetzt verfügbar

# Above the list of what an answer on the first page adds, for someone new to Linux.
welcome-level-adds = Fügt die Grundlagen hinzu:

# Above the list for someone who has used Linux.
welcome-level-shows = Zeigt die eigenen Teile von Trindle:

# In the card for someone who has used Trindle: where the tour is found again.
welcome-level-again = „Willkommen“ lässt sich unter „Alle Apps“ erneut öffnen.
welcome-beta-heading = Trindle beta
welcome-beta-line = Rückmeldungen sind herzlich willkommen.
welcome-beta-send = Problem melden oder Feedback geben

# What the screen reader says for the picture on the Good to know card about boxes.
welcome-picture-know-boxes = „Apps“, „Berechtigungen“. Schalter, die anzeigen, wenn ein Programm das Netzwerk nutzt oder Dateien öffnet.

# What the screen reader says for the picture on the Good to know card about updates.
welcome-picture-know-updates = „Apps“, „Updates“. Der Schalter „Sicherheitsupdates“ ist an, eingestellt auf jeden Tag.

# What the screen reader says for the picture on the Good to know card about the ring.
welcome-picture-know-ring = Die Mitte des Rings. Runde Schaltflächen für „Einstellungen“, „Apps“ und mehr sind über der Uhrzeit.
# Shown when the desktop has the bar, in place of the message above.
welcome-picture-know-ring-bar = Das linke Ende der Leiste. Einstellungen und Apps sind in der Liste, die die Schaltfläche „Werkzeuge“ öffnet.

# What the screen reader says for the picture on the Good to know card about Help.
welcome-picture-know-help = Die Liste in „Einstellungen“, mit „Hilfe“ ganz unten.

# Title of the firewall page.
welcome-page-firewall = Firewall

# The one sentence under the firewall page's title.
welcome-sentence-firewall = Wählen, ob sich andere Computer verbinden dürfen.

# Heading of the first point on the firewall page.
welcome-firewall-on = Blockiert eingehende Verbindungen

# Line under it.
welcome-firewall-on-line = Andere Geräte im Netzwerk erreichen den Computer nicht, außer er hat sie zuerst kontaktiert. Surfen, Updates und Drucker funktionieren weiterhin.

# Heading of the second point on the firewall page.
welcome-firewall-ports = Ports sind geschlossen

# Line under it.
welcome-firewall-ports-line = Verbinden sich andere mit einem Programm auf dem Computer, etwa einem Spieleserver, muss sein Port unter „Einstellungen“, „Firewall und Blockieren“ geöffnet werden.

# The question on the firewall page.
welcome-firewall-question = Die Firewall einschalten?

# Answer: switch the firewall on.
welcome-firewall-yes = Einschalten

# Answer: leave the firewall off.
welcome-firewall-no = Ausgeschaltet lassen

# Tooltip of the two answers.
welcome-firewall-choice = Die Firewall

# Small note under the answers.
welcome-firewall-settings = Später änderbar unter „Einstellungen“, „Firewall und Blockieren“.

# Red words when the firewall could not be switched and no reason was given.
welcome-firewall-not-changed = Trindle konnte die Firewall nicht ändern.

# What the firewall page's picture shows, for the screen reader.
welcome-picture-firewall = „Einstellungen“, „Firewall und Blockieren“. Es zeigt den Firewall-Schalter und einen offenen Port.

# Under each answer on the first page: how many pages that answer shows.
welcome-level-pages =
    { $n ->
        [one] Eine Seite
       *[other] { $n } Seiten
    }

# Title of the closing step shown when the computer has no internet connection.
welcome-connect-title = Mit dem Internet verbinden

# The one line under that title.
welcome-connect-line = Für Updates und neue Apps wird eine Verbindung gebraucht.

# Small button of that step that opens the network settings.
welcome-connect-choose = Netzwerkeinstellungen

# Main button of that step, that ends the tour without a connection.
welcome-connect-skip = Überspringen

# Shown on that step while the Wi-Fi networks nearby are being found.
welcome-wifi-looking = Suche nach Netzwerken

# Shown on that step when the computer has no Wi-Fi.
welcome-wifi-none = Der Computer hat kein Wi-Fi.

# Shown on that step when Wi-Fi is switched off.
welcome-wifi-off = Wi-Fi ist aus.

# Button that switches Wi-Fi on.
welcome-wifi-turn-on = Wi-Fi einschalten

# Line at the bottom of that step.
welcome-wifi-cable = Ein Netzwerkkabel geht auch.

# Button beside a Wi-Fi network that joins it. $name is the network's name.
welcome-wifi-connect = Mit { $name } verbinden

# Beside the spinner on a network while it is being joined.
welcome-wifi-joining = Verbindet

# Beside the network the computer is joined to.
welcome-wifi-connected = Verbunden

# The box for a Wi-Fi network's password.
welcome-wifi-password = Passwort

# Buttons beside the password box.
welcome-wifi-join = Verbinden

welcome-wifi-cancel = Abbrechen

# Shown in red under the password box when the password was wrong.
welcome-wifi-wrong-password = Falsches Passwort.

# Shown in red when a network could not be joined. $name is the network's name.
welcome-wifi-failed = Verbindung mit { $name } nicht möglich.

welcome-page-style = Ring oder Leiste
welcome-sentence-style = Eines wählen; die Einstellungen ändern es später.
welcome-style-ring = Ring
welcome-style-ring-line = Apps in einem Kreis in der Bildschirmmitte.
welcome-style-bar = Leiste
welcome-style-bar-line = Apps in einer Leiste am unteren Bildschirmrand.
welcome-connect-button = Verbinden
welcome-offline-title = Nicht verbunden
welcome-offline-line = Zum Installieren von Apps mit dem Internet verbinden.
welcome-app-image-viewer = Bildbetrachter
welcome-app-document-viewer = Dokumentbetrachter
welcome-app-video-player = Videoplayer
welcome-wifi-failed-timed-out = { $name }: Zeitüberschreitung.
welcome-wifi-failed-refused = { $name }: Router lehnt ab.
welcome-wifi-failed-weak = { $name }: Signal zu schwach.
# At the foot of an apps page once Firefox, which is installed, has been unticked.
welcome-browser-goes = Firefox wird entfernt.
# The main button when taking Firefox off is all there is to do.
welcome-browser-remove = Firefox entfernen
# In red at the foot when Firefox did not come off. $why is the reason, in Flatpak's words.
welcome-browser-kept = Trindle konnte Firefox nicht entfernen. { $why }
# Name in the list of what starts at login, there only while Firefox still has to be installed.
welcome-browser-login = Firefox installieren
