# Words the Welcome needs that Trindle also has, kept under welcome- names so the two packages never share a key.
welcome-common-in-use-microphone = Microphone in use
# Line on pointing at the dots, and its screen reader name, when programs use the microphone. { $who } is the programs' names.
welcome-common-in-use-microphone-by = Microphone in use by { $who }
# Screen reader name of the camera dot and its row, and the line shown on pointing at the dots, when no program is named.
welcome-common-in-use-camera = Camera in use
# Line on pointing at the dots, and its screen reader name, when programs use the camera. { $who } is the programs' names.
welcome-common-in-use-camera-by = Camera in use by { $who }
# Screen reader name of the screen dot and its row, and the line shown on pointing at the dots, when no program is named.
welcome-common-in-use-screen = Screen being recorded
# Line on pointing at the dots, and its screen reader name, when programs record the screen. { $who } is the programs' names.
welcome-common-in-use-screen-by = Screen being recorded by { $who }
# Screen reader name of the input dot and its row, and the line shown on pointing at the dots, when no program is named: the mouse and keyboard are in another program's hands.
welcome-common-in-use-input = Another program is using the mouse and keyboard
# Line on pointing at the dots, and its screen reader name, when programs have taken the mouse and keyboard. { $who } is the programs' names.
welcome-common-in-use-input-by = { $who } is using the keyboard and mouse
# Screen reader name of the copied files dot and its row, and the line shown on pointing at the dots, when no program is named.
welcome-common-in-use-files = A program is reading the copied files
# Line on pointing at the dots, and its screen reader name, when programs read the files the person just copied. { $who } is the programs' names.
welcome-common-in-use-files-by = { $who } is reading the copied files

# The ring's who-is-using-what row while a plugin reaches devices on the home network.
welcome-common-in-use-home-network = Home network in use

# The same with the plugin's name.
welcome-common-in-use-home-network-by = Home network in use by { $who }

# The ring's who-is-using-what row while a plugin uses scanners and USB devices.
welcome-common-in-use-usb = Scanners and USB devices in use

# The same with the plugin's name.
welcome-common-in-use-usb-by = Scanners and USB devices in use by { $who }
# Line on pointing at the dots when the microphone is switched off and the program listening hears nothing.
welcome-settings-common-and = { $rest } and { $last }
# What goes between names in a list, before the last two.
welcome-settings-common-list-comma = { ", " }

## The picture of the ring (src/settings/pictures.rs)

# Spoken name of the picture of the ring opening on a small screen.
welcome-store-catalogue-unreadable = Trindle couldn't read the catalogue. { $why }
# Red words when Flathub's list of apps could not be fetched. { $why } is what Flatpak said.
welcome-store-catalogue-not-fetched = Trindle couldn't get the list of apps from Flathub. Check the internet connection. { $why }

## Dropping a file on the window (src/store/dropped.rs)

# Red words under the search box when nothing that was dropped on the window is a kind Apps takes.
welcome-store-left-minute = about a minute left
# How long is left, in minutes.
welcome-store-left-minutes = about { $n } minutes left
# How long is left, in hours.
welcome-store-left-hours =
    { $n ->
        [one] about 1 hour left
       *[other] about { $n } hours left
    }

## Where a download came from (src/store/origin.rs)

# Credit under a package's page for the list its site was checked against.
# Small line in the window's bottom right corner: the Welcome's version. $version is the number.
welcome-common-version = Version { $version }
