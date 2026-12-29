# machine translated (Bengali), not yet reviewed by a person.

# Name of the welcome window, and the title of its first page.
welcome-title = Trindle-এ স্বাগতম

# Title of the second page, about opening the ring.
welcome-page-ring = রিং খুলুন
# Shown when the desktop has the bar, in place of the title above: the page about opening the menu.
welcome-page-ring-bar = মেনু খুলুন

# Title of the third page, where the first apps are picked.
welcome-page-apps = অ্যাপ বেছে নিন

# Title of the fourth page, where more apps are picked.
welcome-page-more-apps = আরও বেছে নেওয়ার মতো

# Title of the fifth page, about plugins.
welcome-page-plugins = প্লাগইন আরও যোগ করে

# Title of the sixth page, about crash reports.
welcome-page-reports = Trindle ঠিক করতে সাহায্য করুন

# Title of the last page, with a few things worth knowing.
welcome-page-know = দরকারি তথ্য

# Sentence under the title of the first page.
welcome-sentence-hello = যা দরকার সব একটি বৃত্তে আছে, যার নাম রিং।
# Shown when the desktop has the bar, in place of the sentence above.
welcome-sentence-hello-bar = যা দরকার সব বারে বা তার মেনুতে আছে।

# Sentence under the title of the third page.
welcome-sentence-apps = এখানকার অ্যাপগুলো Flathub-এর Flatpak।

# Sentence under the title of the fourth page.
welcome-sentence-more-apps = এখানকার অ্যাপগুলো Flathub-এর Flatpak।

# Sentence under the title of the fifth page.
welcome-sentence-plugins = প্লাগইন হলো অ্যাপস থেকে পাওয়া অ্যাড-অন, আর তা শুধু অনুমতি পাওয়া কাজই করতে পারে।

# Sentence under the title of the last page.
welcome-sentence-know = কয়েকটি জিনিস যা Trindle-কে আলাদা করে।

# Top right of every page: where the person is in the tour.
welcome-step = ধাপ { $n }, মোট { $total }

# Read out by the screen reader when a page opens: its title, where it is in the tour, then its sentence.
welcome-page-spoken = { $title }। ধাপ { $n }, মোট { $total }। { $sentence }

# Note written in the file that marks the tour as seen (welcome-done in the settings folder).
welcome-done-file-note = স্বাগতম ট্যুর দেখা হয়েছে, আর এটি সব অ্যাপ থেকে খোলা যায়। পরের লগইনে আবার দেখতে এই ফাইলটি মুছে দিন।

# Name of the round button at the foot that closes the tour.
welcome-close = বন্ধ করুন

# Name of the round button at the foot that goes to the page before.
welcome-back = পেছনে

# Name of the main button at the foot of most pages, that goes to the next page.
welcome-next = পরেরটি

# Name of the main button at the foot of the apps page once some are picked.
welcome-install = বাছাই করা অ্যাপ ইনস্টল করুন

# Name of the main button at the foot of the last page, that ends the tour.
welcome-start = Trindle ব্যবহার শুরু করুন

# Foot of the apps pages while the computer is offline.
welcome-offline = অ্যাপ ইনস্টল করতে ইন্টারনেটে সংযুক্ত হোন।

# Name of the round button at the foot that installs the failed apps again.
welcome-retry = আবার চেষ্টা করুন

# Foot while apps are going in: their names.
welcome-installing = { $names } ইনস্টল হচ্ছে।

# Foot while apps are going in: their names, then how long is left.
welcome-installing-left = { $names } ইনস্টল হচ্ছে, { $left }।

# Foot after apps went in: they are in the ring now.
welcome-installed =
    { $n ->
        [one] { $names } এখন রিংয়ে আছে।
       *[other] { $names } এখন রিংয়ে আছে।
    }
# Foot after apps went in: they are in the menu now. Shown when the desktop has the bar, in place of the message above.
welcome-installed-bar =
    { $n ->
        [one] { $names } এখন মেনুতে আছে।
       *[other] { $names } এখন মেনুতে আছে।
    }

# Red line at the foot when the apps could not be installed, with what Flatpak said.
welcome-failed = Trindle অ্যাপ ইনস্টল করতে পারেনি। { $why }

# Said when Flatpak gave no reason for the apps not going in.
welcome-flatpak-refused = Flatpak সেগুলো ইনস্টল করেনি।

# Foot of the apps pages: the apps picked so far.
welcome-chosen = বেছে নেওয়া: { $names }।

# Names of apps when there are more than three: the first two, then how many others.
welcome-named-more = { $first }, { $second } এবং আরও { $more }টি

# Head of a card of apps: web browsers.
welcome-kind-browser = ওয়েব ব্রাউজার

# Head of a card of apps: email programs.
welcome-kind-email = ইমেইল

# Head of a card of apps: chat programs.
welcome-kind-chat = চ্যাট

# Head of a card of apps: office programs.
welcome-kind-office = অফিস

# Head of a card of apps: music and video players.
welcome-kind-media = গান ও ভিডিও

# Head of a card of apps: pictures and drawing.
welcome-kind-pictures = ছবি ও আঁকা

# Head of a card of apps: notes and passwords.
welcome-kind-notes = নোট ও পাসওয়ার্ড

# Head of a card of apps: PDF readers and games.
welcome-kind-pdf = PDF ও গেম

# Shown in a card of apps when none of them is on Flathub.
welcome-kind-empty = এখন এগুলোর কোনোটিই Flathub-এ নেই।

# Beside an app that has been installed.
welcome-app-installed = ইনস্টল করা

welcome-flatpak-off = Flatpak বন্ধ আছে
welcome-flatpak-needed = এই পাতার অ্যাপগুলোর জন্য Flatpak দরকার।
welcome-flatpak-switch = Flatpak
welcome-flatpak-not-on = Flatpak চালু করা হয়নি।
# Beside an app that is going in now.
welcome-app-installing = ইনস্টল হচ্ছে

# Name of the round button on an app's row that picks it, once picked.
welcome-app-picked = { $name }, বাছাই করা

# Name of the round button on an app's row that picks it.
welcome-app-pick = { $name } বেছে নিন

# Head of the card that lists the plugins on offer.
welcome-plugins-card = প্লাগইন

# Name of the button that opens Apps at its Plugins page.
welcome-plugins-open = অ্যাপে প্লাগইন খুলুন

# Said in the plugins card while there are none to show.
welcome-plugins-none = উপলব্ধ প্লাগইন অ্যাপসে আছে।

# The one question about crash reports.
welcome-reports-question = সমস্যা হলে রিপোর্ট পাঠিয়ে Trindle ঠিক করতে সাহায্য করা হবে? রিপোর্ট সবসময় আগে দেখানো হয়।

# Second note under the question about crash reports.
welcome-reports-settings = সেটিংসের সমস্যার রিপোর্ট অংশে বদলানো যায়।

# The answer that turns crash reports off.
welcome-reports-no = না

# The answer that turns crash reports on.
welcome-reports-yes = হ্যাঁ, আগে পর্যালোচনা

# Name the screen reader gives to the choice between the two answers.
welcome-reports-choice = সমস্যা হলে রিপোর্ট পাঠান

# Head of a card on the last page.
welcome-know-boxes = অ্যাপ নিজেদের বাক্সে চলে

# Line in that card.
welcome-know-boxes-line = প্রতিটি অ্যাপ কী ব্যবহার করতে পারে তা অ্যাপের অনুমতি পাতায় দেখা যায়।

# Head of a card on the last page.
welcome-know-updates = নিরাপত্তা আপডেট নিজে থেকেই ইনস্টল হয়

# Line in that card.
welcome-know-updates-line = এগুলো প্রতিদিন জিজ্ঞেস না করেই ইনস্টল হয়। অন্য আপডেট ইনস্টলের অপেক্ষায় থাকে।

# Head of a card on the last page.
welcome-know-ring = সেটিংস ও অ্যাপ রিংয়ে আছে
# Head of a card on the last page. Shown when the desktop has the bar, in place of the head above.
welcome-know-ring-bar = সেটিংস ও অ্যাপ বারে আছে

# Line in that card.
welcome-know-ring-line = এগুলো রিংয়ের মাঝখানে, সময়ের ওপরে।
# Line in that card. Shown when the desktop has the bar, in place of the line above.
welcome-know-ring-line-bar = এগুলো বাম প্রান্তে টুল তালিকায় আছে।

# Head of a card on the last page.
welcome-know-help = সাহায্য সেটিংসে আছে

# Line in that card.
welcome-know-help-line = সব অ্যাপ থেকে ট্যুরটি আবার খুলুন, সেখানে এর নাম স্বাগতম।

# Title of the first page, which asks how much the person knows.
welcome-page-level = অভিজ্ঞতার স্তর

# Sentence under that title.
welcome-sentence-level = সবচেয়ে কাছেরটি বেছে নিন, আর যা আগে থেকে জানা ট্যুর তা বাদ দেবে।

# Name of the answer for someone who has not used Linux.
welcome-level-new = Linux-এ নতুন

# Line in that answer's card.
welcome-level-new-line = প্রতিটি পাতা, যেকোনো Linux ডেস্কটপ কীভাবে কাজ করে তা সহ।

# Name of the answer for someone who has used Linux.
welcome-level-linux = আগে Linux ব্যবহার করেছি

# Line in that answer's card.
welcome-level-linux-line = শুধু যা Trindle-এর বিশেষ। Linux-এর গোড়ার কথা বাদ যায়।

# Name of the answer for someone who has used Trindle.
welcome-level-trindle = আগে Trindle ব্যবহার করেছি

# Line in that answer's card.
welcome-level-trindle-line = ট্যুর এখনই বন্ধ হয় এবং আর দেখানো হয় না।

# Title of the page about files and folders.
welcome-page-files = ফাইল

# Sentence under that title.
welcome-sentence-files = সব ফাইল হোম ফোল্ডারে আছে।

# Title of the page about getting software.
welcome-page-software = সফটওয়্যার পাওয়া

# Sentence under that title.
welcome-sentence-software = অ্যাপ আসে অ্যাপস থেকে, ওয়েব থেকে ডাউনলোড করা সেটআপ ফাইল থেকে নয়।

# Title of the page about the administrator password.
# SAFETY: needs a human review before it ships
welcome-page-admin = প্রশাসকের পাসওয়ার্ড

# Sentence under that title.
welcome-sentence-admin = পুরো কম্পিউটারে কিছু বদলানোর আগে একটি পাসওয়ার্ড চাওয়া হয়।

# Title of the page about snapshots.
welcome-page-snapshots = স্ন্যাপশট

# Sentence under that title.
welcome-sentence-snapshots = Trindle সিস্টেমের কপি সংরক্ষণ করে, তাই আপডেট ফিরিয়ে নেওয়া যায়।

# Title of the page about the person's own words.
welcome-page-words = নিজস্ব শব্দ

# Sentence under that title.
welcome-sentence-words = Trindle-এর দেখানো যে কোনো শব্দ বদলান, অথবা আরেকটি ভাষা যোগ করুন।

# Head of a card on the files page.
welcome-files-home = হোম ফোল্ডার

# Line in that card.
welcome-files-home-line = ডকুমেন্টস, ডাউনলোডস ও ছবি এর ভেতরেই থাকে। Folders সেখান থেকেই খোলে।

# Head of a card on the files page.
welcome-files-drives = ড্রাইভ অক্ষর নেই

# Line in that card.
welcome-files-drives-line = ইউএসবি স্টিক বা অন্য ডিস্ক লাগালে তা Folders-এ দেখা যায়।

# Head of a card on the files page.
welcome-files-hidden = লুকানো ফাইল

# Line in that card.
welcome-files-hidden-line = বিন্দু দিয়ে নাম শুরু হওয়া ফাইল ও ফোল্ডার, যেমন .config, লুকানো থাকে। এগুলোতে কোনো অ্যাপের সেটিংস থাকে।

# Head of a card on the software page.
welcome-software-exe = সেটআপ ফাইল নয়

# Line in that card.
welcome-software-exe-line = .exe দিয়ে শেষ হওয়া Windows সেটআপ ফাইল এখানে চলে না। অ্যাপসে অ্যাপটি খুঁজুন।

# Head of a card on the software page.
welcome-software-updates = আপডেট এক জায়গায়

# Line in that card.
welcome-software-updates-line = অ্যাপস ও সেটিংস সবকিছু হালনাগাদ রাখে, তাই কোনো অ্যাপের নিজের আপডেটার লাগে না।

# Head of a card on the administrator password page.
# SAFETY: needs a human review before it ships
welcome-admin-why = কেন চায়

# Line in that card.
# SAFETY: needs a human review before it ships
welcome-admin-why-line = সবার জন্য কিছু ইনস্টল করা বা ডিস্ক বদলানো প্রতিটি ব্যবহারকারীকে প্রভাবিত করে। তাই কম্পিউটার আগে পাসওয়ার্ড চায়।

# Head of a card on the administrator password page.
# SAFETY: needs a human review before it ships
welcome-admin-who = কার পাসওয়ার্ড

# Line in that card.
welcome-admin-who-line = একজন প্রশাসকের পাসওয়ার্ড, সাধারণত লগইনে যেটি ব্যবহার হয়।

# Head of a card on the administrator password page.
# SAFETY: needs a human review before it ships
welcome-admin-not = কখন চায় না

# Line in that card.
welcome-admin-not-line = শুধু একজনের জন্য ইনস্টল করা অ্যাপ বা ব্যক্তিগত ফাইলে এটি লাগে না।

# Head of a card on the snapshots page.
welcome-snap-taken = নিজে থেকে নেওয়া

# Line in that card.
welcome-snap-taken-line = Btrfs সিস্টেমে Trindle প্রতিটি সফটওয়্যার পরিবর্তনের আগে ও পরে একটি স্ন্যাপশট নেয়।

# Head of a card on the snapshots page.
welcome-snap-boot = চালু না হলে

# Line in that card.
welcome-snap-boot-line = বুট মেনুতে Trindle snapshots বেছে নিন, তারপর একটি স্ন্যাপশট বাছুন।

# Head of a card on the custom words page.
welcome-words-change = একটি শব্দ বদলান

# Line in that card.
welcome-words-change-line = Trindle-এর দেখানো যে কোনো শব্দ খুঁজে তার বদলে নতুন শব্দ লিখুন। যেমন "Click here to open the file"-এর জায়গায় "Open it, brew" বসানো যায়।

# Head of a card on the custom words page.
welcome-words-share = একটি শিট ভাগ করুন

# Line in that card.
welcome-words-share-line = শব্দগুলো একটি ফাইলে রপ্তানি করুন, বা বন্ধুর পাঠানো ফাইল আমদানি করুন। ব্যবহারের আগে Trindle সেটি যাচাই করে।

# Head of a card on the custom words page.
welcome-words-all = সব প্রোগ্রাম একসঙ্গে

# Line in that card.
welcome-words-all-line = Trindle-এর সবটাই একই জায়গা থেকে শব্দ নেয়, তাই একটি বদল সবখানে দেখা যায়।

# Line under the cards on the custom words page, saying where it is done.
welcome-words-where = সেটিংসের অঞ্চল ও ভাষায় পাওয়া যায়। সহায়তা ধাপে ধাপে বুঝিয়ে দেয়।

# Name of the round button that opens that Settings page.
welcome-words-open = অঞ্চল ও ভাষা খুলুন

# Sentence under the title of the open-the-ring page, when one click at the edge opens it.
welcome-sentence-ring-one = পয়েন্টারটি স্ক্রিনের যেকোনো কিনারায় ঠেকিয়ে একবার ক্লিক করুন।

# Sentence under the title of the open-the-ring page, when the edge is set to a double click.
welcome-sentence-ring-two = পয়েন্টারটি স্ক্রিনের যেকোনো কিনারায় ঠেকিয়ে ডাবল ক্লিক করুন।
# Sentence under the title of the open-the-menu page. Shown when the desktop has the bar, in place of the two sentences above.
welcome-sentence-ring-bar = বারের বাম প্রান্তের মেনু বোতামে ক্লিক করুন।

# Sentence under the title of the crash reports page.
welcome-sentence-reports-plain = রিপোর্ট নামহীন, এবং প্রতিটি রিপোর্ট সমস্যা ঠিক করতে সাহায্য করে।

# Title of the page about the half circles at the top of the screen that show what is in use.
welcome-page-marks = ওপরের চিহ্নগুলো

# Sentence under that title.
welcome-sentence-marks = ওপরে একটি অর্ধবৃত্তের মানে কোনো প্রোগ্রাম ব্যক্তিগত কিছু ব্যবহার করছে।

# Under each answer on the first page: how many pages that answer shows.
welcome-level-pages =
    { $n ->
        [one] একটি পাতা
       *[other] { $n }টি পাতা
    }

# Under the answer for someone who has used Trindle.
welcome-level-closes = ট্যুর বন্ধ হয়

# First point on the ring page, marked on the picture: the apps round the outside.
welcome-hello-apps = অ্যাপ

# Line under it.
welcome-hello-apps-line = এগুলো বাইরের দিকে ঘিরে আছে। কোনোটি সেখানে রাখতে তাতে ডান ক্লিক করুন।
# Shown when the desktop has the bar, in place of the line above: the apps are in the menu, and keeping one puts it on the bar.
welcome-hello-apps-line-bar = এগুলো মেনুতে আছে। কোনোটি বারে রাখতে তাতে ডান ক্লিক করুন।

# Second point: the round buttons in the middle.
welcome-hello-switches = দ্রুত সুইচ

# Line under it.
welcome-hello-switches-line = সাউন্ড, Wi-Fi, ব্লুটুথ আরও অনেক কিছু, প্রতিটি এক ক্লিকে।
# Second point on the first page, marked on the picture. Shown when the desktop has the bar, in place of the head of the quick switches: the sliders and switches in the menu's left column.
welcome-hello-switches-bar = স্লাইডার ও সুইচ
# Line under it. Shown when the desktop has the bar, in place of the line above.
welcome-hello-switches-line-bar = সাউন্ড ও উজ্জ্বলতার জন্য স্লাইডার, মাইক্রোফোন, ব্লুটুথ ও Wi-Fi-র জন্য সুইচ।

# Third point: the clock.
welcome-hello-time = সময় ও তারিখ

# Line under it.
welcome-hello-time-line = সবসময় মাঝখানে।
# Shown when the desktop has the bar, in place of the line above.
welcome-hello-time-line-bar = এটি বারের ডান প্রান্তে।

# Fourth point: the button at the bottom of the middle that lists every app.
welcome-hello-all = সব অ্যাপ

# Line under it.
welcome-hello-all-line = নিচের বোতামে সবগুলো দেখা যায়।
# Shown when the desktop has the bar, in place of the line above.
welcome-hello-all-line-bar = বারের বাম প্রান্তের মেনু বোতামে সবগুলো দেখা যায়।

# First point on the open-the-ring page.
welcome-ring-edge = কিনারায় ঠেকান

# Line under it.
welcome-ring-edge-line = যেকোনো কিনারা চলে, এমনকি উইন্ডো পুরো স্ক্রিন জুড়ে থাকলেও।

# Second point, when one click opens the ring.
welcome-ring-click-one = একবার ক্লিক করুন

# Second point, when the edge is set to a double click.
welcome-ring-click-two = ডাবল ক্লিক করুন

# Line under either.
welcome-ring-click-line = রিং স্ক্রিনের মাঝখানে খোলে।
# Second point on the open-the-menu page. Shown when the desktop has the bar, in place of the points about the edge and the clicks.
welcome-ring-menu-bar = মেনু বোতামে ক্লিক করুন
# Line under it.
welcome-ring-menu-line-bar = এটি বারের বাম প্রান্তে।

# Fourth point.
welcome-ring-super = অথবা Super কী চাপুন

# Line under it.
welcome-ring-super-line = এতে প্রায়ই Windows-এর লোগো থাকে।

# Last point.
welcome-ring-close = বন্ধ করুন

# Line under it.
welcome-ring-close-line = এর বাইরে যেকোনো জায়গায় ক্লিক করুন, অথবা Escape চাপুন।
# First point on the open-the-ring page, beside a small picture of the ring with letters typed. All apps is the ring's button, as the desktop names it.
welcome-ring-type = রিং-এ থাকে পছন্দের অ্যাপ। যেকোনো অ্যাপ খুঁজতে টাইপ করুন, অথবা “সব অ্যাপ” খুলুন।
# First point on the open-the-menu page, beside a small picture of the menu with letters typed. Shown when the desktop has the bar.
welcome-ring-type-bar = অ্যাপ খুঁজতে টাইপ করুন
# Line under it.
welcome-ring-type-line-bar = মেনু মিলে যাওয়া অ্যাপে ছোট হয়ে আসে। Enter প্রথমটি খোলে।

# Point on the files page, marked on the Trash.
welcome-files-trash = ট্র্যাশ

# Line under it.
welcome-files-trash-line = মুছে ফেলা ফাইল ট্র্যাশ খালি না করা পর্যন্ত সেখানে অপেক্ষা করে।

# Point on the software page, marked on the search box in the picture of Apps.
welcome-software-search = যেকোনো অ্যাপ খুঁজুন

# Line under it.
welcome-software-search-line = একটি নাম লিখুন, অথবা বাঁ দিকে ধরন ধরে দেখুন।

# Point on the software page, marked on an app's install button.
welcome-software-install = এক ক্লিকেই ইনস্টল

# Line under it.
welcome-software-install-line = শুধু একজনের জন্য, পাসওয়ার্ড ছাড়াই ইনস্টল হয়।

# Fourth point on the administrator password page.
welcome-admin-care = শুধু শুরু করা কাজের জন্য

# Line under it.
welcome-admin-care-line = পরিবর্তনটি নিজে চাইলেই এটি লিখুন, কোনো ওয়েবসাইট বা বার্তা বলছে বলে কখনও নয়।

# Head of the made-up password window in the picture on that page.
welcome-admin-sample-title = প্রশাসকের পাসওয়ার্ড

# What the made-up password window asks.
welcome-admin-sample-message = কম্পিউটারের সব ব্যবহারকারীর জন্য একটি প্রোগ্রাম ইনস্টল করতে প্রমাণীকরণ প্রয়োজন।

# The line under it in the made-up window.
welcome-admin-sample-note = অনুমতি দিতে পাসওয়ার্ড লিখুন।

# The main button of the made-up window.
welcome-admin-sample-allow = অনুমতি দিন

# First point on the crash reports page.
welcome-reports-anon = নামহীন

# Line under it.
welcome-reports-anon-line = রিপোর্টে কখনও নাম, ইমেল ঠিকানা বা কম্পিউটারের নাম থাকে না।

# Second point.
welcome-reports-private = ব্যক্তিগত কিছু নয়

# Line under it.
welcome-reports-private-line = কোনো ফাইল, পাসওয়ার্ড বা Wi-Fi নাম থাকে না। ফোল্ডারের নাম, অন্য নাম ও ইমেল ঠিকানা মুছে দেওয়া হয়।

# Point on the marks page, marked on the top edge of the picture.
welcome-marks-where = স্ক্রিনের ওপরের মাঝখানে

# Line under it.
welcome-marks-where-line = কোনো প্রোগ্রাম ব্যক্তিগত কিছু ব্যবহার করার সময় এটি সব উইন্ডোর ওপরে থাকে।

# Head of the key of colours on the marks page.
welcome-marks-key = প্রতিটি রঙের মানে

# Point on the snapshots page, marked on the list.
welcome-snap-back = এক ক্লিকে ফিরে যান

# Line under it.
welcome-snap-back-line = সিস্টেমকে সেই মুহূর্তে যেমন ছিল তেমন করে দেয়।

# Point on the snapshots page, marked on the camera button.
welcome-snap-take = এখনই একটি নিন

# Line under it.
welcome-snap-take-line = যেকোনো সময় করা যায়, নতুন কিছু চেষ্টার আগে।

# Head of the column of the made-up word sheet that holds what Trindle says.
welcome-words-sheet-said = Trindle বলে

# Head of the column that holds the person's own words.
welcome-words-sheet-yours = নিজস্ব শব্দ

# Made-up own words in the sheet, in place of "Start using Trindle".
welcome-words-sheet-start = শুরু

# Made-up own words in the sheet, in place of "Install the chosen apps".
welcome-words-sheet-install = সব নিয়ে নিন

# Made-up own words in the sheet, in place of "Close".
welcome-words-sheet-close = সমাপ্ত

# What the screen reader says for the screenshot of the ring.
welcome-picture-ring-shot = খোলা রিং। বাইরের দিকে অ্যাপ, মাঝখানে দ্রুত সুইচ ও সময়, আর নিচে সব অ্যাপের বোতাম। সংখ্যা দিয়ে প্রতিটি অংশ চিহ্নিত।
# Shown when the desktop has the bar, in place of the message above.
welcome-picture-ring-shot-bar = স্ক্রিনের নিচ বরাবর বার, তার মেনু খোলা। অ্যাপে মেনু ভরা, স্লাইডার ও সুইচ মেনুর বাঁ কলামে, মেনু বোতাম বারের বাম প্রান্তে আর সময় ডান প্রান্তে। সংখ্যা দিয়ে প্রতিটি অংশ চিহ্নিত।

# What the screen reader says for the moving picture of opening the ring.
welcome-picture-ring-open = একটি স্ক্রিন। পয়েন্টার একেবারে ওপরের কিনারায় গিয়ে ক্লিক করে, আর রিং মাঝখানে খোলে। তারপর Super কী চাপা হয় এবং এটি আবার খোলে।
# Shown when the desktop has the bar, in place of the message above.
welcome-picture-ring-open-bar = একটি স্ক্রিন, নিচ বরাবর বার আর তার মেনু খোলা। পয়েন্টার বাম প্রান্তের মেনু বোতামে। স্ক্রিনের নিচে Super কী, এটিও মেনু খোলে।

# What the screen reader says for the screenshot of Folders.
welcome-picture-folders = Folders-এ হোম ফোল্ডার দেখা যাচ্ছে, তাতে ডকুমেন্টস, ডাউনলোডস, মিউজিক ও ছবি আছে। সংখ্যা দিয়ে প্রতিটি অংশ চিহ্নিত।

# What the screen reader says for the screenshot of Apps.
welcome-picture-apps = অ্যাপস, আবিষ্কার পাতায় খোলা, একটি খোঁজার বাক্স ও জনপ্রিয় অ্যাপ নিয়ে, প্রতিটির ইনস্টল বোতাম আছে। সংখ্যা দিয়ে প্রতিটি অংশ চিহ্নিত।

# What the screen reader says for the screenshot of the Plugins page in Apps.
welcome-picture-plugins-shot = অ্যাপস, প্লাগইন পাতায় খোলা: প্রতিটি প্লাগইন কী চায় তা সহ এবং একটি ইনস্টল বোতাম।

# What the screen reader says for the screenshot of the report window.
welcome-picture-report = সমস্যা জানান বা মতামত দিন উইন্ডো: সমস্যার বর্ণনার জন্য একটি বাক্স, আর রিপোর্টে কী থাকে তা বলা একটি লাইন।

# What the screen reader says for the screenshot of Settings, Snapshots.
welcome-picture-snapshots = সেটিংস, স্ন্যাপশট: স্ন্যাপশটের তালিকা, প্রতিটিতে ফিরে যাওয়ার বোতাম, এবং এখনই একটি নেওয়ার বোতাম। সংখ্যা দিয়ে প্রতিটি অংশ চিহ্নিত।

# What the screen reader says for the picture of the password window.
welcome-picture-admin = ঝাপসা স্ক্রিনের ওপরে প্রশাসকের পাসওয়ার্ড উইন্ডো, সবার জন্য একটি প্রোগ্রাম ইনস্টল করতে পাসওয়ার্ড চাইছে।

# What the screen reader says for the picture of the marks at the top of the screen.
welcome-picture-marks = একটি স্ক্রিনের ওপরের অংশ, ওপরের কিনারার মাঝখান থেকে ঝুলে আছে তিনটি অর্ধবৃত্ত, প্রতিটি নিজের রঙে।

# What the screen reader says for the picture of a word sheet.
welcome-picture-sheet = একটি শব্দের শিট: বাঁ দিকে Trindle যা বলে, ডান দিকে কারও নিজের শব্দ।

# First point on the plugins page.
welcome-plugins-in-apps = অ্যাপসে, প্লাগইনের নিচে

# Line under it.
welcome-plugins-in-apps-line = প্রতিটি প্লাগইন তালিকায় আসার আগে পরীক্ষা করা হয়, আর এক ক্লিকে ইনস্টল হয়।

# Second point on the plugins page.
welcome-plugins-allowed = শুধু যা অনুমতি পায়

# Line under it.
welcome-plugins-allowed-line = প্রতিটি প্লাগইন বলে তার কী দরকার, আর চলে নিজের আলাদা বাক্সে।

# Head of the list of plugins on offer now, read from the catalogue.
welcome-plugins-now = এখন পাওয়া যাচ্ছে

# Above the list of what an answer on the first page adds, for someone new to Linux.
welcome-level-adds = গোড়ার কথা যোগ করে:

# Above the list for someone who has used Linux.
welcome-level-shows = যা Trindle-এর নিজস্ব তা দেখায়:

# In the card for someone who has used Trindle: where the tour is found again.
welcome-level-again = সব অ্যাপ থেকে স্বাগতম আবার খুলুন।
welcome-beta-heading = Trindle বিটা
welcome-beta-line = আপনার মতামত আমাদের কাছে খুবই গুরুত্বপূর্ণ।
welcome-beta-send = সমস্যা জানান বা মতামত দিন

# What the screen reader says for the picture on the Good to know card about boxes.
welcome-picture-know-boxes = অ্যাপস, অনুমতি। কোনো প্রোগ্রাম নেটওয়ার্ক ব্যবহার করলে বা ফাইল খুললে জানানোর সুইচ।

# What the screen reader says for the picture on the Good to know card about updates.
welcome-picture-know-updates = অ্যাপস, আপডেট: নিরাপত্তা আপডেট সুইচ, চালু, প্রতিদিন।

# What the screen reader says for the picture on the Good to know card about the ring.
welcome-picture-know-ring = রিংয়ের মাঝখান: সময়ের ওপরে সেটিংস, অ্যাপস ও আরও কিছুর গোল বোতাম।
# Shown when the desktop has the bar, in place of the message above.
welcome-picture-know-ring-bar = বারের বাম প্রান্ত। সেটিংস ও অ্যাপস টুল বোতামে খোলা তালিকায় আছে।

# What the screen reader says for the picture on the Good to know card about Help.
welcome-picture-know-help = সেটিংসের তালিকা, নিচে সাহায্য।

# Title of the firewall page.
welcome-page-firewall = ফায়ারওয়াল

# The one sentence under the firewall page's title.
welcome-sentence-firewall = অন্য কম্পিউটার যুক্ত হতে পারবে কিনা তা ঠিক করুন।

# Heading of the first point on the firewall page.
welcome-firewall-on = ইনকামিং সংযোগ বন্ধ করে

# Line under it.
welcome-firewall-on-line = কম্পিউটার আগে যোগাযোগ না করলে নেটওয়ার্কের অন্য ডিভাইস তাতে পৌঁছাতে পারে না। ব্রাউজ করা, আপডেট ও প্রিন্টার তবু চলে।

# Heading of the second point on the firewall page.
welcome-firewall-ports = পোর্ট বন্ধ থাকে

# Line under it.
welcome-firewall-ports-line = কম্পিউটারের কোনো প্রোগ্রামে অন্যরা যুক্ত হলে, যেমন গেম সার্ভার, সেটিংসের ফায়ারওয়াল ও ব্লক করা অংশে তার পোর্ট খুলতে হবে।

# The question on the firewall page.
welcome-firewall-question = ফায়ারওয়াল চালু করবেন?

# Answer: switch the firewall on.
welcome-firewall-yes = চালু করুন

# Answer: leave the firewall off.
welcome-firewall-no = বন্ধ থাকুক

# Tooltip of the two answers.
welcome-firewall-choice = ফায়ারওয়াল

# Small note under the answers.
welcome-firewall-settings = পরে সেটিংসের ফায়ারওয়াল ও ব্লক করা অংশে বদলানো যায়।

# Red words when the firewall could not be switched and no reason was given.
welcome-firewall-not-changed = Trindle ফায়ারওয়াল বদলাতে পারেনি।

# What the firewall page's picture shows, for the screen reader.
welcome-picture-firewall = সেটিংস, ফায়ারওয়াল ও ব্লক করা। এতে ফায়ারওয়াল সুইচ ও একটি খোলা পোর্ট দেখা যায়।


# Title of the closing step shown when the computer has no internet connection.
welcome-connect-title = ইন্টারনেটে সংযুক্ত হন

# The one line under that title.
welcome-connect-line = আপডেট ও নতুন অ্যাপের জন্য একটি সংযোগ লাগে।

# Small button of that step that opens the network settings.
welcome-connect-choose = নেটওয়ার্ক সেটিংস

# Main button of that step, that ends the tour without a connection.
welcome-connect-skip = বাদ দিন

# Shown on that step while the Wi-Fi networks nearby are being found.
welcome-wifi-looking = নেটওয়ার্ক খোঁজা হচ্ছে

# Shown on that step when the computer has no Wi-Fi.
welcome-wifi-none = কম্পিউটারে Wi-Fi নেই।

# Shown on that step when Wi-Fi is switched off.
welcome-wifi-off = Wi-Fi বন্ধ আছে।

# Button that switches Wi-Fi on.
welcome-wifi-turn-on = Wi-Fi চালু করুন

# Line at the bottom of that step.
welcome-wifi-cable = নেটওয়ার্ক তারেও চলে।

# Button beside a Wi-Fi network that joins it. $name is the network's name.
welcome-wifi-connect = { $name }-এ যুক্ত হন

# Beside the spinner on a network while it is being joined.
welcome-wifi-joining = যুক্ত হচ্ছে

# Beside the network the computer is joined to.
welcome-wifi-connected = যুক্ত আছে

# The box for a Wi-Fi network's password.
welcome-wifi-password = পাসওয়ার্ড

# Buttons beside the password box.
welcome-wifi-join = যুক্ত হন

welcome-wifi-cancel = বাতিল করুন

# Shown in red under the password box when the password was wrong.
welcome-wifi-wrong-password = পাসওয়ার্ড ভুল।

# Shown in red when a network could not be joined. $name is the network's name.
welcome-wifi-failed = { $name }-এ যুক্ত হওয়া যায়নি।

welcome-page-style = রিং বা বার
welcome-sentence-style = একটি বেছে নিন; সেটিংসে পরে বদলানো যাবে।
welcome-style-ring = রিং
welcome-style-ring-line = অ্যাপ বৃত্তাকারে, পর্দার মাঝখানে।
welcome-style-bar = বার
welcome-style-bar-line = অ্যাপ পর্দার নিচে একটি বারে।
welcome-connect-button = সংযোগ করুন
welcome-offline-title = সংযুক্ত নয়
welcome-offline-line = অ্যাপ ইনস্টল করতে ইন্টারনেটে সংযুক্ত হন।
welcome-app-image-viewer = ইমেজ ভিউয়ার
welcome-app-document-viewer = ডকুমেন্ট ভিউয়ার
welcome-app-video-player = ভিডিও প্লেয়ার
welcome-wifi-failed-timed-out = { $name }: সময় শেষ।
welcome-wifi-failed-refused = { $name }: রাউটার প্রত্যাখ্যান করেছে।
welcome-wifi-failed-weak = { $name }: সিগন্যাল দুর্বল।
# At the foot of an apps page once Firefox, which is installed, has been unticked.
welcome-browser-goes = Firefox সরিয়ে ফেলা হবে।
# The main button when taking Firefox off is all there is to do.
welcome-browser-remove = Firefox সরান
# In red at the foot when Firefox did not come off. $why is the reason, in Flatpak's words.
welcome-browser-kept = Trindle Firefox সরাতে পারেনি। { $why }
# Name in the list of what starts at login, there only while Firefox still has to be installed.
welcome-browser-login = Firefox ইনস্টল করুন
