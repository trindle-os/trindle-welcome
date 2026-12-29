
# machine translated (Swahili), not yet reviewed by a person.

# Name of the welcome window, and the title of its first page.
welcome-title = Karibu kwenye Trindle

# Title of the second page, about opening the ring.
welcome-page-ring = Fungua duara
# Shown when the desktop has the bar, in place of the title above: the page about opening the menu.
welcome-page-ring-bar = Fungua menyu

# Title of the third page, where the first apps are picked.
welcome-page-apps = Chagua programu

# Title of the fourth page, where more apps are picked.
welcome-page-more-apps = Zaidi za kuchagua

# Title of the fifth page, about plugins.
welcome-page-plugins = Programu jalizi huongeza zaidi

# Title of the sixth page, about crash reports.
welcome-page-reports = Saidia kurekebisha Trindle

# Title of the last page, with a few things worth knowing.
welcome-page-know = Taarifa muhimu

# Sentence under the title of the first page.
welcome-sentence-hello = Kila kitu kinachohitajika kiko katika mduara mmoja, unaoitwa duara.
# Shown when the desktop has the bar, in place of the sentence above.
welcome-sentence-hello-bar = Kila kitu kinachohitajika kiko kwenye upau au kwenye menyu yake.

# Sentence under the title of the third page.
welcome-sentence-apps = Programu zilizo hapa ni Flatpak kutoka Flathub.

# Sentence under the title of the fourth page.
welcome-sentence-more-apps = Programu zilizo hapa ni Flatpak kutoka Flathub.

# Sentence under the title of the fifth page.
welcome-sentence-plugins = Programu jalizi ni nyongeza kutoka Programu, na zinaweza kufanya tu kile kinachoruhusiwa.

# Sentence under the title of the last page.
welcome-sentence-know = Mambo machache yanayofanya Trindle kuwa tofauti.

# Top right of every page: where the person is in the tour.
welcome-step = Hatua { $n } kati ya { $total }

# Read out by the screen reader when a page opens: its title, where it is in the tour, then its sentence.
welcome-page-spoken = { $title }. Hatua { $n } kati ya { $total }. { $sentence }

# Note written in the file that marks the tour as seen (welcome-done in the settings folder).
welcome-done-file-note = Ziara ya Karibu imeonekana, na hufunguliwa kutoka Programu zote. Futa faili ili kuiona tena wakati wa kuingia kunakofuata.

# Name of the round button at the foot that closes the tour.
welcome-close = Funga

# Name of the round button at the foot that goes to the page before.
welcome-back = Rudi nyuma

# Name of the main button at the foot of most pages, that goes to the next page.
welcome-next = Endelea

# Name of the main button at the foot of the apps page once some are picked.
welcome-install = Sakinisha programu zilizochaguliwa

# Name of the main button at the foot of the last page, that ends the tour.
welcome-start = Anza kutumia Trindle

# Foot of the apps pages while the computer is offline.
welcome-offline = Unganisha na intaneti ili kusakinisha programu.

# Name of the round button at the foot that installs the failed apps again.
welcome-retry = Jaribu tena

# Foot while apps are going in: their names.
welcome-installing = Inasakinisha { $names }.

# Foot while apps are going in: their names, then how long is left.
welcome-installing-left = Inasakinisha { $names }, { $left }.

# Foot after apps went in: they are in the ring now.
welcome-installed =
    { $n ->
        [one] { $names } iko kwenye duara sasa.
       *[other] { $names } ziko kwenye duara sasa.
    }
# Foot after apps went in: they are in the menu now. Shown when the desktop has the bar, in place of the message above.
welcome-installed-bar =
    { $n ->
        [one] { $names } iko kwenye menyu sasa.
       *[other] { $names } ziko kwenye menyu sasa.
    }

# Red line at the foot when the apps could not be installed, with what Flatpak said.
welcome-failed = Trindle haikuweza kusakinisha programu. { $why }

# Said when Flatpak gave no reason for the apps not going in.
welcome-flatpak-refused = Flatpak haikuzisakinisha.

# Foot of the apps pages: the apps picked so far.
welcome-chosen = Zilizochaguliwa: { $names }.

# Names of apps when there are more than three: the first two, then how many others.
welcome-named-more = { $first }, { $second } na { $more } zaidi

# Head of a card of apps: web browsers.
welcome-kind-browser = Kivinjari cha wavuti

# Head of a card of apps: email programs.
welcome-kind-email = Barua pepe

# Head of a card of apps: chat programs.
welcome-kind-chat = Mazungumzo

# Head of a card of apps: office programs.
welcome-kind-office = Ofisi

# Head of a card of apps: music and video players.
welcome-kind-media = Muziki na video

# Head of a card of apps: pictures and drawing.
welcome-kind-pictures = Picha na michoro

# Head of a card of apps: notes and passwords.
welcome-kind-notes = Maelezo na nywila

# Head of a card of apps: PDF readers and games.
welcome-kind-pdf = PDF na michezo

# Shown in a card of apps when none of them is on Flathub.
welcome-kind-empty = Hakuna iliyo kwenye Flathub kwa sasa.

# Beside an app that has been installed.
welcome-app-installed = Imesakinishwa

welcome-flatpak-off = Flatpak imezimwa
welcome-flatpak-needed = Programu kwenye ukurasa huu zinahitaji Flatpak.
welcome-flatpak-switch = Flatpak
welcome-flatpak-not-on = Flatpak haikuwashwa.
# Beside an app that is going in now.
welcome-app-installing = Inasakinishwa

# Name of the round button on an app's row that picks it, once picked.
welcome-app-picked = { $name }, imechaguliwa

# Name of the round button on an app's row that picks it.
welcome-app-pick = Chagua { $name }

# Head of the card that lists the plugins on offer.
welcome-plugins-card = Programu jalizi

# Name of the button that opens Apps at its Plugins page.
welcome-plugins-open = Fungua programu jalizi kwenye Programu

# Said in the plugins card while there are none to show.
welcome-plugins-none = Programu jalizi zilizopo ziko kwenye Programu.

# The one question about crash reports.
welcome-reports-question = Tuma ripoti tatizo linapotokea, ili kusaidia kurekebisha Trindle? Ripoti huonyeshwa kwanza kila mara.

# Second note under the question about crash reports.
welcome-reports-settings = Hubadilishwa kwenye Mipangilio, chini ya Ripoti za matatizo.

# The answer that turns crash reports off.
welcome-reports-no = Hapana

# The answer that turns crash reports on.
welcome-reports-yes = Ndiyo, kagua kwanza

# Name the screen reader gives to the choice between the two answers.
welcome-reports-choice = Tuma ripoti tatizo linapotokea

# Head of a card on the last page.
welcome-know-boxes = Programu hufanya kazi kwenye masanduku yake

# Line in that card.
welcome-know-boxes-line = Ruhusa katika Programu huonyesha kile ambacho kila programu inaweza kutumia.

# Head of a card on the last page.
welcome-know-updates = Masasisho ya usalama hujisakinisha yenyewe

# Line in that card.
welcome-know-updates-line = Husakinishwa kila siku bila kuuliza. Masasisho mengine husubiri kusakinishwa.

# Head of a card on the last page.
welcome-know-ring = Mipangilio na Programu ziko kwenye duara
# Head of a card on the last page. Shown when the desktop has the bar, in place of the head above.
welcome-know-ring-bar = Mipangilio na Programu ziko kwenye upau

# Line in that card.
welcome-know-ring-line = Ziko katikati ya duara, juu ya saa.
# Line in that card. Shown when the desktop has the bar, in place of the line above.
welcome-know-ring-line-bar = Ziko kwenye orodha ya Zana, upande wa kushoto.

# Head of a card on the last page.
welcome-know-help = Msaada uko kwenye Mipangilio

# Line in that card.
welcome-know-help-line = Fungua ziara tena kutoka Programu zote, inapoitwa Karibu.

# Title of the first page, which asks how much the person knows.
welcome-page-level = Kiwango cha uzoefu

# Sentence under that title.
welcome-sentence-level = Chagua kilicho karibu zaidi, na ziara huruka kinachojulikana tayari.

# Name of the answer for someone who has not used Linux.
welcome-level-new = Mgeni wa Linux

# Line in that answer's card.
welcome-level-new-line = Kila ukurasa, pamoja na jinsi kompyuta yoyote ya Linux inavyofanya kazi.

# Name of the answer for someone who has used Linux.
welcome-level-linux = Nimewahi kutumia Linux

# Line in that answer's card.
welcome-level-linux-line = Ni vya Trindle tu. Misingi ya Linux inarukwa.

# Name of the answer for someone who has used Trindle.
welcome-level-trindle = Nimewahi kutumia Trindle

# Line in that answer's card.
welcome-level-trindle-line = Inafunga ziara sasa na haitaionyesha tena.

# Title of the page about files and folders.
welcome-page-files = Faili

# Sentence under that title.
welcome-sentence-files = Faili zote ziko kwenye folda ya nyumbani.

# Title of the page about getting software.
welcome-page-software = Kupata programu

# Sentence under that title.
welcome-sentence-software = Programu hutoka Programu, si kwenye faili za usanidi zilizopakuliwa kutoka wavuti.

# Title of the page about the administrator password.
# SAFETY: needs a human review before it ships
welcome-page-admin = Nenosiri la msimamizi

# Sentence under that title.
welcome-sentence-admin = Kabla ya mabadiliko kuathiri kompyuta nzima, nenosiri huombwa.

# Title of the page about snapshots.
welcome-page-snapshots = Picha za mfumo

# Sentence under that title.
welcome-sentence-snapshots = Trindle huhifadhi nakala za mfumo, hivyo sasisho linaweza kutenguliwa.

# Title of the page about the person's own words.
welcome-page-words = Maneno maalum

# Sentence under that title.
welcome-sentence-words = Badilisha neno lolote ambalo Trindle inaonyesha, au ongeza lugha nyingine.

# Head of a card on the files page.
welcome-files-home = Folda ya nyumbani

# Line in that card.
welcome-files-home-line = Nyaraka, Vipakuliwa na Picha viko ndani yake. Folders hufunguka hapo.

# Head of a card on the files page.
welcome-files-drives = Hakuna herufi za diski

# Line in that card.
welcome-files-drives-line = Kijiti cha USB au diski nyingine huonekana kwenye Folders kinapochomekwa.

# Head of a card on the files page.
welcome-files-hidden = Faili zilizofichwa

# Line in that card.
welcome-files-hidden-line = Faili na folda zenye jina linaloanza na nukta, kama .config, zimefichwa. Hushikilia mipangilio ya programu.

# Head of a card on the software page.
welcome-software-exe = Hakuna faili za usanidi

# Line in that card.
welcome-software-exe-line = Faili za usanidi za Windows, zinazoishia .exe, hazifanyi kazi hapa. Tafuta programu kwenye Programu badala yake.

# Head of a card on the software page.
welcome-software-updates = Masasisho mahali pamoja

# Line in that card.
welcome-software-updates-line = Programu na Mipangilio huweka kila kitu kipya, kwa hiyo hakuna programu inayohitaji kisasishaji chake.

# Head of a card on the administrator password page.
# SAFETY: needs a human review before it ships
welcome-admin-why = Kwa nini huuliza

# Line in that card.
# SAFETY: needs a human review before it ships
welcome-admin-why-line = Kusakinisha kitu kwa kila mtu, au kubadilisha diski, huathiri kila mtumiaji. Kwa hiyo kompyuta huuliza nenosiri kwanza.

# Head of a card on the administrator password page.
# SAFETY: needs a human review before it ships
welcome-admin-who = Nenosiri la nani

# Line in that card.
welcome-admin-who-line = Nenosiri la msimamizi, kwa kawaida lile linalotumika kuingia.

# Head of a card on the administrator password page.
# SAFETY: needs a human review before it ships
welcome-admin-not = Wakati haliulizi

# Line in that card.
welcome-admin-not-line = Halihitajiki kwa programu zilizosakinishwa kwa mtu mmoja tu, wala kwa faili binafsi.

# Head of a card on the snapshots page.
welcome-snap-taken = Huchukuliwa kiotomatiki

# Line in that card.
welcome-snap-taken-line = Kwenye mfumo wa Btrfs, Trindle huchukua picha ya mfumo kabla na baada ya kila mabadiliko ya programu.

# Head of a card on the snapshots page.
welcome-snap-boot = Ikishindwa kuanza

# Line in that card.
welcome-snap-boot-line = Chagua picha za mfumo za Trindle kwenye menyu ya kuwasha, kisha picha ya mfumo.

# Head of a card on the custom words page.
welcome-words-change = Badilisha neno

# Line in that card.
welcome-words-change-line = Tafuta neno lolote Trindle inaloonyesha na uandike mbadala. Kwa mfano, badilisha "Bofya hapa kufungua faili" kuwa "Ifungue, brew".

# Head of a card on the custom words page.
welcome-words-share = Shiriki karatasi

# Line in that card.
welcome-words-share-line = Hamisha maneno kwenye faili, au leta faili kutoka kwa rafiki. Trindle huikagua kabla ya kuitumia.

# Head of a card on the custom words page.
welcome-words-all = Kila programu kwa wakati mmoja

# Line in that card.
welcome-words-all-line = Trindle yote husoma maneno yake kutoka mahali pamoja, kwa hiyo badiliko moja huonekana kila mahali.

# Line under the cards on the custom words page, saying where it is done.
welcome-words-where = Yako kwenye Mipangilio, chini ya Eneo na lugha. Msaada unaeleza hatua kwa hatua.

# Name of the round button that opens that Settings page.
welcome-words-open = Fungua Eneo na lugha

# Sentence under the title of the open-the-ring page, when one click at the edge opens it.
welcome-sentence-ring-one = Sukuma kielekezi kwenye ukingo wowote wa skrini na ubofye mara moja.

# Sentence under the title of the open-the-ring page, when the edge is set to a double click.
welcome-sentence-ring-two = Sukuma kielekezi kwenye ukingo wowote wa skrini na ubofye mara mbili.
# Sentence under the title of the open-the-menu page. Shown when the desktop has the bar, in place of the two sentences above.
welcome-sentence-ring-bar = Bofya kitufe cha menyu upande wa kushoto wa upau.

# Sentence under the title of the crash reports page.
welcome-sentence-reports-plain = Ripoti hazina majina, na kila moja husaidia kurekebisha tatizo.

# Title of the page about the half circles at the top of the screen that show what is in use.
welcome-page-marks = Alama za juu

# Sentence under that title.
welcome-sentence-marks = Nusu duara juu inamaanisha programu inatumia kitu cha faragha.

# Under each answer on the first page: how many pages that answer shows.
welcome-level-pages =
    { $n ->
        [one] Ukurasa mmoja
       *[other] Kurasa { $n }
    }

# Under the answer for someone who has used Trindle.
welcome-level-closes = Hufunga ziara

# First point on the ring page, marked on the picture: the apps round the outside.
welcome-hello-apps = Programu

# Line under it.
welcome-hello-apps-line = Ziko kuzunguka nje. Bofya kulia kwenye moja ili iendelee kukaa hapo.
# Shown when the desktop has the bar, in place of the line above: the apps are in the menu, and keeping one puts it on the bar.
welcome-hello-apps-line-bar = Ziko kwenye menyu. Bofya kulia kwenye moja ili ibaki kwenye upau.

# Second point: the round buttons in the middle.
welcome-hello-switches = Swichi za haraka

# Line under it.
welcome-hello-switches-line = Sauti, Wi-Fi, Bluetooth na zaidi. Kila moja inahitaji kubofya mara moja.
# Second point on the first page, marked on the picture. Shown when the desktop has the bar, in place of the head of the quick switches: the sliders and switches in the menu's left column.
welcome-hello-switches-bar = Vitelezi na swichi
# Line under it. Shown when the desktop has the bar, in place of the line above.
welcome-hello-switches-line-bar = Vitelezi vya sauti na mwangaza, swichi za maikrofoni, Bluetooth na Wi-Fi.

# Third point: the clock.
welcome-hello-time = Saa na tarehe

# Line under it.
welcome-hello-time-line = Iko katikati kila wakati.
# Shown when the desktop has the bar, in place of the line above.
welcome-hello-time-line-bar = Iko upande wa kulia wa upau.

# Fourth point: the button at the bottom of the middle that lists every app.
welcome-hello-all = Kila programu

# Line under it.
welcome-hello-all-line = Kitufe cha chini huonyesha zote.
# Shown when the desktop has the bar, in place of the line above.
welcome-hello-all-line-bar = Kitufe cha menyu upande wa kushoto wa upau huonyesha zote.

# First point on the open-the-ring page.
welcome-ring-edge = Sukuma kwenye ukingo

# Line under it.
welcome-ring-edge-line = Ukingo wowote unafaa, hata dirisha likijaza skrini.

# Second point, when one click opens the ring.
welcome-ring-click-one = Bofya mara moja

# Second point, when the edge is set to a double click.
welcome-ring-click-two = Bofya mara mbili

# Line under either.
welcome-ring-click-line = Duara hufunguka katikati ya skrini.
# Second point on the open-the-menu page. Shown when the desktop has the bar, in place of the points about the edge and the clicks.
welcome-ring-menu-bar = Bofya kitufe cha menyu
# Line under it.
welcome-ring-menu-line-bar = Kiko upande wa kushoto wa upau.

# Fourth point.
welcome-ring-super = Au bonyeza kitufe cha Super

# Line under it.
welcome-ring-super-line = Mara nyingi kina nembo ya Windows.

# Last point.
welcome-ring-close = Lifunge

# Line under it.
welcome-ring-close-line = Bofya popote nje yake, au bonyeza Escape.
# First point on the open-the-ring page, beside a small picture of the ring with letters typed. All apps is the ring's button, as the desktop names it.
welcome-ring-type = Duara lina vipendwa. Andika ili kupata programu yoyote, au fungua Programu zote.
# First point on the open-the-menu page, beside a small picture of the menu with letters typed. Shown when the desktop has the bar.
welcome-ring-type-bar = Andika ili kupata programu
# Line under it.
welcome-ring-type-line-bar = Menyu hupunguka hadi programu zinazolingana. Enter hufungua ya kwanza.

# Point on the files page, marked on the Trash.
welcome-files-trash = Tupio

# Line under it.
welcome-files-trash-line = Faili iliyofutwa huhifadhiwa hapo hadi pipa la taka lifutwe.

# Point on the software page, marked on the search box in the picture of Apps.
welcome-software-search = Tafuta programu yoyote

# Line under it.
welcome-software-search-line = Andika jina, au vinjari kwa aina upande wa kushoto.

# Point on the software page, marked on an app's install button.
welcome-software-install = Kubofya mara moja kunaisakinisha

# Line under it.
welcome-software-install-line = Husakinishwa kwa mtu mmoja tu, bila nenosiri.

# Fourth point on the administrator password page.
welcome-admin-care = Kwa kilichoanzishwa tu

# Line under it.
welcome-admin-care-line = Liandike tu kwa mabadiliko yaliyoombwa binafsi, kamwe si kwa sababu tovuti au ujumbe unasema hivyo.

# Head of the made-up password window in the picture on that page.
welcome-admin-sample-title = Nenosiri la msimamizi

# What the made-up password window asks.
welcome-admin-sample-message = Uthibitishaji unahitajika ili kusakinisha programu kwa kila mtumiaji wa kompyuta.

# The line under it in the made-up window.
welcome-admin-sample-note = Andika nenosiri ili kuruhusu.

# The main button of the made-up window.
welcome-admin-sample-allow = Ruhusu

# First point on the crash reports page.
welcome-reports-anon = Bila jina

# Line under it.
welcome-reports-anon-line = Ripoti haina kamwe jina, anwani ya barua pepe wala jina la kompyuta.

# Second point.
welcome-reports-private = Hakuna cha faragha

# Line under it.
welcome-reports-private-line = Hakuna faili, nywila wala majina ya Wi-Fi. Majina ya folda, majina mengine na anwani za barua pepe huondolewa.

# Point on the marks page, marked on the top edge of the picture.
welcome-marks-where = Juu katikati ya skrini

# Line under it.
welcome-marks-where-line = Hukaa juu ya kila dirisha programu inapotumia kitu cha faragha.

# Head of the key of colours on the marks page.
welcome-marks-key = Maana ya kila rangi

# Point on the snapshots page, marked on the list.
welcome-snap-back = Rudi nyuma kwa kubofya mara moja

# Line under it.
welcome-snap-back-line = Hurudisha mfumo kama ulivyokuwa wakati huo.

# Point on the snapshots page, marked on the camera button.
welcome-snap-take = Chukua sasa

# Line under it.
welcome-snap-take-line = Fanya hivyo wakati wowote, kabla ya kujaribu kitu kipya.

# Head of the column of the made-up word sheet that holds what Trindle says.
welcome-words-sheet-said = Trindle inasema

# Head of the column that holds the person's own words.
welcome-words-sheet-yours = Maneno maalum

# Made-up own words in the sheet, in place of "Start using Trindle".
welcome-words-sheet-start = Anza

# Made-up own words in the sheet, in place of "Install the chosen apps".
welcome-words-sheet-install = Zipate zote

# Made-up own words in the sheet, in place of "Close".
welcome-words-sheet-close = Maliza

# What the screen reader says for the screenshot of the ring.
welcome-picture-ring-shot = Duara likiwa wazi. Programu ziko kuzunguka nje, swichi za haraka na saa ziko katikati, na kitufe cha programu zote kiko chini. Nambari zinaonyesha kila sehemu.
# Shown when the desktop has the bar, in place of the message above.
welcome-picture-ring-shot-bar = Upau kando ya chini ya skrini, menyu yake ikiwa wazi. Programu zinajaza menyu, vitelezi na swichi ziko kwenye safu yake ya kushoto, kitufe cha menyu kiko upande wa kushoto wa upau na saa iko upande wa kulia. Nambari zinaonyesha kila sehemu.

# What the screen reader says for the moving picture of opening the ring.
welcome-picture-ring-open = Skrini. Kielekezi kinaenda kwenye ukingo wa juu kabisa na kubofya, na duara hufunguka katikati. Kisha kitufe cha Super kinabonyezwa, na duara hufunguka tena.
# Shown when the desktop has the bar, in place of the message above.
welcome-picture-ring-open-bar = Skrini yenye upau kando ya chini na menyu yake ikiwa wazi. Kielekezi kiko kwenye kitufe cha menyu upande wa kushoto. Chini ya skrini ni kitufe cha Super, ambacho pia hufungua menyu.

# What the screen reader says for the screenshot of Folders.
welcome-picture-folders = Folda zikionyesha folda ya nyumbani, yenye Nyaraka, Vipakuliwa, Muziki na Picha ndani yake. Nambari zinaonyesha kila sehemu.

# What the screen reader says for the screenshot of Apps.
welcome-picture-apps = Programu, zikiwa wazi kwenye Gundua. Kuna kisanduku cha kutafuta na orodha ya programu maarufu, kila moja ikiwa na kitufe cha kusakinisha. Nambari zinaonyesha kila sehemu.

# What the screen reader says for the screenshot of the Plugins page in Apps.
welcome-picture-plugins-shot = Programu, zikiwa wazi kwenye Programu jalizi. Kila programu jalizi inaonyesha inachoomba, na ina kitufe cha kusakinisha.

# What the screen reader says for the screenshot of the report window.
welcome-picture-report = Dirisha la Ripoti tatizo au toa maoni. Lina kisanduku cha kueleza tatizo, na mstari unaosema ripoti ina nini.

# What the screen reader says for the screenshot of Settings, Snapshots.
welcome-picture-snapshots = Mipangilio, Picha za mfumo. Inaonyesha orodha ya picha za mfumo, kila moja ikiwa na kitufe cha kurudi kwake, na kitufe cha kuchukua mpya. Nambari zinaonyesha kila sehemu.

# What the screen reader says for the picture of the password window.
welcome-picture-admin = Dirisha la nenosiri la msimamizi juu ya skrini iliyofifishwa, likiomba nenosiri ili kusakinisha programu kwa kila mtu.

# What the screen reader says for the picture of the marks at the top of the screen.
welcome-picture-marks = Sehemu ya juu ya skrini ikiwa na nusu duara tatu zinazoning'inia kutoka katikati ya ukingo wa juu, kila moja kwa rangi yake.

# What the screen reader says for the picture of a word sheet.
welcome-picture-sheet = Karatasi ya maneno. Maneno ya Trindle yako upande wa kushoto, na maneno ya mtu mwenyewe yako upande wa kulia.

# First point on the plugins page.
welcome-plugins-in-apps = Kwenye Programu, chini ya Programu jalizi

# Line under it.
welcome-plugins-in-apps-line = Kila programu jalizi hujaribiwa kabla ya kuorodheshwa, na kubofya mara moja kunaisakinisha.

# Second point on the plugins page.
welcome-plugins-allowed = Kinachoruhusiwa tu

# Line under it.
welcome-plugins-allowed-line = Kila programu jalizi inasema inachohitaji, na hufanya kazi kwenye sanduku lake.

# Head of the list of plugins on offer now, read from the catalogue.
welcome-plugins-now = Zinazopatikana sasa

# Above the list of what an answer on the first page adds, for someone new to Linux.
welcome-level-adds = Huongeza misingi:

# Above the list for someone who has used Linux.
welcome-level-shows = Huonyesha sehemu za Trindle yenyewe:

# In the card for someone who has used Trindle: where the tour is found again.
welcome-level-again = Fungua Karibu tena kutoka Programu zote.
welcome-beta-heading = Trindle beta
welcome-beta-line = Maoni yako yanakaribishwa sana.
welcome-beta-send = Ripoti tatizo au toa maoni

# What the screen reader says for the picture on the Good to know card about boxes.
welcome-picture-know-boxes = Programu, Ruhusa. Swichi zinazoonyesha programu inapotumia mtandao au kufungua faili.

# What the screen reader says for the picture on the Good to know card about updates.
welcome-picture-know-updates = Programu, Masasisho. Swichi ya Masasisho ya usalama imewashwa, ikiwekwa kila siku.

# What the screen reader says for the picture on the Good to know card about the ring.
welcome-picture-know-ring = Katikati ya duara. Vitufe vya mviringo vya Mipangilio, Programu na zaidi viko juu ya saa.
# Shown when the desktop has the bar, in place of the message above.
welcome-picture-know-ring-bar = Upande wa kushoto wa upau. Mipangilio na Programu ziko kwenye orodha inayofunguliwa na kitufe cha Zana.

# What the screen reader says for the picture on the Good to know card about Help.
welcome-picture-know-help = Orodha kwenye Mipangilio, ikiwa na Msaada chini.

# Title of the firewall page.
welcome-page-firewall = Ngome ya moto

# The one sentence under the firewall page's title.
welcome-sentence-firewall = Chagua kama kompyuta nyingine zinaweza kuunganishwa.

# Heading of the first point on the firewall page.
welcome-firewall-on = Huzuia miunganisho inayoingia

# Line under it.
welcome-firewall-on-line = Vifaa vingine kwenye mtandao haviwezi kufikia kompyuta isipokuwa yenyewe iliwasiliana navyo kwanza. Kuvinjari, masasisho na vichapishi bado hufanya kazi.

# Heading of the second point on the firewall page.
welcome-firewall-ports = Milango imefungwa

# Line under it.
welcome-firewall-ports-line = Ikiwa watu wengine wanaunganisha kwenye programu iliyo kwenye kompyuta, kama seva ya mchezo, mlango wake lazima ufunguliwe kwenye Mipangilio, chini ya Ngome ya moto na kuzuia.

# The question on the firewall page.
welcome-firewall-question = Uwashe ngome ya moto?

# Answer: switch the firewall on.
welcome-firewall-yes = Iwashe

# Answer: leave the firewall off.
welcome-firewall-no = Iache imezimwa

# Tooltip of the two answers.
welcome-firewall-choice = Ngome ya moto

# Small note under the answers.
welcome-firewall-settings = Hubadilishwa baadaye kwenye Mipangilio, chini ya Ngome ya moto na kuzuia.

# Red words when the firewall could not be switched and no reason was given.
welcome-firewall-not-changed = Trindle haikuweza kubadilisha ngome ya moto.

# What the firewall page's picture shows, for the screen reader.
welcome-picture-firewall = Mipangilio, Ngome ya moto na kuzuia. Inaonyesha swichi ya ngome ya moto na mlango ulio wazi.


# Title of the closing step shown when the computer has no internet connection.
welcome-connect-title = Unganisha na intaneti

# The one line under that title.
welcome-connect-line = Muunganisho unahitajika kwa masasisho na programu mpya.

# Small button of that step that opens the network settings.
welcome-connect-choose = Mipangilio ya mtandao

# Main button of that step, that ends the tour without a connection.
welcome-connect-skip = Ruka

# Shown on that step while the Wi-Fi networks nearby are being found.
welcome-wifi-looking = Inatafuta mitandao

# Shown on that step when the computer has no Wi-Fi.
welcome-wifi-none = Kompyuta haina Wi-Fi.

# Shown on that step when Wi-Fi is switched off.
welcome-wifi-off = Wi-Fi imezimwa.

# Button that switches Wi-Fi on.
welcome-wifi-turn-on = Washa Wi-Fi

# Line at the bottom of that step.
welcome-wifi-cable = Kebo ya mtandao pia inafaa.

# Button beside a Wi-Fi network that joins it. $name is the network's name.
welcome-wifi-connect = Unganisha na { $name }

# Beside the spinner on a network while it is being joined.
welcome-wifi-joining = Inaunganisha

# Beside the network the computer is joined to.
welcome-wifi-connected = Imeunganishwa

# The box for a Wi-Fi network's password.
welcome-wifi-password = Nenosiri

# Buttons beside the password box.
welcome-wifi-join = Unganisha

welcome-wifi-cancel = Ghairi

# Shown in red under the password box when the password was wrong.
welcome-wifi-wrong-password = Nenosiri si sahihi.

# Shown in red when a network could not be joined. $name is the network's name.
welcome-wifi-failed = Haikuweza kuunganisha na { $name }.

welcome-page-style = Pete au upau
welcome-sentence-style = Chagua moja; Mipangilio inaweza kuibadilisha baadaye.
welcome-style-ring = Pete
welcome-style-ring-line = Programu katika duara, katikati ya skrini.
welcome-style-bar = Upau
welcome-style-bar-line = Programu kwenye upau chini ya skrini.
welcome-connect-button = Unganisha
welcome-offline-title = Haijaunganishwa
welcome-offline-line = Ili kusakinisha programu, unganisha na intaneti.
welcome-app-image-viewer = Kitazamaji picha
welcome-app-document-viewer = Kitazamaji hati
welcome-app-video-player = Kicheza video
welcome-wifi-failed-timed-out = { $name }: Muda umeisha.
welcome-wifi-failed-refused = { $name }: Kipanga njia kimekataa.
welcome-wifi-failed-weak = { $name }: Mawimbi ni dhaifu sana.
# At the foot of an apps page once Firefox, which is installed, has been unticked.
welcome-browser-goes = Firefox itaondolewa.
# The main button when taking Firefox off is all there is to do.
welcome-browser-remove = Ondoa Firefox
# In red at the foot when Firefox did not come off. $why is the reason, in Flatpak's words.
welcome-browser-kept = Trindle haikuweza kuondoa Firefox. { $why }
# Name in the list of what starts at login, there only while Firefox still has to be installed.
welcome-browser-login = Sakinisha Firefox
