## The welcome tour (src/welcome): the short tour at the first login

## Pages (src/welcome/mod.rs)

# Name of the welcome window, and the title of its first page.
welcome-title = Welcome to Trindle
# Title of the second page, about opening the ring.
welcome-page-ring = Open the ring
# Shown when the desktop has the bar, in place of the title above: the page about opening the menu.
welcome-page-ring-bar = Open the menu
# Title of the third page, where the first apps are picked.
welcome-page-apps = Choose apps
# Title of the fourth page, where more apps are picked.
welcome-page-more-apps = More to choose from
# Title of the fifth page, about plugins.
welcome-page-plugins = Plugins add more
# Title of the sixth page, about crash reports.
welcome-page-reports = Help fix Trindle
# Title of the last page, with a few things worth knowing.
welcome-page-know = Useful information
# Sentence under the title of the first page.
welcome-sentence-hello = Everything needed is in one circle, called the ring.
# Shown when the desktop has the bar, in place of the sentence above.
welcome-sentence-hello-bar = Everything needed is on the bar or in its menu.
# Sentence under the title of the third page.
welcome-sentence-apps = Apps here are Flatpaks from Flathub.
# Sentence under the title of the fourth page.
welcome-sentence-more-apps = Apps here are Flatpaks from Flathub.
# Sentence under the title of the fifth page.
welcome-sentence-plugins = Plugins are add-ons from Apps, and can only do what is allowed.
# Sentence under the title of the last page.
welcome-sentence-know = A few things that make Trindle different.
# Top right of every page: where the person is in the tour.
welcome-step = Step { $n } of { $total }
# Read out by the screen reader when a page opens: its title, where it is in the tour, then its sentence.
welcome-page-spoken = { $title }. Step { $n } of { $total }. { $sentence }
# Note written in the file that marks the tour as seen (welcome-done in the settings folder).
welcome-done-file-note = The Welcome tour has been seen, and opens from All apps. Delete the file to see it again at the next login.

## Foot of every page

# Name of the round button at the foot that closes the tour.
welcome-close = Close
# Name of the round button at the foot that goes to the page before.
welcome-back = Back
# Name of the main button at the foot of most pages, that goes to the next page.
welcome-next = Next
# Name of the main button at the foot of the apps page once some are picked.
welcome-install = Install the chosen apps
# Name of the main button at the foot of the last page, that ends the tour.
welcome-start = Start using Trindle
# Foot of the apps pages while the computer is offline.
welcome-offline = Connect to the internet to install apps.
# Name of the round button at the foot that installs the failed apps again.
welcome-retry = Try again
# Foot while apps are going in: their names.
welcome-installing = Installing { $names }.
# Foot while apps are going in: their names, then how long is left.
welcome-installing-left = Installing { $names }, { $left }.
# Foot after apps went in: they are in the ring now.
welcome-installed =
    { $n ->
        [one] { $names } is in the ring now.
       *[other] { $names } are in the ring now.
    }
# Foot after apps went in: they are in the menu now. Shown when the desktop has the bar, in place of the message above.
welcome-installed-bar =
    { $n ->
        [one] { $names } is in the menu now.
       *[other] { $names } are in the menu now.
    }
# Red line at the foot when the apps could not be installed, with what Flatpak said.
welcome-failed = Trindle couldn't install the apps. { $why }
# Said when Flatpak gave no reason for the apps not going in.
welcome-flatpak-refused = Flatpak did not install them.
# Foot of the apps pages: the apps picked so far.
welcome-chosen = Chosen: { $names }.
# Names of apps when there are more than three: the first two, then how many others.
welcome-named-more = { $first }, { $second } and { $more } more

## Hello page


## Ring page


## Apps pages

# Head of a card of apps: web browsers.
welcome-kind-browser = Web browser
# Head of a card of apps: email programs.
welcome-kind-email = Email
# Head of a card of apps: chat programs.
welcome-kind-chat = Chat
# Head of a card of apps: office programs.
welcome-kind-office = Office
# Head of a card of apps: music and video players.
welcome-kind-media = Music and video
# Head of a card of apps: pictures and drawing.
welcome-kind-pictures = Pictures and drawing
# Head of a card of apps: notes and passwords.
welcome-kind-notes = Notes and passwords
# Head of a card of apps: PDF readers and games.
welcome-kind-pdf = PDF and games
# Shown in a card of apps when none of them is on Flathub.
welcome-kind-empty = None are currently on Flathub.
# Beside an app that has been installed.
welcome-app-installed = Installed
# The card shown on an apps page when Flatpak is not installed: its head.
welcome-flatpak-off = Flatpak is off
# Under that head.
welcome-flatpak-needed = Apps offered here need Flatpak.
# Beside the switch that turns it on, and the switch's name. Flatpak is a program's name.
welcome-flatpak-switch = Flatpak
# In red under the switch when it did not turn on.
welcome-flatpak-not-on = Flatpak was not turned on.
# Beside an app that is going in now.
welcome-app-installing = Installing
# Name of the round button on an app's row that picks it, once picked.
welcome-app-picked = { $name }, chosen
# Name of the round button on an app's row that picks it.
welcome-app-pick = Choose { $name }

## Plugins page

# Head of the card that lists the plugins on offer.
welcome-plugins-card = The plugins
# Name of the button that opens Apps at its Plugins page.
welcome-plugins-open = Open plugins in Apps
# Said in the plugins card while there are none to show.
welcome-plugins-none = Available plugins are in Apps.

## Crash reports page

# The one question about crash reports.
welcome-reports-question = Send a report when a problem occurs, to help fix Trindle? The report is always shown first.
# Second note under the question about crash reports.
welcome-reports-settings = Changeable in Settings, under Problem reports.
# The answer that turns crash reports off.
welcome-reports-no = No
# The answer that turns crash reports on.
welcome-reports-yes = Yes, review first
# Name the screen reader gives to the choice between the two answers.
welcome-reports-choice = Send a report when a problem occurs

## Good to know page

# Head of a card on the last page.
welcome-know-boxes = Apps run in their own boxes
# Line in that card.
welcome-know-boxes-line = Permissions in Apps shows what each app can use.
# Head of a card on the last page.
welcome-know-updates = Security updates install automatically
# Line in that card.
welcome-know-updates-line = They install every day without asking. Other updates wait to be installed.
# Head of a card on the last page.
welcome-know-ring = Settings and Apps are in the ring
# Head of a card on the last page. Shown when the desktop has the bar, in place of the head above.
welcome-know-ring-bar = Settings and Apps are on the bar
# Line in that card.
welcome-know-ring-line = They are in the middle of the ring, above the time.
# Line in that card. Shown when the desktop has the bar, in place of the line above.
welcome-know-ring-line-bar = They are in the Tools list, at the left end.
# Head of a card on the last page.
welcome-know-help = Help is in Settings
# Line in that card.
welcome-know-help-line = Open the tour again from All apps, where it is called Welcome.

## Pictures (src/welcome/pictures.rs)


## The question on the first page, and the pages added for it

# Title of the first page, which asks how much the person knows.
welcome-page-level = Experience level
# Sentence under that title.
welcome-sentence-level = Choose the closest one, and the tour skips what is already known.
# Name of the answer for someone who has not used Linux.
welcome-level-new = New to Linux
# Line in that answer's card.
welcome-level-new-line = Every page, including how any Linux desktop works.
# Name of the answer for someone who has used Linux.
welcome-level-linux = Used Linux before
# Line in that answer's card.
welcome-level-linux-line = Only what is special to Trindle. The Linux basics are skipped.
# Name of the answer for someone who has used Trindle.
welcome-level-trindle = Used Trindle before
# Line in that answer's card.
welcome-level-trindle-line = Closes the tour now and won't show it again.
# Title of the page about files and folders.
welcome-page-files = Files
# Sentence under that title.
welcome-sentence-files = All files are in the home folder.
# Title of the page about getting software.
welcome-page-software = Getting software
# Sentence under that title.
welcome-sentence-software = Apps come from Apps, not from setup files downloaded from the web.
# Title of the page about the administrator password.
welcome-page-admin = The administrator password
# Sentence under that title.
welcome-sentence-admin = Before a change affects the whole computer, a password is asked for.
# Title of the page about snapshots.
welcome-page-snapshots = Snapshots
# Sentence under that title.
welcome-sentence-snapshots = Trindle saves copies of the system, so an update can be undone.
# Title of the page about the person's own words.
welcome-page-words = Custom words
# Sentence under that title.
welcome-sentence-words = Change any word Trindle shows, or add another language.
# Head of a card on the files page.
welcome-files-home = A home folder
# Line in that card.
welcome-files-home-line = Documents, Downloads and Pictures are inside it. Folders opens there.
# Head of a card on the files page.
welcome-files-drives = No drive letters
# Line in that card.
welcome-files-drives-line = A USB stick or another disk appears in Folders when plugged in.
# Head of a card on the files page.
welcome-files-hidden = Hidden files
# Line in that card.
welcome-files-hidden-line = Files and folders with a name that starts with a dot, such as .config, are hidden. They hold an app's settings.
# Head of a card on the software page.
welcome-software-exe = No setup files
# Line in that card.
welcome-software-exe-line = Windows setup files, which end in .exe, don't run here. Look for the app in Apps instead.
# Head of a card on the software page.
welcome-software-updates = Updates in one place
# Line in that card.
welcome-software-updates-line = Apps and Settings keep everything up to date, so no app needs its own updater.
# Head of a card on the administrator password page.
welcome-admin-why = Why it asks
# Line in that card.
welcome-admin-why-line = Installing something for everyone, or changing a disk, affects every user. So the computer asks for a password first.
# Head of a card on the administrator password page.
welcome-admin-who = Whose password
# Line in that card.
welcome-admin-who-line = An administrator's password, usually the one used to log in.
# Head of a card on the administrator password page.
welcome-admin-not = When it does not ask
# Line in that card.
welcome-admin-not-line = Not needed for apps installed for one person only, or for personal files.
# Head of a card on the snapshots page.
welcome-snap-taken = Taken automatically
# Line in that card.
welcome-snap-taken-line = On a Btrfs system, Trindle takes a snapshot before and after every software change.
# Head of a card on the snapshots page.
welcome-snap-boot = If it won't start
# Line in that card.
welcome-snap-boot-line = In the boot menu, choose Trindle snapshots, then choose a snapshot.
# Head of a card on the custom words page.
welcome-words-change = Change a word
# Line in that card.
welcome-words-change-line = Find any word Trindle shows and type a replacement. For example, replace "Click here to open the file" with "Open it, brew".
# Head of a card on the custom words page.
welcome-words-share = Share a sheet
# Line in that card.
welcome-words-share-line = Export the words to a file, or import one from a friend. Trindle checks it before use.
# Head of a card on the custom words page.
welcome-words-all = Every program at once
# Line in that card.
welcome-words-all-line = All of Trindle gets its words from one place, so a change shows up everywhere.
# Line under the cards on the custom words page, saying where it is done.
welcome-words-where = Found in Settings, under Region and language. Help explains it step by step.
# Name of the round button that opens that Settings page.
welcome-words-open = Open Region and language

## The pages as rebuilt on 11 November 2026: a picture on the left, numbered points on the right

# Sentence under the title of the open-the-ring page, when one click at the edge opens it.
welcome-sentence-ring-one = Push the pointer against any edge of the screen and click once.
# Sentence under the title of the open-the-ring page, when the edge is set to a double click.
welcome-sentence-ring-two = Push the pointer against any edge of the screen and double-click.
# Sentence under the title of the open-the-menu page. Shown when the desktop has the bar, in place of the two sentences above.
welcome-sentence-ring-bar = Click the menu button at the left end of the bar.
# Sentence under the title of the crash reports page.
welcome-sentence-reports-plain = Reports are anonymous, and each one helps fix the problem.
# Title of the page about the half circles at the top of the screen that show what is in use.
welcome-page-marks = The marks at the top
# Sentence under that title.
welcome-sentence-marks = A half circle at the top means a program is using something private.
# Under each answer on the first page: how many pages that answer shows.
welcome-level-pages =
    { $n ->
        [one] One page
       *[other] { $n } pages
    }
# Under the answer for someone who has used Trindle.
welcome-level-closes = Closes the tour
# First point on the ring page, marked on the picture: the apps round the outside.
welcome-hello-apps = Apps
# Line under it.
welcome-hello-apps-line = They are round the outside. Right-click one to keep it there.
# Shown when the desktop has the bar, in place of the line above: the apps are in the menu, and keeping one puts it on the bar.
welcome-hello-apps-line-bar = They are in the menu. Right-click one to keep it on the bar.
# Second point: the round buttons in the middle.
welcome-hello-switches = Quick switches
# Line under it.
welcome-hello-switches-line = Sound, Wi-Fi, Bluetooth and more. Each takes one click.
# Second point on the first page, marked on the picture. Shown when the desktop has the bar, in place of the head of the quick switches: the sliders and switches in the menu's left column.
welcome-hello-switches-bar = Sliders and switches
# Line under it. Shown when the desktop has the bar, in place of the line above.
welcome-hello-switches-line-bar = Sliders for sound and brightness, switches for the microphone, Bluetooth and Wi-Fi.
# Third point: the clock.
welcome-hello-time = The time and date
# Line under it.
welcome-hello-time-line = It's always in the middle.
# Shown when the desktop has the bar, in place of the line above.
welcome-hello-time-line-bar = It's at the right end of the bar.
# Fourth point: the button at the bottom of the middle that lists every app.
welcome-hello-all = Every app
# Line under it.
welcome-hello-all-line = The button at the bottom shows all of them.
# Shown when the desktop has the bar, in place of the line above.
welcome-hello-all-line-bar = The menu button at the left end of the bar shows all of them.
# First point on the open-the-ring page.
welcome-ring-edge = Push against an edge
# Line under it.
welcome-ring-edge-line = Any edge works, even with a window filling the screen.
# Second point, when one click opens the ring.
welcome-ring-click-one = Click once
# Second point, when the edge is set to a double click.
welcome-ring-click-two = Double-click
# Line under either.
welcome-ring-click-line = The ring opens in the middle of the screen.
# Second point on the open-the-menu page. Shown when the desktop has the bar, in place of the points about the edge and the clicks.
welcome-ring-menu-bar = Click the menu button
# Line under it.
welcome-ring-menu-line-bar = It's at the left end of the bar.
# Fourth point.
welcome-ring-super = Or press the Super key
# Line under it.
welcome-ring-super-line = It often has a Windows logo on it.
# Last point.
welcome-ring-close = Close it
# Line under it.
welcome-ring-close-line = Click anywhere outside it, or press Escape.
# First point on the open-the-ring page, beside a small picture of the ring with letters typed. All apps is the ring's button, as the desktop names it.
welcome-ring-type = The ring holds favourites. Type to find any app, or open All apps.
# First point on the open-the-menu page, beside a small picture of the menu with letters typed. Shown when the desktop has the bar.
welcome-ring-type-bar = Type to find an app
# Line under it.
welcome-ring-type-line-bar = The menu narrows to the apps that match. Enter opens the first.
# Point on the files page, marked on the Trash.
welcome-files-trash = The Bin
# Line under it.
welcome-files-trash-line = A deleted file is kept there until the Bin is emptied.
# Point on the software page, marked on the search box in the picture of Apps.
welcome-software-search = Search for any app
# Line under it.
welcome-software-search-line = Type a name, or browse by kind on the left.
# Point on the software page, marked on an app's install button.
welcome-software-install = One click installs it
# Line under it.
welcome-software-install-line = It installs for one person only, with no password.
# Fourth point on the administrator password page.
welcome-admin-care = Only for what was started
# Line under it.
welcome-admin-care-line = Only type it for a change asked for personally, never because a website or message says so.
# Head of the made-up password window in the picture on that page.
welcome-admin-sample-title = Administrator password
# What the made-up password window asks.
welcome-admin-sample-message = Authentication is required to install a program for everyone on the computer.
# The line under it in the made-up window.
welcome-admin-sample-note = Type the password to allow it.
# The main button of the made-up window.
welcome-admin-sample-allow = Allow
# First point on the crash reports page.
welcome-reports-anon = Anonymous
# Line under it.
welcome-reports-anon-line = A report never contains a name, an email address or the computer's name.
# Second point.
welcome-reports-private = Nothing private
# Line under it.
welcome-reports-private-line = No files, passwords or Wi-Fi names. Folder names, other names and email addresses are blanked out.
# Point on the marks page, marked on the top edge of the picture.
welcome-marks-where = Top middle of the screen
# Line under it.
welcome-marks-where-line = It stays on top of every window while a program is using something private.
# Head of the key of colours on the marks page.
welcome-marks-key = What each colour means
# Point on the snapshots page, marked on the list.
welcome-snap-back = Go back with one click
# Line under it.
welcome-snap-back-line = Puts the system back as it was at that moment.
# Point on the snapshots page, marked on the camera button.
welcome-snap-take = Take one now
# Line under it.
welcome-snap-take-line = Do it any time, before trying something new.
# Head of the column of the made-up word sheet that holds what Trindle says.
welcome-words-sheet-said = Trindle says
# Head of the column that holds the person's own words.
welcome-words-sheet-yours = Custom words
# Made-up own words in the sheet, in place of "Start using Trindle".
welcome-words-sheet-start = Start
# Made-up own words in the sheet, in place of "Install the chosen apps".
welcome-words-sheet-install = Get them all
# Made-up own words in the sheet, in place of "Close".
welcome-words-sheet-close = Finish
# What the screen reader says for the screenshot of the ring.
welcome-picture-ring-shot = The open ring. The apps are round the outside, the quick switches and the time are in the middle, and the button for every app is at the bottom. Numbers mark each part.
# Shown when the desktop has the bar, in place of the message above.
welcome-picture-ring-shot-bar = The bar along the bottom of the screen, with its menu open. The apps fill the menu, the sliders and switches are in its left column, the menu button is at the left end of the bar and the time is at the right end. Numbers mark each part.
# What the screen reader says for the moving picture of opening the ring.
welcome-picture-ring-open = A screen. The pointer moves to the very top edge and clicks, and the ring opens in the middle. Then the Super key is pressed, and the ring opens again.
# Shown when the desktop has the bar, in place of the message above.
welcome-picture-ring-open-bar = A screen with the bar along the bottom and its menu open. The pointer is on the menu button at the left end. Below the screen is the Super key, which opens the menu too.
# What the screen reader says for the screenshot of Folders.
welcome-picture-folders = Folders showing the home folder, with Documents, Downloads, Music and Pictures in it. Numbers mark each part.
# What the screen reader says for the screenshot of Apps.
welcome-picture-apps = Apps, open at Discover. There is a search box and a list of popular apps, each with an install button. Numbers mark each part.
# What the screen reader says for the screenshot of the Plugins page in Apps.
welcome-picture-plugins-shot = Apps, open at Plugins. Each plugin shows what it asks for, and has an install button.
# What the screen reader says for the screenshot of the report window.
welcome-picture-report = The Report a problem or give feedback window. It has a box for describing the problem, and a line saying what the report contains.
# What the screen reader says for the screenshot of Settings, Snapshots.
welcome-picture-snapshots = Settings, Snapshots. It shows a list of snapshots, each with a button to go back to it, and a button to take a new one. Numbers mark each part.
# What the screen reader says for the picture of the password window.
welcome-picture-admin = The administrator password window over a dimmed screen. It asks for the password to install a program for everyone.
# What the screen reader says for the picture of the marks at the top of the screen.
welcome-picture-marks = The top of a screen with three half circles hanging from the middle of the top edge, each in its own colour.
# What the screen reader says for the picture of a word sheet.
welcome-picture-sheet = A word sheet. Trindle's words are on the left, and someone's own words are on the right.
# First point on the plugins page.
welcome-plugins-in-apps = In Apps, under Plugins
# Line under it.
welcome-plugins-in-apps-line = Every plugin is tested before it is listed, and one click installs it.
# Second point on the plugins page.
welcome-plugins-allowed = Only what is allowed
# Line under it.
welcome-plugins-allowed-line = Each plugin says what it needs, and runs in its own box.
# Head of the list of plugins on offer now, read from the catalogue.
welcome-plugins-now = Available now
# Above the list of what an answer on the first page adds, for someone new to Linux.
welcome-level-adds = Adds the basics:
# Above the list for someone who has used Linux.
welcome-level-shows = Shows Trindle's own parts:
# In the card for someone who has used Trindle: where the tour is found again.
welcome-level-again = Open Welcome again from All apps.
welcome-beta-heading = Trindle beta
welcome-beta-line = Feedback is welcome.
welcome-beta-send = Report a problem or give feedback
# What the screen reader says for the picture on the Good to know card about boxes.
welcome-picture-know-boxes = Apps, Permissions. Switches that show when a program uses the network or opens files.
# What the screen reader says for the picture on the Good to know card about updates.
welcome-picture-know-updates = Apps, Updates. The Security updates switch is on, set to every day.
# What the screen reader says for the picture on the Good to know card about the ring.
welcome-picture-know-ring = The middle of the ring. Round buttons for Settings, Apps and more are above the time.
# Shown when the desktop has the bar, in place of the message above.
welcome-picture-know-ring-bar = The left end of the bar. Settings and Apps are in the list the Tools button opens.
# What the screen reader says for the picture on the Good to know card about Help.
welcome-picture-know-help = The list in Settings, with Help at the bottom.

# Title of the firewall page.
welcome-page-firewall = Firewall

# The one sentence under the firewall page's title.
welcome-sentence-firewall = Choose whether other computers can connect.

# Heading of the first point on the firewall page.
welcome-firewall-on = Blocks incoming connections

# Line under it.
welcome-firewall-on-line = Other devices on the network can't reach the computer unless it contacted them first. Browsing, updates and printers still work.

# Heading of the second point on the firewall page.
welcome-firewall-ports = Ports are closed

# Line under it.
welcome-firewall-ports-line = If other people connect to a program on the computer, such as a game server, its port must be opened in Settings, under Firewall and blocking.

# The question on the firewall page.
welcome-firewall-question = Switch on the firewall?

# Answer: switch the firewall on.
welcome-firewall-yes = Switch it on

# Answer: leave the firewall off.
welcome-firewall-no = Leave it off

# Tooltip of the two answers.
welcome-firewall-choice = The firewall

# Small note under the answers.
welcome-firewall-settings = Changeable later in Settings, under Firewall and blocking.

# Red words when the firewall could not be switched and no reason was given.
welcome-firewall-not-changed = Trindle couldn't change the firewall.

# What the firewall page's picture shows, for the screen reader.
welcome-picture-firewall = Settings, Firewall and blocking. It shows the firewall switch and an open port.

# Title of the closing step shown when the computer has no internet connection.
welcome-connect-title = Connect to the internet

# The one line under that title.
welcome-connect-line = A connection is needed for updates and new apps.

# Small button of that step that opens the network settings.
welcome-connect-choose = Network settings

# Main button of that step, that ends the tour without a connection.
welcome-connect-skip = Skip

# Shown on that step while the Wi-Fi networks nearby are being found.
welcome-wifi-looking = Looking for networks

# Shown on that step when the computer has no Wi-Fi.
welcome-wifi-none = The computer has no Wi-Fi.

# Shown on that step when Wi-Fi is switched off.
welcome-wifi-off = Wi-Fi is off.

# Button that switches Wi-Fi on.
welcome-wifi-turn-on = Turn Wi-Fi on

# Line at the bottom of that step.
welcome-wifi-cable = A network cable works too.

# Button beside a Wi-Fi network that joins it. $name is the network's name.
welcome-wifi-connect = Connect to { $name }

# Beside the spinner on a network while it is being joined.
welcome-wifi-joining = Joining

# Beside the network the computer is joined to.
welcome-wifi-connected = Connected

# The box for a Wi-Fi network's password.
welcome-wifi-password = Password

# Buttons beside the password box.
welcome-wifi-join = Join
welcome-wifi-cancel = Cancel

# Shown in red under the password box when the password was wrong.
welcome-wifi-wrong-password = Incorrect password.

# Shown in red when a network could not be joined. $name is the network's name.
welcome-wifi-failed = Couldn't join { $name }.

# Title of the second page, which asks whether the desktop has the ring or the bar.
welcome-page-style = Ring or bar
# Sentence under that title.
welcome-sentence-style = Choose one; Settings can change it later.
# Name of the first answer and what it is.
welcome-style-ring = Ring
welcome-style-ring-line = Apps in a circle, in the middle of the screen.
# Name of the second answer and what it is.
welcome-style-bar = Bar
welcome-style-bar-line = Apps in a bar along the bottom of the screen.

# Small button on the apps pages, with no connection, that opens the step asking to connect.
welcome-connect-button = Connect

# Title of the end shown when the connection was skipped.
welcome-offline-title = Not connected
# The one line under that title.
welcome-offline-line = To install apps, connect to the internet.

# Names of apps whose own names say nothing of what they do.
welcome-app-image-viewer = Image viewer
welcome-app-document-viewer = Document viewer
welcome-app-video-player = Video player
# Shown in red when a network could not be joined for this reason. $name is the network's name.
welcome-wifi-failed-timed-out = { $name }: Timed out.
# Shown in red when a network could not be joined for this reason. $name is the network's name.
welcome-wifi-failed-refused = { $name }: Rejected by the router.
# Shown in red when a network could not be joined for this reason. $name is the network's name.
welcome-wifi-failed-weak = { $name }: Signal too weak.
# At the foot of an apps page once Firefox, which is installed, has been unticked.
welcome-browser-goes = Firefox will be removed.
# The main button when taking Firefox off is all there is to do.
welcome-browser-remove = Remove Firefox
# In red at the foot when Firefox did not come off. $why is the reason, in Flatpak's words.
welcome-browser-kept = Trindle couldn't remove Firefox. { $why }
# Name in the list of what starts at login, there only while Firefox still has to be installed.
welcome-browser-login = Install Firefox
