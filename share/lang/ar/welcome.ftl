
# machine translated (Arabic), not yet reviewed by a person.

# Name of the welcome window, and the title of its first page.
welcome-title = مرحبًا بك في Trindle

# Title of the second page, about opening the ring.
welcome-page-ring = افتح الحلقة
# Shown when the desktop has the bar, in place of the title above: the page about opening the menu.
welcome-page-ring-bar = افتح القائمة

# Title of the third page, where the first apps are picked.
welcome-page-apps = اختر التطبيقات

# Title of the fourth page, where more apps are picked.
welcome-page-more-apps = المزيد للاختيار

# Title of the fifth page, about plugins.
welcome-page-plugins = الإضافات تضيف المزيد

# Title of the sixth page, about crash reports.
welcome-page-reports = ساعد في إصلاح Trindle

# Title of the last page, with a few things worth knowing.
welcome-page-know = معلومات مفيدة

# Sentence under the title of the first page.
welcome-sentence-hello = كل ما يلزم موجود في دائرة واحدة تسمى الحلقة.
# Shown when the desktop has the bar, in place of the sentence above.
welcome-sentence-hello-bar = كل ما يلزم موجود في الشريط أو في قائمته.

# Sentence under the title of the third page.
welcome-sentence-apps = التطبيقات هنا هي حزم Flatpak من Flathub.

# Sentence under the title of the fourth page.
welcome-sentence-more-apps = التطبيقات هنا هي حزم Flatpak من Flathub.

# Sentence under the title of the fifth page.
welcome-sentence-plugins = الإضافات أدوات إضافية من Apps، ولا تفعل إلا ما يُسمح به.

# Sentence under the title of the last page.
welcome-sentence-know = بضعة أشياء تميّز Trindle.

# Top right of every page: where the person is in the tour.
welcome-step = الخطوة { $n } من { $total }

# Read out by the screen reader when a page opens: its title, where it is in the tour, then its sentence.
welcome-page-spoken = { $title }. الخطوة { $n } من { $total }. { $sentence }

# Note written in the file that marks the tour as seen (welcome-done in the settings folder).
welcome-done-file-note = شوهدت جولة الترحيب، وتُفتح من كل التطبيقات. احذف الملف لرؤيتها مرة أخرى عند تسجيل الدخول التالي.

# Name of the round button at the foot that closes the tour.
welcome-close = إغلاق

# Name of the round button at the foot that goes to the page before.
welcome-back = رجوع

# Name of the main button at the foot of most pages, that goes to the next page.
welcome-next = التالي

# SAFETY: needs a human review before it ships
# Name of the main button at the foot of the apps page once some are picked.
welcome-install = تثبيت التطبيقات المختارة

# Name of the main button at the foot of the last page, that ends the tour.
welcome-start = ابدأ استخدام Trindle

# Foot of the apps pages while the computer is offline.
welcome-offline = اتصل بالإنترنت لتثبيت التطبيقات.

# Name of the round button at the foot that installs the failed apps again.
welcome-retry = حاول مرة أخرى

# Foot while apps are going in: their names.
welcome-installing = جارٍ تثبيت { $names }.

# Foot while apps are going in: their names, then how long is left.
welcome-installing-left = جارٍ تثبيت { $names }، { $left }.

# Foot after apps went in: they are in the ring now.
welcome-installed =
    { $n ->
        [zero] { $names } في الحلقة الآن.
        [one] { $names } في الحلقة الآن.
        [two] { $names } في الحلقة الآن.
        [few] { $names } في الحلقة الآن.
        [many] { $names } في الحلقة الآن.
       *[other] { $names } في الحلقة الآن.
    }
# Foot after apps went in: they are in the menu now. Shown when the desktop has the bar, in place of the message above.
welcome-installed-bar =
    { $n ->
        [zero] { $names } في القائمة الآن.
        [one] { $names } في القائمة الآن.
        [two] { $names } في القائمة الآن.
        [few] { $names } في القائمة الآن.
        [many] { $names } في القائمة الآن.
       *[other] { $names } في القائمة الآن.
    }

# Red line at the foot when the apps could not be installed, with what Flatpak said.
welcome-failed = تعذّر على Trindle تثبيت التطبيقات. { $why }

# Said when Flatpak gave no reason for the apps not going in.
welcome-flatpak-refused = لم يثبّتها Flatpak.

# Foot of the apps pages: the apps picked so far.
welcome-chosen = المختار: { $names }.

# Names of apps when there are more than three: the first two, then how many others.
welcome-named-more = { $first } و{ $second } و{ $more } آخرين

# Head of a card of apps: web browsers.
welcome-kind-browser = متصفح الويب

# Head of a card of apps: email programs.
welcome-kind-email = البريد الإلكتروني

# Head of a card of apps: chat programs.
welcome-kind-chat = المحادثة

# Head of a card of apps: office programs.
welcome-kind-office = المكتب

# Head of a card of apps: music and video players.
welcome-kind-media = الموسيقى والفيديو

# Head of a card of apps: pictures and drawing.
welcome-kind-pictures = الصور والرسم

# Head of a card of apps: notes and passwords.
welcome-kind-notes = الملاحظات وكلمات المرور

# Head of a card of apps: PDF readers and games.
welcome-kind-pdf = PDF والألعاب

# Shown in a card of apps when none of them is on Flathub.
welcome-kind-empty = لا شيء من هذه على Flathub الآن.

# Beside an app that has been installed.
welcome-app-installed = مثبّت

welcome-flatpak-off = Flatpak متوقف
welcome-flatpak-needed = تحتاج التطبيقات في هذه الصفحة إلى Flatpak.
welcome-flatpak-switch = Flatpak
welcome-flatpak-not-on = لم يتم تشغيل Flatpak.
# Beside an app that is going in now.
welcome-app-installing = جارٍ التثبيت

# Name of the round button on an app's row that picks it, once picked.
welcome-app-picked = { $name }، مختار

# Name of the round button on an app's row that picks it.
welcome-app-pick = اختر { $name }

# Head of the card that lists the plugins on offer.
welcome-plugins-card = الإضافات

# Name of the button that opens Apps at its Plugins page.
welcome-plugins-open = فتح الإضافات في التطبيقات

# Said in the plugins card while there are none to show.
welcome-plugins-none = الإضافات المتاحة موجودة في Apps.

# The one question about crash reports.
welcome-reports-question = إرسال تقرير عند حدوث مشكلة، للمساعدة في إصلاح Trindle؟ يُعرض التقرير دائمًا أولًا.

# Second note under the question about crash reports.
welcome-reports-settings = قابل للتغيير من الإعدادات، ضمن تقارير المشكلات.

# SAFETY: needs a human review before it ships
# The answer that turns crash reports off.
welcome-reports-no = لا

# SAFETY: needs a human review before it ships
# The answer that turns crash reports on.
welcome-reports-yes = نعم، المراجعة أولاً

# SAFETY: needs a human review before it ships
# Name the screen reader gives to the choice between the two answers.
welcome-reports-choice = إرسال تقرير عند حدوث مشكلة

# Head of a card on the last page.
welcome-know-boxes = التطبيقات تعمل في صناديقها الخاصة

# Line in that card.
welcome-know-boxes-line = تعرض صفحة الأذونات في التطبيقات ما يمكن لكل تطبيق استخدامه.

# Head of a card on the last page.
welcome-know-updates = تحديثات الأمان تُثبَّت تلقائيًا

# Line in that card.
welcome-know-updates-line = تُثبَّت كل يوم دون سؤال. أما التحديثات الأخرى فتنتظر التثبيت.

# Head of a card on the last page.
welcome-know-ring = الإعدادات والتطبيقات في الحلقة
# Head of a card on the last page. Shown when the desktop has the bar, in place of the head above.
welcome-know-ring-bar = الإعدادات والتطبيقات على الشريط

# Line in that card.
welcome-know-ring-line = هي في وسط الحلقة، فوق الوقت.
# Line in that card. Shown when the desktop has the bar, in place of the line above.
welcome-know-ring-line-bar = هي في قائمة الأدوات في الطرف الأيمن.

# Head of a card on the last page.
welcome-know-help = المساعدة في الإعدادات

# Line in that card.
welcome-know-help-line = تُفتح الجولة مرة أخرى من كل التطبيقات، حيث اسمها الترحيب.

# Title of the first page, which asks how much the person knows.
welcome-page-level = مستوى الخبرة

# Sentence under that title.
welcome-sentence-level = اختر الأقرب، فتتخطى الجولة ما هو معروف.

# Name of the answer for someone who has not used Linux.
welcome-level-new = جديد على Linux

# Line in that answer's card.
welcome-level-new-line = كل صفحة، بما في ذلك طريقة عمل أي سطح مكتب Linux.

# Name of the answer for someone who has used Linux.
welcome-level-linux = استخدمت Linux من قبل

# Line in that answer's card.
welcome-level-linux-line = ما يميّز Trindle فقط. تُتخطى أساسيات Linux.

# Name of the answer for someone who has used Trindle.
welcome-level-trindle = استخدمت Trindle من قبل

# Line in that answer's card.
welcome-level-trindle-line = تُغلق الجولة الآن ولن تظهر مرة أخرى.

# Title of the page about files and folders.
welcome-page-files = الملفات

# Sentence under that title.
welcome-sentence-files = كل الملفات في المجلد الرئيسي.

# Title of the page about getting software.
welcome-page-software = الحصول على البرامج

# Sentence under that title.
welcome-sentence-software = التطبيقات تأتي من Apps، لا من ملفات إعداد منزَّلة من الويب.

# Title of the page about the administrator password.
# SAFETY: needs a human review before it ships
welcome-page-admin = كلمة مرور المسؤول

# Sentence under that title.
welcome-sentence-admin = قبل أي تغيير يشمل الحاسوب كله، تُطلب كلمة مرور.

# Title of the page about snapshots.
welcome-page-snapshots = اللقطات

# Sentence under that title.
welcome-sentence-snapshots = يحفظ Trindle نسخًا من النظام، فيمكن التراجع عن أي تحديث.

# Title of the page about the person's own words.
welcome-page-words = كلمات مخصصة

# Sentence under that title.
welcome-sentence-words = تغيير أي كلمة يعرضها Trindle، أو إضافة لغة أخرى.

# Head of a card on the files page.
welcome-files-home = مجلد رئيسي

# Line in that card.
welcome-files-home-line = المستندات والتنزيلات والصور بداخله. تفتح Folders عنده.

# Head of a card on the files page.
welcome-files-drives = بلا حروف أقراص

# Line in that card.
welcome-files-drives-line = تظهر ذاكرة USB أو قرص آخر في Folders عند توصيلها.

# Head of a card on the files page.
welcome-files-hidden = ملفات مخفية

# Line in that card.
welcome-files-hidden-line = الملفات والمجلدات التي يبدأ اسمها بنقطة، مثل .config، تكون مخفية. وهي تحمل إعدادات تطبيق.

# Head of a card on the software page.
welcome-software-exe = بلا ملفات إعداد

# Line in that card.
welcome-software-exe-line = ملفات إعداد Windows، التي تنتهي بـ .exe، لا تعمل هنا. ابحث عن التطبيق في Apps بدلًا من ذلك.

# Head of a card on the software page.
welcome-software-updates = التحديثات في مكان واحد

# Line in that card.
welcome-software-updates-line = تُبقي Apps وSettings كل شيء محدّثاً، فلا يحتاج أي تطبيق إلى محدّث خاص به.

# Head of a card on the administrator password page.
welcome-admin-why = لماذا يسأل

# Line in that card.
# SAFETY: needs a human review before it ships
welcome-admin-why-line = التثبيت للجميع أو تغيير قرص يؤثر في كل المستخدمين. لذلك يطلب الحاسوب كلمة مرور أولًا.

# Head of a card on the administrator password page.
welcome-admin-who = كلمة مرور من

# Line in that card.
welcome-admin-who-line = كلمة مرور مسؤول، وهي عادة المستخدمة لتسجيل الدخول.

# Head of a card on the administrator password page.
welcome-admin-not = متى لا يسأل

# Line in that card.
welcome-admin-not-line = غير لازمة للتطبيقات المثبتة لشخص واحد فقط، ولا للملفات الشخصية.

# Head of a card on the snapshots page.
welcome-snap-taken = تؤخذ تلقائيًا

# Line in that card.
welcome-snap-taken-line = في نظام Btrfs يأخذ Trindle لقطة قبل كل تغيير في البرامج وبعده.

# Head of a card on the snapshots page.
welcome-snap-boot = إن لم يبدأ التشغيل

# Line in that card.
welcome-snap-boot-line = في قائمة الإقلاع، اختر Trindle snapshots، ثم اختر لقطة.

# Head of a card on the custom words page.
welcome-words-change = غيّر كلمة

# Line in that card.
welcome-words-change-line = ابحث عن أي كلمة يعرضها Trindle واكتب بديلًا. مثلًا، استبدل "Click here to open the file" بـ "Open it, brew".

# Head of a card on the custom words page.
welcome-words-share = شارك ورقة

# Line in that card.
welcome-words-share-line = صدّر الكلمات إلى ملف، أو استورد ملفًا من صديق. يفحصه Trindle قبل استخدامه.

# Head of a card on the custom words page.
welcome-words-all = كل البرامج دفعة واحدة

# Line in that card.
welcome-words-all-line = يحصل Trindle كله على كلماته من مكان واحد، فيظهر أي تغيير في كل مكان.

# Line under the cards on the custom words page, saying where it is done.
welcome-words-where = توجد في Settings، ضمن Region and language. تشرحها Help خطوة بخطوة.

# Name of the round button that opens that Settings page.
welcome-words-open = افتح Region and language

# Sentence under the title of the open-the-ring page, when one click at the edge opens it.
welcome-sentence-ring-one = ادفع المؤشر نحو أي حافة من الشاشة وانقر مرة واحدة.

# Sentence under the title of the open-the-ring page, when the edge is set to a double click.
welcome-sentence-ring-two = ادفع المؤشر نحو أي حافة من الشاشة وانقر نقرًا مزدوجًا.
# Sentence under the title of the open-the-menu page. Shown when the desktop has the bar, in place of the two sentences above.
welcome-sentence-ring-bar = انقر زر القائمة في الطرف الأيمن من الشريط.

# Sentence under the title of the crash reports page.
welcome-sentence-reports-plain = التقارير مجهولة المصدر، وكل تقرير يساعد في إصلاح المشكلة.

# Title of the page about the half circles at the top of the screen that show what is in use.
welcome-page-marks = العلامات في الأعلى

# Sentence under that title.
welcome-sentence-marks = نصف الدائرة في الأعلى يعني أن برنامجًا يستخدم شيئًا خاصًا.

# Under each answer on the first page: how many pages that answer shows.
welcome-level-pages =
    { $n ->
        [zero] { $n } صفحة
        [one] صفحة واحدة
        [two] صفحتان
        [few] { $n } صفحات
        [many] { $n } صفحة
       *[other] { $n } صفحة
    }

# Under the answer for someone who has used Trindle.
welcome-level-closes = تُغلق الجولة

# First point on the ring page, marked on the picture: the apps round the outside.
welcome-hello-apps = التطبيقات

# Line under it.
welcome-hello-apps-line = هي حول الحلقة من الخارج. انقر بزر الفأرة الأيمن على أحدها لإبقائه هناك.
# Shown when the desktop has the bar, in place of the line above: the apps are in the menu, and keeping one puts it on the bar.
welcome-hello-apps-line-bar = هي في القائمة. انقر بزر الفأرة الأيمن على أحدها لإبقائه على الشريط.

# Second point: the round buttons in the middle.
welcome-hello-switches = مفاتيح سريعة

# Line under it.
welcome-hello-switches-line = الصوت وWi-Fi وBluetooth وغيرها. كل منها بنقرة واحدة.
# Second point on the first page, marked on the picture. Shown when the desktop has the bar, in place of the head of the quick switches: the sliders and switches in the menu's left column.
welcome-hello-switches-bar = أشرطة تمرير ومفاتيح
# Line under it. Shown when the desktop has the bar, in place of the line above.
welcome-hello-switches-line-bar = أشرطة تمرير للصوت والسطوع، ومفاتيح للميكروفون وBluetooth وWi-Fi.

# Third point: the clock.
welcome-hello-time = الوقت والتاريخ

# Line under it.
welcome-hello-time-line = دائمًا في الوسط.
# Shown when the desktop has the bar, in place of the line above.
welcome-hello-time-line-bar = هو في الطرف الأيسر من الشريط.

# Fourth point: the button at the bottom of the middle that lists every app.
welcome-hello-all = كل التطبيقات

# Line under it.
welcome-hello-all-line = الزر في الأسفل يعرضها كلها.
# Shown when the desktop has the bar, in place of the line above.
welcome-hello-all-line-bar = زر القائمة في الطرف الأيمن من الشريط يعرضها كلها.

# First point on the open-the-ring page.
welcome-ring-edge = ادفع نحو حافة

# Line under it.
welcome-ring-edge-line = أي حافة تصلح، حتى لو كانت نافذة تملأ الشاشة.

# Second point, when one click opens the ring.
welcome-ring-click-one = انقر مرة واحدة

# Second point, when the edge is set to a double click.
welcome-ring-click-two = انقر نقرًا مزدوجًا

# Line under either.
welcome-ring-click-line = تفتح الحلقة في وسط الشاشة.
# Second point on the open-the-menu page. Shown when the desktop has the bar, in place of the points about the edge and the clicks.
welcome-ring-menu-bar = انقر زر القائمة
# Line under it.
welcome-ring-menu-line-bar = هو في الطرف الأيمن من الشريط.

# Fourth point.
welcome-ring-super = أو اضغط مفتاح Super

# Line under it.
welcome-ring-super-line = غالبًا عليه شعار Windows.

# Last point.
welcome-ring-close = أغلقها

# Line under it.
welcome-ring-close-line = انقر في أي مكان خارجها، أو اضغط Escape.
# First point on the open-the-ring page, beside a small picture of the ring with letters typed. All apps is the ring's button, as the desktop names it.
welcome-ring-type = الحلقة تضم المفضلة. اكتب للعثور على أي تطبيق، أو افتح «كل التطبيقات».
# First point on the open-the-menu page, beside a small picture of the menu with letters typed. Shown when the desktop has the bar.
welcome-ring-type-bar = اكتب للعثور على تطبيق
# Line under it.
welcome-ring-type-line-bar = تضيق القائمة إلى التطبيقات المطابقة. يفتح Enter أولها.

# Point on the files page, marked on the Trash.
welcome-files-trash = سلة المهملات

# Line under it.
welcome-files-trash-line = يبقى الملف المحذوف هناك حتى تُفرَّغ السلة.

# Point on the software page, marked on the search box in the picture of Apps.
welcome-software-search = ابحث عن أي تطبيق

# Line under it.
welcome-software-search-line = اكتب اسمًا، أو تصفّح حسب النوع من اليسار.

# Point on the software page, marked on an app's install button.
welcome-software-install = نقرة واحدة تثبّته

# Line under it.
welcome-software-install-line = يُثبَّت لشخص واحد فقط، بلا كلمة مرور.

# Fourth point on the administrator password page.
welcome-admin-care = لما بدأ تشغيله فقط

# Line under it.
welcome-admin-care-line = تُكتب فقط لتغيير طُلب شخصيًا، لا لأن موقعًا أو رسالة تطلب ذلك.

# Head of the made-up password window in the picture on that page.
welcome-admin-sample-title = كلمة مرور المسؤول

# What the made-up password window asks.
welcome-admin-sample-message = يلزم التحقق من الهوية لتثبيت برنامج لكل من يستخدم الحاسوب.

# The line under it in the made-up window.
welcome-admin-sample-note = اكتب كلمة المرور للسماح بذلك.

# The main button of the made-up window.
welcome-admin-sample-allow = اسمح

# First point on the crash reports page.
welcome-reports-anon = مجهول المصدر

# Line under it.
welcome-reports-anon-line = لا يحتوي التقرير أبدًا على اسم أو بريد إلكتروني أو اسم الحاسوب.

# Second point.
welcome-reports-private = لا شيء خاص

# Line under it.
welcome-reports-private-line = لا ملفات ولا كلمات مرور ولا أسماء Wi-Fi. وتُمحى أسماء المجلدات والأسماء الأخرى وعناوين البريد الإلكتروني.

# Point on the marks page, marked on the top edge of the picture.
welcome-marks-where = وسط أعلى الشاشة

# Line under it.
welcome-marks-where-line = تبقى فوق كل نافذة ما دام برنامج يستخدم شيئًا خاصًا.

# Head of the key of colours on the marks page.
welcome-marks-key = ماذا يعني كل لون

# Point on the snapshots page, marked on the list.
welcome-snap-back = ارجع بنقرة واحدة

# Line under it.
welcome-snap-back-line = يعيد النظام كما كان في تلك اللحظة.

# Point on the snapshots page, marked on the camera button.
welcome-snap-take = التقط لقطة الآن

# Line under it.
welcome-snap-take-line = يمكن فعل ذلك في أي وقت، قبل تجربة شيء جديد.

# Head of the column of the made-up word sheet that holds what Trindle says.
welcome-words-sheet-said = ما يقوله Trindle

# Head of the column that holds the person's own words.
welcome-words-sheet-yours = كلمات مخصصة

# Made-up own words in the sheet, in place of "Start using Trindle".
welcome-words-sheet-start = ابدأ

# Made-up own words in the sheet, in place of "Install the chosen apps".
welcome-words-sheet-install = ثبّتها كلها

# Made-up own words in the sheet, in place of "Close".
welcome-words-sheet-close = إنهاء

# What the screen reader says for the screenshot of the ring.
welcome-picture-ring-shot = الحلقة مفتوحة: التطبيقات حولها من الخارج، والمفاتيح السريعة والوقت في الوسط، وزر كل التطبيقات في الأسفل. تشير الأرقام إلى كل جزء.
# Shown when the desktop has the bar, in place of the message above.
welcome-picture-ring-shot-bar = الشريط على امتداد أسفل الشاشة، وقائمته مفتوحة. التطبيقات تملأ القائمة، وأشرطة التمرير والمفاتيح في عمودها الأيمن، وزر القائمة في الطرف الأيمن من الشريط، والوقت في الطرف الأيسر. تشير الأرقام إلى كل جزء.

# What the screen reader says for the moving picture of opening the ring.
welcome-picture-ring-open = شاشة. يتحرك المؤشر إلى الحافة العليا تمامًا وينقر، فتفتح الحلقة في الوسط. ثم يُضغط مفتاح Super فتفتح مرة أخرى.
# Shown when the desktop has the bar, in place of the message above.
welcome-picture-ring-open-bar = شاشة يمتد الشريط في أسفلها وقائمته مفتوحة. المؤشر على زر القائمة في الطرف الأيمن. أسفل الشاشة مفتاح Super الذي يفتح القائمة أيضًا.

# What the screen reader says for the screenshot of Folders.
welcome-picture-folders = Folders يعرض المجلد الرئيسي وفيه المستندات والتنزيلات والموسيقى والصور. تشير الأرقام إلى كل جزء.

# What the screen reader says for the screenshot of Apps.
welcome-picture-apps = Apps مفتوح على صفحة الاكتشاف، فيه مربع بحث وتطبيقات شائعة، ولكل منها زر تثبيت. تشير الأرقام إلى كل جزء.

# What the screen reader says for the screenshot of the Plugins page in Apps.
welcome-picture-plugins-shot = Apps مفتوح على الإضافات: كل إضافة مع ما تطلبه وزر تثبيت.

# What the screen reader says for the screenshot of the report window.
welcome-picture-report = نافذة الإبلاغ عن مشكلة أو إرسال ملاحظات: مربع لوصف المشكلة، وسطر يبيّن ما يحتويه التقرير.

# What the screen reader says for the screenshot of Settings, Snapshots.
welcome-picture-snapshots = الإعدادات، اللقطات: قائمة اللقطات، لكل منها زر للرجوع إليها، وزر لأخذ لقطة الآن. تشير الأرقام إلى كل جزء.

# What the screen reader says for the picture of the password window.
welcome-picture-admin = نافذة كلمة مرور المسؤول فوق شاشة معتمة، تطلب كلمة المرور لتثبيت برنامج للجميع.

# What the screen reader says for the picture of the marks at the top of the screen.
welcome-picture-marks = أعلى شاشة وفيها ثلاثة أنصاف دوائر معلّقة من وسط الحافة العليا، كل منها بلونه.

# What the screen reader says for the picture of a word sheet.
welcome-picture-sheet = ورقة كلمات: ما يقوله Trindle على اليسار، وكلمات الشخص نفسه على اليمين.

# First point on the plugins page.
welcome-plugins-in-apps = في Apps، تحت الإضافات

# Line under it.
welcome-plugins-in-apps-line = تُختبر كل إضافة قبل إدراجها، ونقرة واحدة تثبّتها.

# Second point on the plugins page.
welcome-plugins-allowed = فقط ما يُسمح به

# Line under it.
welcome-plugins-allowed-line = كل إضافة تذكر ما تحتاجه، وتعمل في صندوقها الخاص.

# Head of the list of plugins on offer now, read from the catalogue.
welcome-plugins-now = المتاح الآن

# Above the list of what an answer on the first page adds, for someone new to Linux.
welcome-level-adds = يضيف الأساسيات:

# Above the list for someone who has used Linux.
welcome-level-shows = يعرض ما يخص Trindle وحده:

# In the card for someone who has used Trindle: where the tour is found again.
welcome-level-again = يُفتح الترحيب مرة أخرى من كل التطبيقات.
welcome-beta-heading = Trindle بيتا
welcome-beta-line = ملاحظاتك موضع ترحيب كبير.
welcome-beta-send = الإبلاغ عن مشكلة أو إرسال ملاحظات

# What the screen reader says for the picture on the Good to know card about boxes.
welcome-picture-know-boxes = Apps، الأذونات: مفاتيح تُظهر متى يستخدم برنامج الشبكة أو يفتح الملفات.

# What the screen reader says for the picture on the Good to know card about updates.
welcome-picture-know-updates = Apps، التحديثات: مفتاح تحديثات الأمان، مفعّل، كل يوم.

# What the screen reader says for the picture on the Good to know card about the ring.
welcome-picture-know-ring = وسط الحلقة: أزرار مستديرة للإعدادات والتطبيقات وغيرها فوق الوقت.
# Shown when the desktop has the bar, in place of the message above.
welcome-picture-know-ring-bar = الطرف الأيمن من الشريط. الإعدادات والتطبيقات في القائمة التي يفتحها زر الأدوات.

# What the screen reader says for the picture on the Good to know card about Help.
welcome-picture-know-help = القائمة في الإعدادات، والمساعدة في أسفلها.

# Title of the firewall page.
welcome-page-firewall = جدار الحماية

# The one sentence under the firewall page's title.
welcome-sentence-firewall = اختر هل يمكن للحواسيب الأخرى الاتصال.

# Heading of the first point on the firewall page.
welcome-firewall-on = يحظر الاتصالات الواردة

# Line under it.
welcome-firewall-on-line = لا تصل الأجهزة الأخرى على الشبكة إلى الحاسوب ما لم يتصل بها أولًا. يبقى التصفح والتحديثات والطابعات تعمل.

# Heading of the second point on the firewall page.
welcome-firewall-ports = المنافذ مغلقة

# Line under it.
welcome-firewall-ports-line = إذا اتصل آخرون ببرنامج على الحاسوب، مثل خادم لعبة، يجب فتح منفذه في الإعدادات، ضمن جدار الحماية والحظر.

# The question on the firewall page.
welcome-firewall-question = هل تريد تشغيل جدار الحماية؟

# Answer: switch the firewall on.
welcome-firewall-yes = شغّله

# Answer: leave the firewall off.
welcome-firewall-no = اتركه متوقفًا

# Tooltip of the two answers.
welcome-firewall-choice = جدار الحماية

# Small note under the answers.
welcome-firewall-settings = قابل للتغيير لاحقًا في الإعدادات، ضمن جدار الحماية والحظر.

# Red words when the firewall could not be switched and no reason was given.
welcome-firewall-not-changed = تعذّر على Trindle تغيير جدار الحماية.

# What the firewall page's picture shows, for the screen reader.
welcome-picture-firewall = الإعدادات، جدار الحماية والحظر: مفتاح جدار الحماية ومنفذ مفتوح.



# Title of the closing step shown when the computer has no internet connection.
welcome-connect-title = الاتصال بالإنترنت

# The one line under that title.
welcome-connect-line = الاتصال لازم للتحديثات والتطبيقات الجديدة.

# Small button of that step that opens the network settings.
welcome-connect-choose = إعدادات الشبكة

# Main button of that step, that ends the tour without a connection.
welcome-connect-skip = تخطَّ

# Shown on that step while the Wi-Fi networks nearby are being found.
welcome-wifi-looking = جارٍ البحث عن شبكات

# Shown on that step when the computer has no Wi-Fi.
welcome-wifi-none = لا يوجد Wi-Fi في الحاسوب.

# Shown on that step when Wi-Fi is switched off.
welcome-wifi-off = Wi-Fi مطفأ.

# Button that switches Wi-Fi on.
welcome-wifi-turn-on = شغّل Wi-Fi

# Line at the bottom of that step.
welcome-wifi-cable = كابل الشبكة يصلح أيضًا.

# Button beside a Wi-Fi network that joins it. $name is the network's name.
welcome-wifi-connect = اتصل بـ { $name }

# Beside the spinner on a network while it is being joined.
welcome-wifi-joining = جارٍ الانضمام

# Beside the network the computer is joined to.
welcome-wifi-connected = متصل

# The box for a Wi-Fi network's password.
welcome-wifi-password = كلمة المرور

# Buttons beside the password box.
welcome-wifi-join = انضم

welcome-wifi-cancel = إلغاء

# Shown in red under the password box when the password was wrong.
welcome-wifi-wrong-password = كلمة المرور غير صحيحة.

# Shown in red when a network could not be joined. $name is the network's name.
welcome-wifi-failed = تعذّر الانضمام إلى { $name }.

welcome-page-style = حلقة أو شريط
welcome-sentence-style = اختر واحدًا؛ يمكن تغييره لاحقًا من الإعدادات.
welcome-style-ring = حلقة
welcome-style-ring-line = التطبيقات في دائرة وسط الشاشة.
welcome-style-bar = شريط
welcome-style-bar-line = التطبيقات في شريط أسفل الشاشة.
welcome-connect-button = اتصال
welcome-offline-title = غير متصل
welcome-offline-line = لتثبيت التطبيقات، اتصل بالإنترنت.
welcome-app-image-viewer = عارض الصور
welcome-app-document-viewer = عارض المستندات
welcome-app-video-player = مشغل الفيديو
welcome-wifi-failed-timed-out = { $name }: انتهت المهلة.
welcome-wifi-failed-refused = { $name }: رفض الموجّه.
welcome-wifi-failed-weak = { $name }: الإشارة ضعيفة.
# At the foot of an apps page once Firefox, which is installed, has been unticked.
welcome-browser-goes = ستتم إزالة Firefox.
# The main button when taking Firefox off is all there is to do.
welcome-browser-remove = إزالة Firefox
# In red at the foot when Firefox did not come off. $why is the reason, in Flatpak's words.
welcome-browser-kept = تعذّر على Trindle إزالة Firefox. { $why }
# Name in the list of what starts at login, there only while Firefox still has to be installed.
welcome-browser-login = تثبيت Firefox
