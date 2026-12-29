
# machine translated (Hindi), not yet reviewed by a person.

# Name of the welcome window, and the title of its first page.
welcome-title = Trindle में आपका स्वागत है

# Title of the second page, about opening the ring.
welcome-page-ring = रिंग खोलें
# Shown when the desktop has the bar, in place of the title above: the page about opening the menu.
welcome-page-ring-bar = मेनू खोलें

# Title of the third page, where the first apps are picked.
welcome-page-apps = ऐप चुनना

# Title of the fourth page, where more apps are picked.
welcome-page-more-apps = चुनने के लिए और भी

# Title of the fifth page, about plugins.
welcome-page-plugins = प्लगइन और जोड़ते हैं

# Title of the sixth page, about crash reports.
welcome-page-reports = Trindle को सुधारने में मदद करें

# Title of the last page, with a few things worth knowing.
welcome-page-know = उपयोगी जानकारी

# Sentence under the title of the first page.
welcome-sentence-hello = ज़रूरत की हर चीज़ एक ही घेरे में है, जिसे रिंग कहते हैं।
# Shown when the desktop has the bar, in place of the sentence above.
welcome-sentence-hello-bar = ज़रूरत की हर चीज़ बार में या उसके मेनू में है।

# Sentence under the title of the third page.
welcome-sentence-apps = यहाँ के ऐप Flathub के Flatpak हैं।

# Sentence under the title of the fourth page.
welcome-sentence-more-apps = यहाँ के ऐप Flathub के Flatpak हैं।

# Sentence under the title of the fifth page.
welcome-sentence-plugins = प्लगइन Apps से मिलने वाले ऐड-ऑन हैं, और सिर्फ़ वही कर सकते हैं जिसकी अनुमति है।

# Sentence under the title of the last page.
welcome-sentence-know = कुछ बातें जो Trindle को अलग बनाती हैं।

# Top right of every page: where the person is in the tour.
welcome-step = चरण { $n } / { $total }

# Read out by the screen reader when a page opens: its title, where it is in the tour, then its sentence.
welcome-page-spoken = { $title }। चरण { $n } / { $total }। { $sentence }

# Note written in the file that marks the tour as seen (welcome-done in the settings folder).
welcome-done-file-note = Welcome परिचय देखा जा चुका है, और All apps से खुलता है। अगले लॉगिन पर फिर देखने के लिए यह फ़ाइल हटाएँ।

# Name of the round button at the foot that closes the tour.
welcome-close = बंद करें

# Name of the round button at the foot that goes to the page before.
welcome-back = पीछे

# Name of the main button at the foot of most pages, that goes to the next page.
welcome-next = आगे

# Name of the main button at the foot of the apps page once some are picked.
welcome-install = चुने हुए ऐप इंस्टॉल करें

# Name of the main button at the foot of the last page, that ends the tour.
welcome-start = Trindle इस्तेमाल करना शुरू करें

# Foot of the apps pages while the computer is offline.
welcome-offline = ऐप इंस्टॉल करने के लिए इंटरनेट से जुड़ें।

# Name of the round button at the foot that installs the failed apps again.
welcome-retry = फिर कोशिश करें

# Foot while apps are going in: their names.
welcome-installing = { $names } इंस्टॉल हो रहा है।

# Foot while apps are going in: their names, then how long is left.
welcome-installing-left = { $names } इंस्टॉल हो रहा है, { $left }।

# Foot after apps went in: they are in the ring now.
welcome-installed =
    { $n ->
        [one] { $names } अब रिंग में है।
       *[other] { $names } अब रिंग में हैं।
    }
# Foot after apps went in: they are in the menu now. Shown when the desktop has the bar, in place of the message above.
welcome-installed-bar =
    { $n ->
        [one] { $names } अब मेनू में है।
       *[other] { $names } अब मेनू में हैं।
    }

# Red line at the foot when the apps could not be installed, with what Flatpak said.
welcome-failed = Trindle ऐप इंस्टॉल नहीं कर सका। { $why }

# Said when Flatpak gave no reason for the apps not going in.
welcome-flatpak-refused = Flatpak ने इन्हें इंस्टॉल नहीं किया।

# Foot of the apps pages: the apps picked so far.
welcome-chosen = चुने गए: { $names }।

# Names of apps when there are more than three: the first two, then how many others.
welcome-named-more = { $first }, { $second } और { $more } अन्य

# Head of a card of apps: web browsers.
welcome-kind-browser = वेब ब्राउज़र

# Head of a card of apps: email programs.
welcome-kind-email = ईमेल

# Head of a card of apps: chat programs.
welcome-kind-chat = चैट

# Head of a card of apps: office programs.
welcome-kind-office = ऑफ़िस

# Head of a card of apps: music and video players.
welcome-kind-media = संगीत और वीडियो

# Head of a card of apps: pictures and drawing.
welcome-kind-pictures = चित्र और ड्रॉइंग

# Head of a card of apps: notes and passwords.
welcome-kind-notes = नोट्स और पासवर्ड

# Head of a card of apps: PDF readers and games.
welcome-kind-pdf = PDF और गेम

# Shown in a card of apps when none of them is on Flathub.
welcome-kind-empty = अभी इनमें से कोई भी Flathub पर नहीं है।

# Beside an app that has been installed.
welcome-app-installed = इंस्टॉल हो गया

welcome-flatpak-off = Flatpak बंद है
welcome-flatpak-needed = इस पेज के ऐप के लिए Flatpak ज़रूरी है।
welcome-flatpak-switch = Flatpak
welcome-flatpak-not-on = Flatpak चालू नहीं हुआ।
# Beside an app that is going in now.
welcome-app-installing = इंस्टॉल हो रहा है

# Name of the round button on an app's row that picks it, once picked.
welcome-app-picked = { $name }, चुना गया

# Name of the round button on an app's row that picks it.
welcome-app-pick = { $name } चुनें

# Head of the card that lists the plugins on offer.
welcome-plugins-card = प्लगइन

# Name of the button that opens Apps at its Plugins page.
welcome-plugins-open = Apps में प्लगइन खोलें

# Said in the plugins card while there are none to show.
welcome-plugins-none = उपलब्ध प्लगइन Apps में हैं।

# The one question about crash reports.
welcome-reports-question = समस्या होने पर रिपोर्ट भेजें, ताकि Trindle को सुधारने में मदद मिले? रिपोर्ट हमेशा पहले दिखाई जाती है।

# Second note under the question about crash reports.
welcome-reports-settings = Settings में, समस्या की रिपोर्ट के तहत बदला जा सकता है।

# The answer that turns crash reports off.
welcome-reports-no = नहीं

# The answer that turns crash reports on.
welcome-reports-yes = हाँ, पहले जाँचें

# Name the screen reader gives to the choice between the two answers.
welcome-reports-choice = समस्या होने पर रिपोर्ट भेजें

# Head of a card on the last page.
welcome-know-boxes = ऐप अपने-अपने डिब्बों में चलते हैं

# Line in that card.
welcome-know-boxes-line = हर ऐप क्या इस्तेमाल कर सकता है, यह ऐप्स की अनुमतियाँ में दिखता है।

# Head of a card on the last page.
welcome-know-updates = सुरक्षा अपडेट अपने आप इंस्टॉल होते हैं

# Line in that card.
welcome-know-updates-line = ये हर दिन बिना पूछे इंस्टॉल होते हैं। बाकी अपडेट इंस्टॉल किए जाने का इंतज़ार करते हैं।

# Head of a card on the last page.
welcome-know-ring = Settings और Apps रिंग में हैं
# Head of a card on the last page. Shown when the desktop has the bar, in place of the head above.
welcome-know-ring-bar = Settings और Apps बार में हैं

# Line in that card.
welcome-know-ring-line = ये रिंग के बीच में, समय के ऊपर हैं।
# Line in that card. Shown when the desktop has the bar, in place of the line above.
welcome-know-ring-line-bar = ये बाएँ सिरे पर टूल सूची में हैं।

# Head of a card on the last page.
welcome-know-help = मदद Settings में है

# Line in that card.
welcome-know-help-line = परिचय All apps से दोबारा खुलता है, जहाँ उसका नाम Welcome है।



# Title of the first page, which asks how much the person knows.
welcome-page-level = अनुभव का स्तर

# Sentence under that title.
welcome-sentence-level = सबसे करीब वाला चुनें, और परिचय में वह छोड़ दिया जाएगा जो पहले से पता है।

# Name of the answer for someone who has not used Linux.
welcome-level-new = Linux में नए

# Line in that answer's card.
welcome-level-new-line = हर पन्ना, उसमें यह भी कि कोई भी Linux डेस्कटॉप कैसे काम करता है।

# Name of the answer for someone who has used Linux.
welcome-level-linux = पहले Linux चलाया है

# Line in that answer's card.
welcome-level-linux-line = सिर्फ़ वह जो Trindle की अपनी खासियत है। Linux की बुनियादी बातें छोड़ दी जाती हैं।

# Name of the answer for someone who has used Trindle.
welcome-level-trindle = पहले Trindle चलाया है

# Line in that answer's card.
welcome-level-trindle-line = परिचय अभी बंद हो जाता है और दोबारा नहीं दिखता।

# Title of the page about files and folders.
welcome-page-files = फ़ाइलें

# Sentence under that title.
welcome-sentence-files = सारी फ़ाइलें होम फ़ोल्डर में हैं।

# Title of the page about getting software.
welcome-page-software = सॉफ़्टवेयर पाना

# Sentence under that title.
welcome-sentence-software = ऐप Apps से मिलते हैं, वेब से डाउनलोड की गई सेटअप फ़ाइलों से नहीं।

# Title of the page about the administrator password.
# SAFETY: needs a human review before it ships
welcome-page-admin = प्रशासक का पासवर्ड

# Sentence under that title.
welcome-sentence-admin = पूरे कंप्यूटर पर असर डालने वाले बदलाव से पहले पासवर्ड माँगा जाता है।

# Title of the page about snapshots.
welcome-page-snapshots = स्नैपशॉट

# Sentence under that title.
welcome-sentence-snapshots = Trindle सिस्टम की प्रतियाँ सहेजता है, ताकि अपडेट को वापस किया जा सके।

# Title of the page about the person's own words.
welcome-page-words = अपने शब्द

# Sentence under that title.
welcome-sentence-words = Trindle जो भी शब्द दिखाता है उसे बदला जा सकता है, या दूसरी भाषा जोड़ी जा सकती है।

# Head of a card on the files page.
welcome-files-home = होम फ़ोल्डर

# Line in that card.
welcome-files-home-line = दस्तावेज़, डाउनलोड और चित्र उसके अंदर हैं। Folders वहीं खुलता है।

# Head of a card on the files page.
welcome-files-drives = ड्राइव अक्षर नहीं

# Line in that card.
welcome-files-drives-line = USB स्टिक या दूसरी डिस्क लगाते ही Folders में दिख जाती है।

# Head of a card on the files page.
welcome-files-hidden = छिपी हुई फ़ाइलें

# Line in that card.
welcome-files-hidden-line = बिंदु से शुरू होने वाले नाम की फ़ाइलें और फ़ोल्डर, जैसे .config, छिपे रहते हैं। उनमें किसी ऐप की सेटिंग होती हैं।

# Head of a card on the software page.
welcome-software-exe = सेटअप फ़ाइलें नहीं

# Line in that card.
welcome-software-exe-line = Windows की सेटअप फ़ाइलें, जो .exe पर खत्म होती हैं, यहाँ नहीं चलतीं। इसके बजाय ऐप को Apps में खोजें।

# Head of a card on the software page.
welcome-software-updates = अपडेट एक जगह

# Line in that card.
welcome-software-updates-line = ऐप्स और सेटिंग सब कुछ नया रखते हैं, इसलिए किसी ऐप को अपना अपडेटर नहीं चाहिए।

# Head of a card on the administrator password page.
# SAFETY: needs a human review before it ships
welcome-admin-why = यह क्यों पूछता है

# Line in that card.
# SAFETY: needs a human review before it ships
welcome-admin-why-line = सबके लिए कुछ इंस्टॉल करना या डिस्क बदलना हर उपयोगकर्ता पर असर डालता है। इसलिए कंप्यूटर पहले पासवर्ड माँगता है।

# Head of a card on the administrator password page.
# SAFETY: needs a human review before it ships
welcome-admin-who = किसका पासवर्ड

# Line in that card.
welcome-admin-who-line = किसी प्रशासक का पासवर्ड, आमतौर पर वही जिससे लॉगिन किया जाता है।

# Head of a card on the administrator password page.
# SAFETY: needs a human review before it ships
welcome-admin-not = कब नहीं पूछता

# Line in that card.
welcome-admin-not-line = सिर्फ़ एक व्यक्ति के लिए लगाए ऐप या निजी फ़ाइलों के लिए इसकी ज़रूरत नहीं पड़ती।

# Head of a card on the snapshots page.
welcome-snap-taken = अपने आप लिए गए

# Line in that card.
welcome-snap-taken-line = Btrfs सिस्टम पर Trindle हर सॉफ़्टवेयर बदलाव से पहले और बाद में एक स्नैपशॉट लेता है।

# Head of a card on the snapshots page.
welcome-snap-boot = अगर यह शुरू न हो

# Line in that card.
welcome-snap-boot-line = बूट मेनू में Trindle स्नैपशॉट चुनें, फिर कोई स्नैपशॉट चुनें।

# Head of a card on the custom words page.
welcome-words-change = शब्द बदलें

# Line in that card.
welcome-words-change-line = Trindle जो भी शब्द दिखाता है उसे खोजें और उसकी जगह नया टाइप करें। जैसे, "Click here to open the file" की जगह "Open it, brew" रखा जा सकता है।

# Head of a card on the custom words page.
welcome-words-share = शीट साझा करें

# Line in that card.
welcome-words-share-line = शब्द फ़ाइल में निर्यात करें, या किसी दोस्त की भेजी फ़ाइल आयात करें। Trindle उपयोग से पहले उसकी जाँच करता है।

# Head of a card on the custom words page.
welcome-words-all = हर प्रोग्राम एक साथ

# Line in that card.
welcome-words-all-line = पूरा Trindle अपने शब्द एक ही जगह से लेता है, इसलिए एक बदलाव हर जगह दिखता है।

# Line under the cards on the custom words page, saying where it is done.
welcome-words-where = यह Settings में, क्षेत्र और भाषा के तहत मिलेगा। मदद इसे कदम-दर-कदम समझाती है।

# Name of the round button that opens that Settings page.
welcome-words-open = क्षेत्र और भाषा खोलें


# Sentence under the title of the open-the-ring page, when one click at the edge opens it.
welcome-sentence-ring-one = पॉइंटर को स्क्रीन के किसी भी किनारे पर धकेलें और एक बार क्लिक करें।

# Sentence under the title of the open-the-ring page, when the edge is set to a double click.
welcome-sentence-ring-two = पॉइंटर को स्क्रीन के किसी भी किनारे पर धकेलें और डबल-क्लिक करें।
# Sentence under the title of the open-the-menu page. Shown when the desktop has the bar, in place of the two sentences above.
welcome-sentence-ring-bar = बार के बाईं ओर के सिरे पर मेनू बटन पर क्लिक करें।

# Sentence under the title of the crash reports page.
welcome-sentence-reports-plain = रिपोर्टें गुमनाम होती हैं, और हर एक समस्या सुधारने में मदद करती है।

# Title of the page about the half circles at the top of the screen that show what is in use.
welcome-page-marks = ऊपर के निशान

# Sentence under that title.
welcome-sentence-marks = ऊपर आधा घेरा दिखे तो इसका मतलब है कि कोई प्रोग्राम किसी निजी चीज़ का इस्तेमाल कर रहा है।

# Under each answer on the first page: how many pages that answer shows.
welcome-level-pages =
    { $n ->
        [one] एक पन्ना
       *[other] { $n } पन्ने
    }

# Under the answer for someone who has used Trindle.
welcome-level-closes = परिचय बंद हो जाता है

# First point on the ring page, marked on the picture: the apps round the outside.
welcome-hello-apps = ऐप

# Line under it.
welcome-hello-apps-line = ये बाहरी घेरे में हैं। किसी पर राइट-क्लिक करके उसे वहीं रखें।
# Shown when the desktop has the bar, in place of the line above: the apps are in the menu, and keeping one puts it on the bar.
welcome-hello-apps-line-bar = ये मेनू में हैं। किसी पर राइट-क्लिक करके उसे बार में रखें।

# Second point: the round buttons in the middle.
welcome-hello-switches = झटपट स्विच

# Line under it.
welcome-hello-switches-line = आवाज़, Wi-Fi, Bluetooth और बहुत कुछ। हर एक के लिए एक क्लिक काफ़ी है।
# Second point on the first page, marked on the picture. Shown when the desktop has the bar, in place of the head of the quick switches: the sliders and switches in the menu's left column.
welcome-hello-switches-bar = स्लाइडर और स्विच
# Line under it. Shown when the desktop has the bar, in place of the line above.
welcome-hello-switches-line-bar = आवाज़ और रोशनी के लिए स्लाइडर, माइक्रोफ़ोन, Bluetooth और Wi-Fi के लिए स्विच।

# Third point: the clock.
welcome-hello-time = समय और तारीख़

# Line under it.
welcome-hello-time-line = यह हमेशा बीच में रहता है।
# Shown when the desktop has the bar, in place of the line above.
welcome-hello-time-line-bar = यह बार के दाईं ओर के सिरे पर है।

# Fourth point: the button at the bottom of the middle that lists every app.
welcome-hello-all = हर ऐप

# Line under it.
welcome-hello-all-line = नीचे का बटन उन सभी को दिखाता है।
# Shown when the desktop has the bar, in place of the line above.
welcome-hello-all-line-bar = बार के बाईं ओर के सिरे का मेनू बटन उन सभी को दिखाता है।

# First point on the open-the-ring page.
welcome-ring-edge = किनारे पर धकेलें

# Line under it.
welcome-ring-edge-line = कोई भी किनारा चलेगा, चाहे कोई विंडो पूरी स्क्रीन घेरे हो।

# Second point, when one click opens the ring.
welcome-ring-click-one = एक बार क्लिक करें

# Second point, when the edge is set to a double click.
welcome-ring-click-two = डबल-क्लिक करें

# Line under either.
welcome-ring-click-line = रिंग स्क्रीन के बीच में खुलती है।
# Second point on the open-the-menu page. Shown when the desktop has the bar, in place of the points about the edge and the clicks.
welcome-ring-menu-bar = मेनू बटन पर क्लिक करें
# Line under it.
welcome-ring-menu-line-bar = यह बार के बाईं ओर के सिरे पर है।

# Fourth point.
welcome-ring-super = या Super कुंजी दबाएँ

# Line under it.
welcome-ring-super-line = उस पर अक्सर Windows का लोगो बना होता है।

# Last point.
welcome-ring-close = इसे बंद करें

# Line under it.
welcome-ring-close-line = इसके बाहर कहीं भी क्लिक करें, या Escape दबाएँ।
# First point on the open-the-ring page, beside a small picture of the ring with letters typed. All apps is the ring's button, as the desktop names it.
welcome-ring-type = रिंग में पसंदीदा ऐप रहते हैं। कोई भी ऐप खोजने के लिए टाइप करें, या “सभी ऐप्स” खोलें।
# First point on the open-the-menu page, beside a small picture of the menu with letters typed. Shown when the desktop has the bar.
welcome-ring-type-bar = ऐप खोजने के लिए टाइप करें
# Line under it.
welcome-ring-type-line-bar = मेनू मेल खाने वाले ऐप तक सिमट जाता है। Enter दबाने पर पहला खुलता है।

# Point on the files page, marked on the Trash.
welcome-files-trash = ट्रैश

# Line under it.
welcome-files-trash-line = मिटाई गई फ़ाइल वहाँ तब तक रहती है जब तक ट्रैश खाली नहीं किया जाता।

# Point on the software page, marked on the search box in the picture of Apps.
welcome-software-search = कोई भी ऐप खोजें

# Line under it.
welcome-software-search-line = नाम टाइप करें, या बाईं ओर किस्म के हिसाब से देखें।

# Point on the software page, marked on an app's install button.
welcome-software-install = एक क्लिक में इंस्टॉल

# Line under it.
welcome-software-install-line = यह सिर्फ़ एक व्यक्ति के लिए इंस्टॉल होता है, बिना पासवर्ड के।

# Fourth point on the administrator password page.
welcome-admin-care = सिर्फ़ शुरू किए गए काम के लिए

# Line under it.
welcome-admin-care-line = इसे तभी टाइप करें जब बदलाव खुद माँगा गया हो, किसी वेबसाइट या संदेश के कहने पर कभी नहीं।

# Head of the made-up password window in the picture on that page.
welcome-admin-sample-title = प्रशासक का पासवर्ड

# What the made-up password window asks.
welcome-admin-sample-message = कंप्यूटर के सभी उपयोगकर्ताओं के लिए एक प्रोग्राम इंस्टॉल करने के लिए प्रमाणीकरण आवश्यक है।

# The line under it in the made-up window.
welcome-admin-sample-note = अनुमति देने के लिए पासवर्ड टाइप करें।

# The main button of the made-up window.
welcome-admin-sample-allow = अनुमति दें

# First point on the crash reports page.
welcome-reports-anon = गुमनाम

# Line under it.
welcome-reports-anon-line = रिपोर्ट में कोई नाम, ईमेल पता या कंप्यूटर का नाम कभी नहीं होता।

# Second point.
welcome-reports-private = कुछ भी निजी नहीं

# Line under it.
welcome-reports-private-line = कोई फ़ाइल, पासवर्ड या Wi-Fi नाम नहीं। फ़ोल्डर के नाम, दूसरे नाम और ईमेल पते मिटा दिए जाते हैं।

# Point on the marks page, marked on the top edge of the picture.
welcome-marks-where = स्क्रीन के ऊपर बीच में

# Line under it.
welcome-marks-where-line = जब तक कोई प्रोग्राम किसी निजी चीज़ का इस्तेमाल करता है, यह हर विंडो के ऊपर दिखता रहता है।

# Head of the key of colours on the marks page.
welcome-marks-key = हर रंग का मतलब

# Point on the snapshots page, marked on the list.
welcome-snap-back = एक क्लिक में वापस जाएँ

# Line under it.
welcome-snap-back-line = सिस्टम को वैसा ही कर देता है जैसा उस पल था।

# Point on the snapshots page, marked on the camera button.
welcome-snap-take = अभी एक लें

# Line under it.
welcome-snap-take-line = कभी भी लें, कुछ नया आज़माने से पहले।

# Head of the column of the made-up word sheet that holds what Trindle says.
welcome-words-sheet-said = Trindle कहता है

# Head of the column that holds the person's own words.
welcome-words-sheet-yours = अपने शब्द

# Made-up own words in the sheet, in place of "Start using Trindle".
welcome-words-sheet-start = शुरू करें

# Made-up own words in the sheet, in place of "Install the chosen apps".
welcome-words-sheet-install = सब ले आओ

# Made-up own words in the sheet, in place of "Close".
welcome-words-sheet-close = समाप्त

# What the screen reader says for the screenshot of the ring.
welcome-picture-ring-shot = खुली हुई रिंग। बाहर की ओर ऐप हैं, बीच में झटपट स्विच और समय हैं, और नीचे हर ऐप का बटन है। नंबर हर हिस्से को दिखाते हैं।
# Shown when the desktop has the bar, in place of the message above.
welcome-picture-ring-shot-bar = स्क्रीन के बार, मेनू खुला हुआ। मेनू में ऐप भरे हैं, स्लाइडर और स्विच उसके बाएँ कॉलम में हैं, मेनू बटन बार के बाईं ओर के सिरे पर है और समय दाईं ओर के सिरे पर। नंबर हर हिस्से को दिखाते हैं।

# What the screen reader says for the moving picture of opening the ring.
welcome-picture-ring-open = एक स्क्रीन। पॉइंटर सबसे ऊपर के किनारे पर जाकर क्लिक करता है, और रिंग बीच में खुल जाती है। फिर Super कुंजी दबाई जाती है और वह दोबारा खुलती है।
# Shown when the desktop has the bar, in place of the message above.
welcome-picture-ring-open-bar = एक स्क्रीन, जिसके नीचे बार है और मेनू खुला है। पॉइंटर बाईं ओर के सिरे के मेनू बटन पर है। स्क्रीन के नीचे Super कुंजी है, जो मेनू को भी खोलती है।

# What the screen reader says for the screenshot of Folders.
welcome-picture-folders = Folders में होम फ़ोल्डर खुला है, जिसमें दस्तावेज़, डाउनलोड, संगीत और चित्र हैं। नंबर हर हिस्से को दिखाते हैं।

# What the screen reader says for the screenshot of Apps.
welcome-picture-apps = Apps, Discover पर खुला है। इसमें एक खोज बॉक्स और लोकप्रिय ऐप की सूची है, हर एक के साथ इंस्टॉल बटन है। नंबर हर हिस्से को दिखाते हैं।

# What the screen reader says for the screenshot of the Plugins page in Apps.
welcome-picture-plugins-shot = Apps, Plugins पर खुला है। हर प्लगइन में लिखा है कि वह क्या माँगता है, और इंस्टॉल बटन है।

# What the screen reader says for the screenshot of the report window.
welcome-picture-report = समस्या बताएँ या फ़ीडबैक दें विंडो। इसमें समस्या का वर्णन करने का बॉक्स है, और एक पंक्ति जो बताती है कि रिपोर्ट में क्या है।

# What the screen reader says for the screenshot of Settings, Snapshots.
welcome-picture-snapshots = Settings, स्नैपशॉट। इसमें स्नैपशॉट की सूची है, हर एक के साथ उस पर वापस जाने का बटन है, और नया स्नैपशॉट लेने का बटन है। नंबर हर हिस्से को दिखाते हैं।

# What the screen reader says for the picture of the password window.
welcome-picture-admin = धुंधली स्क्रीन के ऊपर प्रशासक के पासवर्ड की विंडो। वह सबके लिए एक प्रोग्राम इंस्टॉल करने का पासवर्ड माँगती है।

# What the screen reader says for the picture of the marks at the top of the screen.
welcome-picture-marks = एक स्क्रीन का ऊपरी हिस्सा, जिसके ऊपरी किनारे के बीच से तीन आधे घेरे लटके हैं, हर एक अलग रंग का।

# What the screen reader says for the picture of a word sheet.
welcome-picture-sheet = शब्दों की एक शीट। बाईं ओर Trindle के शब्द हैं, और दाईं ओर किसी के अपने शब्द।

# First point on the plugins page.
welcome-plugins-in-apps = Apps में, Plugins के नीचे

# Line under it.
welcome-plugins-in-apps-line = हर प्लगइन सूची में आने से पहले जाँचा जाता है, और एक क्लिक में इंस्टॉल हो जाता है।

# Second point on the plugins page.
welcome-plugins-allowed = सिर्फ़ जिसकी अनुमति है

# Line under it.
welcome-plugins-allowed-line = हर प्लगइन बताता है कि उसे क्या चाहिए, और अपने अलग डिब्बे में चलता है।

# Head of the list of plugins on offer now, read from the catalogue.
welcome-plugins-now = अभी उपलब्ध

# Above the list of what an answer on the first page adds, for someone new to Linux.
welcome-level-adds = बुनियादी बातें जोड़ता है:

# Above the list for someone who has used Linux.
welcome-level-shows = Trindle के अपने हिस्से दिखाता है:

# In the card for someone who has used Trindle: where the tour is found again.
welcome-level-again = Welcome को All apps से दोबारा खोलें।
welcome-beta-heading = Trindle बीटा
welcome-beta-line = आपकी प्रतिक्रिया का बहुत स्वागत है।
welcome-beta-send = समस्या बताएँ या फ़ीडबैक दें

# What the screen reader says for the picture on the Good to know card about boxes.
welcome-picture-know-boxes = Apps, Permissions। स्विच जो दिखाते हैं कि कोई प्रोग्राम कब नेटवर्क इस्तेमाल करता है या फ़ाइलें खोलता है।

# What the screen reader says for the picture on the Good to know card about updates.
welcome-picture-know-updates = Apps, Updates। Security updates का स्विच चालू है, हर दिन पर सेट।

# What the screen reader says for the picture on the Good to know card about the ring.
welcome-picture-know-ring = रिंग का बीच का हिस्सा। समय के ऊपर Settings, Apps और बाकी के गोल बटन हैं।
# Shown when the desktop has the bar, in place of the message above.
welcome-picture-know-ring-bar = बार का बायाँ सिरा। Settings और Apps उस सूची में हैं जो टूल बटन से खुलती है।

# What the screen reader says for the picture on the Good to know card about Help.
welcome-picture-know-help = Settings की सूची, जिसमें सबसे नीचे Help है।

# Title of the firewall page.
welcome-page-firewall = फ़ायरवॉल

# The one sentence under the firewall page's title.
welcome-sentence-firewall = चुनें कि दूसरे कंप्यूटर जुड़ सकते हैं या नहीं।

# Heading of the first point on the firewall page.
welcome-firewall-on = आने वाले कनेक्शन रोकता है

# Line under it.
welcome-firewall-on-line = नेटवर्क पर दूसरे डिवाइस कंप्यूटर तक नहीं पहुँच सकते, जब तक उसने खुद पहले उनसे संपर्क न किया हो। ब्राउज़िंग, अपडेट और प्रिंटर फिर भी काम करते हैं।

# Heading of the second point on the firewall page.
welcome-firewall-ports = पोर्ट बंद हैं

# Line under it.
welcome-firewall-ports-line = अगर कंप्यूटर के किसी प्रोग्राम से दूसरे लोग जुड़ते हैं, जैसे गेम सर्वर, तो उसका पोर्ट Settings में, फ़ायरवॉल और रोक के तहत खोलना पड़ता है।

# The question on the firewall page.
welcome-firewall-question = फ़ायरवॉल चालू करें?

# Answer: switch the firewall on.
welcome-firewall-yes = चालू करें

# Answer: leave the firewall off.
welcome-firewall-no = बंद रहने दें

# Tooltip of the two answers.
welcome-firewall-choice = फ़ायरवॉल

# Small note under the answers.
welcome-firewall-settings = बाद में Settings में, फ़ायरवॉल और रोक के तहत बदला जा सकता है।

# Red words when the firewall could not be switched and no reason was given.
welcome-firewall-not-changed = Trindle फ़ायरवॉल नहीं बदल सका।

# What the firewall page's picture shows, for the screen reader.
welcome-picture-firewall = Settings, फ़ायरवॉल और रोक। इसमें फ़ायरवॉल का स्विच और एक खुला पोर्ट दिखता है।



# Title of the closing step shown when the computer has no internet connection.
welcome-connect-title = इंटरनेट से जुड़ें

# The one line under that title.
welcome-connect-line = अपडेट और नए ऐप के लिए कनेक्शन चाहिए।

# Small button of that step that opens the network settings.
welcome-connect-choose = नेटवर्क सेटिंग्स

# Main button of that step, that ends the tour without a connection.
welcome-connect-skip = छोड़ें

# Shown on that step while the Wi-Fi networks nearby are being found.
welcome-wifi-looking = नेटवर्क खोजे जा रहे हैं

# Shown on that step when the computer has no Wi-Fi.
welcome-wifi-none = कंप्यूटर में Wi-Fi नहीं है।

# Shown on that step when Wi-Fi is switched off.
welcome-wifi-off = Wi-Fi बंद है।

# Button that switches Wi-Fi on.
welcome-wifi-turn-on = Wi-Fi चालू करें

# Line at the bottom of that step.
welcome-wifi-cable = नेटवर्क केबल से भी काम चलेगा।

# Button beside a Wi-Fi network that joins it. $name is the network's name.
welcome-wifi-connect = { $name } से जुड़ें

# Beside the spinner on a network while it is being joined.
welcome-wifi-joining = जुड़ रहा है

# Beside the network the computer is joined to.
welcome-wifi-connected = जुड़ा हुआ

# The box for a Wi-Fi network's password.
welcome-wifi-password = पासवर्ड

# Buttons beside the password box.
welcome-wifi-join = जुड़ें

welcome-wifi-cancel = रद्द करें

# Shown in red under the password box when the password was wrong.
welcome-wifi-wrong-password = पासवर्ड गलत है।

# Shown in red when a network could not be joined. $name is the network's name.
welcome-wifi-failed = { $name } से नहीं जुड़ सका।

welcome-page-style = रिंग या बार
welcome-sentence-style = एक चुनें; Settings में बाद में बदला जा सकता है।
welcome-style-ring = रिंग
welcome-style-ring-line = ऐप गोल घेरे में, स्क्रीन के बीच में।
welcome-style-bar = बार
welcome-style-bar-line = ऐप स्क्रीन के नीचे एक बार में।
welcome-connect-button = कनेक्ट करें
welcome-offline-title = कनेक्ट नहीं
welcome-offline-line = ऐप इंस्टॉल करने के लिए इंटरनेट से जुड़ें।
welcome-app-image-viewer = इमेज व्यूअर
welcome-app-document-viewer = डॉक्युमेंट व्यूअर
welcome-app-video-player = वीडियो प्लेयर
welcome-wifi-failed-timed-out = { $name }: समय समाप्त।
welcome-wifi-failed-refused = { $name }: राउटर ने मना किया।
welcome-wifi-failed-weak = { $name }: सिग्नल कमज़ोर है।
# At the foot of an apps page once Firefox, which is installed, has been unticked.
welcome-browser-goes = Firefox हटा दिया जाएगा।
# The main button when taking Firefox off is all there is to do.
welcome-browser-remove = Firefox हटाएँ
# In red at the foot when Firefox did not come off. $why is the reason, in Flatpak's words.
welcome-browser-kept = Trindle Firefox को हटा नहीं सका। { $why }
# Name in the list of what starts at login, there only while Firefox still has to be installed.
welcome-browser-login = Firefox इंस्टॉल करें
