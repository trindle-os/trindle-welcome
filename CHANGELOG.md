# Changelog

## 0.2.43

- The bar chosen in the tour at the first login comes at once. Until now it did not come at all.

## 0.2.42

- With the bar chosen, the tour's drawings show the bar's icons at the ends where they are.

## 0.2.41

- Firefox is first in the list of web browsers and, at the first login on a computer with no browser, ticked from the start.
- It goes in even when the Welcome is closed early, once there is a network, and at the next login if the computer was turned off first. It goes in once: removed later, it stays away. After ten failed tries it is given up.
- Unticked, it does not go in. If it is in already, it comes off once the browser chosen in its place is in; what was kept in it stays.
- Another browser ticked beside it means both.
- The plus beside an app becomes a tick once the app is chosen.
- The pages that offer apps say that the apps are Flatpaks from Flathub.
- Sentences that were not true are mended: where Settings and Apps are on the bar, where to see what each app can use, and what removing an app leaves behind. A wrong Wi-Fi password reads "Incorrect password."

## 0.2.40

- The window no longer shows a version in its corner: only apps do.
- Where Flatpak is not installed, the pages that offer apps show one card that says so, with a switch that turns it on behind the administrator's password. No app is offered that could not be installed.
- A web browser installed from the Welcome is added to Favourites, so it shows in the ring and the bar. It is added once: taken off, it stays off.
- The page about opening the ring or the menu shows finding an app by typing first, with a small picture of it. With the ring it also says that the ring holds favourites and names All apps.
- That page sets its points close together from the top, so all of them fit the smallest window.
- The firewall choice asks for the administrator's password only for the person's own press, as the Flatpak switch does.

## 0.2.39

- Help 0.9.1-beta.5.22 is the one pinned.

## 0.2.38

- Help 0.9.1-beta.5.21 is the one pinned.

## 0.2.37

- Help 0.9.1-beta.5.20 is the one pinned.

## 0.2.36

- Help 0.9.1-beta.5.19 is the one pinned.

## 0.2.35

- Help 0.9.1-beta.5.18 is the one pinned.

## 0.2.34

- Help 0.9.1-beta.5.17 is the one pinned.

## 0.2.33

- The key to the dots uses the same words as Trindle, and a test holds them against Help.

## 0.2.32

- Built on the toolkit whose copies mask folders as files and add very large sizes without overflow.

## 0.2.31

- The package carries the licence notices of every library built in, a Debian changelog and a short copyright that points at the GPL on the system.

## 0.2.30

- The Help window it opens explains the new server card messages, an archive that unpacks to far more than its size should, the clicking aid after an update and the security chip's tighter checks.
- Built with the toolkit release whose Bin and start-up check are safer.

## 0.2.29

- The Next button is one page gap above the version, kept by the style sheet's sizes, at every scale and window size.
- Enter in the Wi-Fi password box joins the network after a wrong password and after leaving the step and coming back, and is tested through the window's keys.

## 0.2.28

- Keys held down as the window opens no longer type into it.

## 0.2.27

- The Wi-Fi password is handled more safely.
- The Next button keeps clear space from the version under it, on every page.
- An impossible download size no longer stops Welcome.
- Enter joins the network once its password is typed, also after leaving the step and coming back. It no longer skips the connection or installs apps unless that button is chosen.

## 0.2.26

- The pictures show Folders, Apps, Settings and the report window as they look now.

## 0.2.25

- Skipping the connection says what it takes to install apps, and no longer says there are none: the tour can be opened again with apps installed.
- The crash report question names the card in Settings where the answer is changed: Problem reports.
- A Wi-Fi network that could not be joined never takes a saved network with it.

## 0.2.24

- The icon set chosen in Settings is followed on a computer without Flatpak.

## 0.2.23

- The words on screen follow the usual desktop terms, in every language.
- A network that fails because of this computer's own Wi-Fi security program no longer says the router refused it.
- The tests keep to a scratch home folder, so none touches the settings of the person running them.

## 0.2.22

- The version lies over the page in the bottom right corner, so no window is bigger for it.

## 0.2.21

- Every window shows the Welcome's version in its bottom right corner, in every language.
- A network that could not be joined says why in short words (Timed out, Router refused, Signal too weak), with its name.
- A test walks every page with the bar chosen and fails if one names only the ring.

## 0.2.20

- A second page offers the ring or the bar and keeps the choice where Settings does.
- With no connection, going on to the apps shows the connect page every time, and the apps pages have a Connect button.
- Skipping the connection ends the tour, saying there is no browser or other apps yet.
- Loupe, Papers and Celluloid are shown as Image viewer, Document viewer and Video player, in every language.

## 0.2.19

- The report window is called "Report a problem or give feedback" everywhere: the first page button and the picture note say so, in every language.

## 0.2.18

- Builds on the final beta 5 toolkit and Help, with rustc 1.98.1 named in rust-toolchain.toml. Nothing on screen changed.
- No test reads the real clock; a check over every test keeps it so.

## 0.2.17

- The first page says in large letters that Trindle is a beta, asks for feedback, and has a Send feedback button, its words beside the icon, that opens the report window, in every language.

## 0.2.16

- Builds on the beta 5 toolkit and Help. Nothing on screen changed.

## 0.2.15

- On-screen wording is professional: Incorrect password replaces Wrong password, and the report lines say a problem occurs instead of something going wrong, in every language.

## 0.2.14

- Translator comments in every language say bar, and one old page name in them is gone. No words on screen changed.

## 0.2.13

- The bar is called Bar, not Bottom bar.

## 0.2.12

- With the bottom bar chosen, the tour teaches the bar and its menu in place of the ring: the first page, the page about opening the menu, the line after apps go in and the Good to know card, with pictures drawn for the bar. With the ring nothing changes.
- With the bar, closing the first tour starts nothing, as `trindle-ring` would open the bar's menu, which stays shut at login.

## 0.2.11

- Built on the Toolkit commit e56238b, with its plainer words.
- The English words and the package description no longer say you, your, we, our, this or these; a test keeps them out.
- The minimum Rust is 1.89, the Toolkit's own.

## 0.2.10

- Offline, the step before the apps lists the Wi-Fi networks nearby, strongest first, and joins one right there: a password box opens under the network, a spinner shows while it joins, a wrong password is said in red and asked again, and once joined the apps come next. With no Wi-Fi, or Wi-Fi off, it says so, offers to turn Wi-Fi on and says a cable works too.
- The first page gives each of its three answers a large picture of the same size, filling the room under them.

## 0.2.9

- The apps page gets its icons when the internet comes after Welcome has opened, instead of keeping letters until Welcome is opened again.

## 0.2.7

- Built on Trindle Toolkit 0.9.1-beta.4 and Help 0.9.1-beta.4, the same as Trindle beta 4, from the pinned sources alone, so the program holds no path of the computer that built it.

## 0.2.6

- American English: share/lang/en-US holds only the lines that differ from British English (color, catalog); everything else falls back to English. Tests check it has no British forms, only keys English has, and a line for every British form.

## 0.2.5

- Plain English: shorter lines on the administrator password, plugins and crash reports pages, so each page fits the smallest window.

## 0.2.4

- Every word copied from Trindle now has a `welcome-` key of its own, so the Welcome can never override Trindle's newer words (for example "Local network in use").

## 0.2.2

- The tour asks whether to switch the firewall on and says ports are then closed.
- Built with the public Toolkit 7a039de and Help eca15fa.
- The tour's words brought up to date in all 14 languages.

## 0.2.1

- Good to know: each card shows a screenshot of where the thing is.

## 0.2.0

- Every page rebuilt: a large picture on the left and numbered points on the right, with the numbers marked on the picture.
- Real screenshots of the ring, Folders, Apps, Plugins, Snapshots and the report window, carried in the program.
- Open the ring says one click or a double click, as the edge is set.
- Crash reports show Yes until the person says No, and say plainly that a report is anonymous.
- The in-use marks are shown as half circles at the top middle of the screen.
- Icons always draw, even before Trindle has set the icon theme.

## 0.1.0

First release as a repository of its own, split out of Trindle with no change to the pages.
