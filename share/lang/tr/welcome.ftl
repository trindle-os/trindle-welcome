
# machine translated (Turkish), not yet reviewed by a person.

# Name of the welcome window, and the title of its first page.
welcome-title = Trindle'a hoş geldiniz

# Title of the second page, about opening the ring.
welcome-page-ring = Halkayı açın
# Shown when the desktop has the bar, in place of the title above: the page about opening the menu.
welcome-page-ring-bar = Menüyü aç

# Title of the third page, where the first apps are picked.
welcome-page-apps = Uygulama seçin

# Title of the fourth page, where more apps are picked.
welcome-page-more-apps = Seçilecek daha çoğu

# Title of the fifth page, about plugins.
welcome-page-plugins = Eklentiler daha fazlasını ekler

# Title of the sixth page, about crash reports.
welcome-page-reports = Trindle'ın düzeltilmesine yardım edin

# Title of the last page, with a few things worth knowing.
welcome-page-know = Yararlı bilgiler

# Sentence under the title of the first page.
welcome-sentence-hello = Gereken her şey, halka denen tek bir dairede.
# Shown when the desktop has the bar, in place of the sentence above.
welcome-sentence-hello-bar = Gereken her şey çubukta ya da menüsünde.

# Sentence under the title of the third page.
welcome-sentence-apps = Buradaki uygulamalar Flathub'dan gelen Flatpak'lerdir.

# Sentence under the title of the fourth page.
welcome-sentence-more-apps = Buradaki uygulamalar Flathub'dan gelen Flatpak'lerdir.

# Sentence under the title of the fifth page.
welcome-sentence-plugins = Eklentiler, Uygulamalar'dan edinilen ek parçalardır ve yalnızca izin verilenleri yapabilir.

# Sentence under the title of the last page.
welcome-sentence-know = Trindle'ı farklı kılan birkaç şey.

# Top right of every page: where the person is in the tour.
welcome-step = Adım { $n } / { $total }

# Read out by the screen reader when a page opens: its title, where it is in the tour, then its sentence.
welcome-page-spoken = { $title }. Adım { $n } / { $total }. { $sentence }

# Note written in the file that marks the tour as seen (welcome-done in the settings folder).
welcome-done-file-note = Welcome turu görüldü ve Tüm uygulamalar bölümünden açılır. Bir sonraki oturum açışta yeniden görmek için bu dosyayı silin.

# Name of the round button at the foot that closes the tour.
welcome-close = Kapat

# Name of the round button at the foot that goes to the page before.
welcome-back = Geri

# Name of the main button at the foot of most pages, that goes to the next page.
welcome-next = İleri

# Name of the main button at the foot of the apps page once some are picked.
welcome-install = Seçilen uygulamaları kur

# Name of the main button at the foot of the last page, that ends the tour.
welcome-start = Trindle'ı kullanmaya başla

# Foot of the apps pages while the computer is offline.
welcome-offline = Uygulama kurmak için internete bağlanın.

# Name of the round button at the foot that installs the failed apps again.
welcome-retry = Yeniden dene

# Foot while apps are going in: their names.
welcome-installing = { $names } kuruluyor.

# Foot while apps are going in: their names, then how long is left.
welcome-installing-left = { $names } kuruluyor, { $left }.

# Foot after apps went in: they are in the ring now.
welcome-installed =
    { $n ->
        [one] { $names } artık halkada.
       *[other] { $names } artık halkada.
    }
# Foot after apps went in: they are in the menu now. Shown when the desktop has the bar, in place of the message above.
welcome-installed-bar =
    { $n ->
        [one] { $names } artık menüde.
       *[other] { $names } artık menüde.
    }

# Red line at the foot when the apps could not be installed, with what Flatpak said.
welcome-failed = Trindle uygulamaları kuramadı. { $why }

# Said when Flatpak gave no reason for the apps not going in.
welcome-flatpak-refused = Flatpak bunları kurmadı.

# Foot of the apps pages: the apps picked so far.
welcome-chosen = Seçilenler: { $names }.

# Names of apps when there are more than three: the first two, then how many others.
welcome-named-more = { $first }, { $second } ve { $more } tane daha

# Head of a card of apps: web browsers.
welcome-kind-browser = Web tarayıcısı

# Head of a card of apps: email programs.
welcome-kind-email = E-posta

# Head of a card of apps: chat programs.
welcome-kind-chat = Sohbet

# Head of a card of apps: office programs.
welcome-kind-office = Ofis

# Head of a card of apps: music and video players.
welcome-kind-media = Müzik ve video

# Head of a card of apps: pictures and drawing.
welcome-kind-pictures = Resim ve çizim

# Head of a card of apps: notes and passwords.
welcome-kind-notes = Not ve parolalar

# Head of a card of apps: PDF readers and games.
welcome-kind-pdf = PDF ve oyunlar

# Shown in a card of apps when none of them is on Flathub.
welcome-kind-empty = Şu anda hiçbiri Flathub'da yok.

# Beside an app that has been installed.
welcome-app-installed = Kurulu

welcome-flatpak-off = Flatpak kapalı
welcome-flatpak-needed = Bu sayfadaki uygulamalar için Flatpak gerekir.
welcome-flatpak-switch = Flatpak
welcome-flatpak-not-on = Flatpak açılmadı.
# Beside an app that is going in now.
welcome-app-installing = Kuruluyor

# Name of the round button on an app's row that picks it, once picked.
welcome-app-picked = { $name }, seçildi

# Name of the round button on an app's row that picks it.
welcome-app-pick = { $name } uygulamasını seç

# Head of the card that lists the plugins on offer.
welcome-plugins-card = Eklentiler

# Name of the button that opens Apps at its Plugins page.
welcome-plugins-open = Eklentileri Uygulamalar'da aç

# Said in the plugins card while there are none to show.
welcome-plugins-none = Kullanılabilir eklentiler Uygulamalar'da.

# The one question about crash reports.
welcome-reports-question = Bir sorun oluştuğunda, Trindle'ın düzeltilmesine yardım etmek için rapor gönderilsin mi? Rapor her zaman önce gösterilir.

# Second note under the question about crash reports.
welcome-reports-settings = Ayarlar'da, Sorun raporları bölümünden değiştirilebilir.

# The answer that turns crash reports off.
# SAFETY: needs a human review before it ships
welcome-reports-no = Hayır

# The answer that turns crash reports on.
# SAFETY: needs a human review before it ships
welcome-reports-yes = Evet, önce incele

# Name the screen reader gives to the choice between the two answers.
# SAFETY: needs a human review before it ships
welcome-reports-choice = Sorun oluştuğunda rapor gönder

# Head of a card on the last page.
welcome-know-boxes = Uygulamalar kendi kutularında çalışır

# Line in that card.
welcome-know-boxes-line = Uygulamalar içindeki İzinler, her uygulamanın neleri kullanabildiğini gösterir.

# Head of a card on the last page.
welcome-know-updates = Güvenlik güncellemeleri otomatik kurulur

# Line in that card.
welcome-know-updates-line = Her gün sormadan kurulurlar. Diğer güncellemeler kurulmayı bekler.

# Head of a card on the last page.
welcome-know-ring = Ayarlar ve Uygulamalar halkada
# Head of a card on the last page. Shown when the desktop has the bar, in place of the head above.
welcome-know-ring-bar = Ayarlar ve Uygulamalar çubukta

# Line in that card.
welcome-know-ring-line = Halkanın ortasında, saatin üstündedirler.
# Line in that card. Shown when the desktop has the bar, in place of the line above.
welcome-know-ring-line-bar = Sol uçtaki Araçlar listesindedirler.

# Head of a card on the last page.
welcome-know-help = Yardım Ayarlar'da

# Line in that card.
welcome-know-help-line = Turu Tüm uygulamalar bölümünden yeniden açın, adı Welcome.

# Title of the first page, which asks how much the person knows.
welcome-page-level = Deneyim düzeyi

# Sentence under that title.
welcome-sentence-level = En yakın olanı seçin; tur zaten bilinenleri atlar.

# Name of the answer for someone who has not used Linux.
welcome-level-new = Linux'a yeniyim

# Line in that answer's card.
welcome-level-new-line = Her sayfa, her Linux masaüstünün nasıl çalıştığı dahil.

# Name of the answer for someone who has used Linux.
welcome-level-linux = Daha önce Linux kullandım

# Line in that answer's card.
welcome-level-linux-line = Yalnızca Trindle'a özgü olanlar. Linux temelleri atlanır.

# Name of the answer for someone who has used Trindle.
welcome-level-trindle = Daha önce Trindle kullandım

# Line in that answer's card.
welcome-level-trindle-line = Tanıtımı şimdi kapatır ve bir daha göstermez.

# Title of the page about files and folders.
welcome-page-files = Dosyalar

# Sentence under that title.
welcome-sentence-files = Tüm dosyalar ev klasöründe.

# Title of the page about getting software.
welcome-page-software = Yazılım edinmek

# Sentence under that title.
welcome-sentence-software = Uygulamalar, web'den indirilen kurulum dosyalarından değil, Uygulamalar'dan edinilir.

# Title of the page about the administrator password.
# SAFETY: needs a human review before it ships
welcome-page-admin = Yönetici parolası

# Sentence under that title.
welcome-sentence-admin = Tüm bilgisayarı etkileyecek bir değişiklikten önce parola istenir.

# Title of the page about snapshots.
welcome-page-snapshots = Anlık görüntüler

# Sentence under that title.
welcome-sentence-snapshots = Trindle sistemin kopyalarını kaydeder, böylece bir güncelleme geri alınabilir.

# Title of the page about the person's own words.
welcome-page-words = Özel sözcükler

# Sentence under that title.
welcome-sentence-words = Trindle'ın gösterdiği herhangi bir sözcüğü değiştirin ya da başka bir dil ekleyin.

# Head of a card on the files page.
welcome-files-home = Bir ev klasörü

# Line in that card.
welcome-files-home-line = Belgeler, İndirilenler ve Resimler onun içindedir. Folders orada açılır.

# Head of a card on the files page.
welcome-files-drives = Sürücü harfi yok

# Line in that card.
welcome-files-drives-line = Bir USB bellek ya da başka bir disk, takıldığında Folders içinde görünür.

# Head of a card on the files page.
welcome-files-hidden = Gizli dosyalar

# Line in that card.
welcome-files-hidden-line = Adı nokta ile başlayan dosya ve klasörler, örneğin .config, gizlidir. Bir uygulamanın ayarlarını tutarlar.

# Head of a card on the software page.
welcome-software-exe = Kurulum dosyası yok

# Line in that card.
welcome-software-exe-line = .exe ile biten Windows kurulum dosyaları burada çalışmaz. Bunun yerine uygulamayı Uygulamalar'da arayın.

# Head of a card on the software page.
welcome-software-updates = Güncellemeler tek yerde

# Line in that card.
welcome-software-updates-line = Uygulamalar ve Ayarlar her şeyi güncel tutar, bu yüzden hiçbir uygulamanın kendi güncelleyicisine gerek kalmaz.

# Head of a card on the administrator password page.
# SAFETY: needs a human review before it ships
welcome-admin-why = Neden sorar

# Line in that card.
# SAFETY: needs a human review before it ships
welcome-admin-why-line = Herkes için bir şey kurmak ya da bir diski değiştirmek her kullanıcıyı etkiler. Bu yüzden bilgisayar önce parola ister.

# Head of a card on the administrator password page.
# SAFETY: needs a human review before it ships
welcome-admin-who = Kimin parolası

# Line in that card.
welcome-admin-who-line = Bir yöneticinin parolası; genellikle oturum açmak için kullanılan parola.

# Head of a card on the administrator password page.
# SAFETY: needs a human review before it ships
welcome-admin-not = Ne zaman sormaz

# Line in that card.
welcome-admin-not-line = Yalnızca bir kişi için kurulan uygulamalar ya da kişisel dosyalar için gerekmez.

# Head of a card on the snapshots page.
welcome-snap-taken = Otomatik alınır

# Line in that card.
welcome-snap-taken-line = Btrfs sistemde Trindle, her yazılım değişikliğinden önce ve sonra bir anlık görüntü alır.

# Head of a card on the snapshots page.
welcome-snap-boot = Başlamazsa

# Line in that card.
welcome-snap-boot-line = Önyükleme menüsünde Trindle snapshots seçeneğini, sonra bir anlık görüntü seçin.

# Head of a card on the custom words page.
welcome-words-change = Bir sözcüğü değiştirin

# Line in that card.
welcome-words-change-line = Trindle'ın gösterdiği herhangi bir sözcüğü bulun ve yerine yenisini yazın. Örneğin "Click here to open the file" yerine "Open it, brew" yazılabilir.

# Head of a card on the custom words page.
welcome-words-share = Bir sayfa paylaşın

# Line in that card.
welcome-words-share-line = Sözcükleri bir dosyaya aktarın ya da bir arkadaştan gelen dosyayı içe aktarın. Trindle kullanmadan önce dosyayı denetler.

# Head of a card on the custom words page.
welcome-words-all = Tüm programlar bir arada

# Line in that card.
welcome-words-all-line = Trindle'ın tamamı sözcüklerini tek yerden alır, bu yüzden bir değişiklik her yerde görünür.

# Line under the cards on the custom words page, saying where it is done.
welcome-words-where = Ayarlar'da, Bölge ve dil altında bulunur. Yardım adım adım anlatır.

# Name of the round button that opens that Settings page.
welcome-words-open = Bölge ve dil'i aç

# Sentence under the title of the open-the-ring page, when one click at the edge opens it.
welcome-sentence-ring-one = İşaretçiyi ekranın herhangi bir kenarına doğru itin ve bir kez tıklayın.

# Sentence under the title of the open-the-ring page, when the edge is set to a double click.
welcome-sentence-ring-two = İşaretçiyi ekranın herhangi bir kenarına doğru itin ve çift tıklayın.
# Sentence under the title of the open-the-menu page. Shown when the desktop has the bar, in place of the two sentences above.
welcome-sentence-ring-bar = Çubuğun sol ucundaki menü düğmesine tıklayın.

# Sentence under the title of the crash reports page.
welcome-sentence-reports-plain = Raporlar anonimdir ve her biri sorunun düzeltilmesine yardım eder.

# Title of the page about the half circles at the top of the screen that show what is in use.
welcome-page-marks = Üstteki işaretler

# Sentence under that title.
welcome-sentence-marks = Üstteki yarım daire, bir programın özel bir şeyi kullandığı anlamına gelir.

# Under each answer on the first page: how many pages that answer shows.
welcome-level-pages =
    { $n ->
        [one] Bir sayfa
       *[other] { $n } sayfa
    }

# Under the answer for someone who has used Trindle.
welcome-level-closes = Tanıtımı kapatır

# First point on the ring page, marked on the picture: the apps round the outside.
welcome-hello-apps = Uygulamalar

# Line under it.
welcome-hello-apps-line = Çevrede dizilidirler. Orada kalması için birine sağ tıklayın.
# Shown when the desktop has the bar, in place of the line above: the apps are in the menu, and keeping one puts it on the bar.
welcome-hello-apps-line-bar = Menüdedirler. Çubukta kalması için birine sağ tıklayın.

# Second point: the round buttons in the middle.
welcome-hello-switches = Hızlı anahtarlar

# Line under it.
welcome-hello-switches-line = Ses, Wi-Fi, Bluetooth ve daha fazlası. Her biri tek tıkla.
# Second point on the first page, marked on the picture. Shown when the desktop has the bar, in place of the head of the quick switches: the sliders and switches in the menu's left column.
welcome-hello-switches-bar = Kaydırıcılar ve anahtarlar
# Line under it. Shown when the desktop has the bar, in place of the line above.
welcome-hello-switches-line-bar = Ses ve parlaklık için kaydırıcılar, mikrofon, Bluetooth ve Wi-Fi için anahtarlar.

# Third point: the clock.
welcome-hello-time = Saat ve tarih

# Line under it.
welcome-hello-time-line = Her zaman ortada.
# Shown when the desktop has the bar, in place of the line above.
welcome-hello-time-line-bar = Çubuğun sağ ucunda.

# Fourth point: the button at the bottom of the middle that lists every app.
welcome-hello-all = Tüm uygulamalar

# Line under it.
welcome-hello-all-line = Alttaki düğme hepsini gösterir.
# Shown when the desktop has the bar, in place of the line above.
welcome-hello-all-line-bar = Çubuğun sol ucundaki menü düğmesi hepsini gösterir.

# First point on the open-the-ring page.
welcome-ring-edge = Bir kenara doğru itin

# Line under it.
welcome-ring-edge-line = Ekranı bir pencere doldursa bile her kenar işe yarar.

# Second point, when one click opens the ring.
welcome-ring-click-one = Bir kez tıklayın

# Second point, when the edge is set to a double click.
welcome-ring-click-two = Çift tıklayın

# Line under either.
welcome-ring-click-line = Halka ekranın ortasında açılır.
# Second point on the open-the-menu page. Shown when the desktop has the bar, in place of the points about the edge and the clicks.
welcome-ring-menu-bar = Menü düğmesine tıklayın
# Line under it.
welcome-ring-menu-line-bar = Çubuğun sol ucunda.

# Fourth point.
welcome-ring-super = Ya da Super tuşuna basın

# Line under it.
welcome-ring-super-line = Üzerinde çoğunlukla bir Windows logosu bulunur.

# Last point.
welcome-ring-close = Kapatın

# Line under it.
welcome-ring-close-line = Halkanın dışında herhangi bir yere tıklayın ya da Escape tuşuna basın.
# First point on the open-the-ring page, beside a small picture of the ring with letters typed. All apps is the ring's button, as the desktop names it.
welcome-ring-type = Halkada sık kullanılanlar durur. Herhangi bir uygulamayı bulmak için yazın ya da Tüm uygulamalar’ı açın.
# First point on the open-the-menu page, beside a small picture of the menu with letters typed. Shown when the desktop has the bar.
welcome-ring-type-bar = Bir uygulamayı bulmak için yazın
# Line under it.
welcome-ring-type-line-bar = Menü, eşleşen uygulamalara daralır. Enter ilkini açar.

# Point on the files page, marked on the Trash.
welcome-files-trash = Çöp Kutusu

# Line under it.
welcome-files-trash-line = Silinen bir dosya, çöp kutusu boşaltılana kadar orada tutulur.

# Point on the software page, marked on the search box in the picture of Apps.
welcome-software-search = Herhangi bir uygulamayı arayın

# Line under it.
welcome-software-search-line = Bir ad yazın ya da soldan türüne göre göz atın.

# Point on the software page, marked on an app's install button.
welcome-software-install = Tek tıkla kurulur

# Line under it.
welcome-software-install-line = Yalnızca bir kişi için, parolasız kurulur.

# Fourth point on the administrator password page.
welcome-admin-care = Yalnızca başlatılanlar için

# Line under it.
welcome-admin-care-line = Parolayı yalnızca bizzat istenen bir değişiklik için yazın; bir web sitesi ya da ileti söylüyor diye asla yazmayın.

# Head of the made-up password window in the picture on that page.
welcome-admin-sample-title = Yönetici parolası

# What the made-up password window asks.
welcome-admin-sample-message = Bilgisayardaki herkes için bir program kurmak üzere kimlik doğrulama gerekir.

# The line under it in the made-up window.
welcome-admin-sample-note = İzin vermek için parolayı yazın.

# The main button of the made-up window.
welcome-admin-sample-allow = İzin ver

# First point on the crash reports page.
welcome-reports-anon = Anonim

# Line under it.
welcome-reports-anon-line = Bir rapor asla ad, e-posta adresi ya da bilgisayarın adını içermez.

# Second point.
welcome-reports-private = Özel hiçbir şey yok

# Line under it.
welcome-reports-private-line = Dosya, parola ya da Wi-Fi adı yok. Klasör adları, diğer adlar ve e-posta adresleri silinir.

# Point on the marks page, marked on the top edge of the picture.
welcome-marks-where = Ekranın üst ortası

# Line under it.
welcome-marks-where-line = Bir program özel bir şeyi kullanırken her pencerenin üstünde kalır.

# Head of the key of colours on the marks page.
welcome-marks-key = Her rengin anlamı

# Point on the snapshots page, marked on the list.
welcome-snap-back = Tek tıkla geri dönün

# Line under it.
welcome-snap-back-line = Sistemi o andaki haline geri getirir.

# Point on the snapshots page, marked on the camera button.
welcome-snap-take = Şimdi bir tane alın

# Line under it.
welcome-snap-take-line = Yeni bir şey denemeden önce, her an yapılabilir.

# Head of the column of the made-up word sheet that holds what Trindle says.
welcome-words-sheet-said = Trindle der ki

# Head of the column that holds the person's own words.
welcome-words-sheet-yours = Özel sözcükler

# Made-up own words in the sheet, in place of "Start using Trindle".
welcome-words-sheet-start = Başla

# Made-up own words in the sheet, in place of "Install the chosen apps".
welcome-words-sheet-install = Hepsini al

# Made-up own words in the sheet, in place of "Close".
welcome-words-sheet-close = Bitir

# What the screen reader says for the screenshot of the ring.
welcome-picture-ring-shot = Açık halka. Uygulamalar çevrede, hızlı anahtarlar ve saat ortada, tüm uygulamalar düğmesi altta. Numaralar her bölümü gösterir.
# Shown when the desktop has the bar, in place of the message above.
welcome-picture-ring-shot-bar = Ekranın altı boyunca uzanan çubuk, menüsü açık. Uygulamalar menüyü doldurur, kaydırıcılar ve anahtarlar menünün sol sütunundadır, menü düğmesi çubuğun sol ucunda, saat de sağ ucundadır. Numaralar her bölümü gösterir.

# What the screen reader says for the moving picture of opening the ring.
welcome-picture-ring-open = Bir ekran. İşaretçi en üst kenara gider ve tıklar, halka ortada açılır. Sonra Super tuşuna basılır ve halka yeniden açılır.
# Shown when the desktop has the bar, in place of the message above.
welcome-picture-ring-open-bar = Altında çubuk olan ve menüsü açık bir ekran. İşaretçi, sol uçtaki menü düğmesinin üzerinde. Ekranın altında, menüyü yine açan Super tuşu var.

# What the screen reader says for the screenshot of Folders.
welcome-picture-folders = Folders, ev klasörünü gösteriyor; içinde Belgeler, İndirilenler, Müzik ve Resimler var. Numaralar her bölümü gösterir.

# What the screen reader says for the screenshot of Apps.
welcome-picture-apps = Keşfet sayfasında açık Uygulamalar. Bir arama kutusu ve popüler uygulamaların bir listesi var; her birinde bir kurma düğmesi bulunuyor. Numaralar her bölümü gösterir.

# What the screen reader says for the screenshot of the Plugins page in Apps.
welcome-picture-plugins-shot = Eklentiler sayfasında açık Uygulamalar. Her eklenti neler istediğini gösterir ve bir kurma düğmesi vardır.

# What the screen reader says for the screenshot of the report window.
welcome-picture-report = Sorun bildir veya geri bildirim gönder penceresi. Sorunu anlatmak için bir kutu ve raporun neler içerdiğini söyleyen bir satır var.

# What the screen reader says for the screenshot of Settings, Snapshots.
welcome-picture-snapshots = Ayarlar, Anlık görüntüler. Anlık görüntülerin bir listesini gösterir; her birinde ona dönme düğmesi ve yeni bir tane alma düğmesi bulunur. Numaralar her bölümü gösterir.

# What the screen reader says for the picture of the password window.
welcome-picture-admin = Karartılmış bir ekranın üstünde yönetici parolası penceresi. Herkes için bir program kurmak üzere parolayı istiyor.

# What the screen reader says for the picture of the marks at the top of the screen.
welcome-picture-marks = Bir ekranın üst kısmı; üst kenarın ortasından sarkan, her biri kendi renginde üç yarım daire.

# What the screen reader says for the picture of a word sheet.
welcome-picture-sheet = Bir söz sayfası. Trindle'ın sözleri solda, birinin kendi sözleri sağda.

# First point on the plugins page.
welcome-plugins-in-apps = Uygulamalar içinde, Eklentiler altında

# Line under it.
welcome-plugins-in-apps-line = Her eklenti listelenmeden önce sınanır ve tek tıkla kurulur.

# Second point on the plugins page.
welcome-plugins-allowed = Yalnızca izin verilenler

# Line under it.
welcome-plugins-allowed-line = Her eklenti neye ihtiyaç duyduğunu söyler ve kendi kutusunda çalışır.

# Head of the list of plugins on offer now, read from the catalogue.
welcome-plugins-now = Şu an mevcut

# Above the list of what an answer on the first page adds, for someone new to Linux.
welcome-level-adds = Temel şeyleri ekler:

# Above the list for someone who has used Linux.
welcome-level-shows = Trindle'a özgü bölümleri gösterir:

# In the card for someone who has used Trindle: where the tour is found again.
welcome-level-again = Welcome'u Tüm uygulamalar bölümünden yeniden açın.
welcome-beta-heading = Trindle beta
welcome-beta-line = Geri bildirimlerinizi bekleriz.
welcome-beta-send = Sorun bildir veya geri bildirim gönder

# What the screen reader says for the picture on the Good to know card about boxes.
welcome-picture-know-boxes = Uygulamalar, İzinler. Bir program ağı kullandığında ya da dosyaları açtığında bildiren anahtarlar.

# What the screen reader says for the picture on the Good to know card about updates.
welcome-picture-know-updates = Uygulamalar, Güncellemeler. Güvenlik güncellemeleri anahtarı açık ve her gün olarak ayarlı.

# What the screen reader says for the picture on the Good to know card about the ring.
welcome-picture-know-ring = Halkanın ortası. Ayarlar, Uygulamalar ve daha fazlası için yuvarlak düğmeler saatin üstünde.
# Shown when the desktop has the bar, in place of the message above.
welcome-picture-know-ring-bar = Çubuğun sol ucu. Ayarlar ve Uygulamalar, Araçlar düğmesinin açtığı listededir.

# What the screen reader says for the picture on the Good to know card about Help.
welcome-picture-know-help = Ayarlar'daki liste, en altta Yardım ile.

# Title of the firewall page.
welcome-page-firewall = Güvenlik duvarı

# The one sentence under the firewall page's title.
welcome-sentence-firewall = Diğer bilgisayarların bağlanıp bağlanamayacağını seçin.

# Heading of the first point on the firewall page.
welcome-firewall-on = Gelen bağlantıları engeller

# Line under it.
welcome-firewall-on-line = Ağdaki diğer aygıtlar, bilgisayar önce onlara bağlanmadıkça ona ulaşamaz. Gezinme, güncellemeler ve yazıcılar yine çalışır.

# Heading of the second point on the firewall page.
welcome-firewall-ports = Bağlantı noktaları kapalıdır

# Line under it.
welcome-firewall-ports-line = Bilgisayardaki bir programa başkaları bağlanıyorsa, örneğin bir oyun sunucusuna, bağlantı noktası Ayarlar'da, Güvenlik duvarı ve engelleme altında açılmalıdır.

# The question on the firewall page.
welcome-firewall-question = Güvenlik duvarı açılsın mı?

# Answer: switch the firewall on.
welcome-firewall-yes = Aç

# Answer: leave the firewall off.
welcome-firewall-no = Kapalı kalsın

# Tooltip of the two answers.
welcome-firewall-choice = Güvenlik duvarı

# Small note under the answers.
welcome-firewall-settings = Daha sonra Ayarlar'da, Güvenlik duvarı ve engelleme bölümünden değiştirilebilir.

# Red words when the firewall could not be switched and no reason was given.
welcome-firewall-not-changed = Trindle güvenlik duvarını değiştiremedi.

# What the firewall page's picture shows, for the screen reader.
welcome-picture-firewall = Ayarlar, Güvenlik duvarı ve engelleme. Güvenlik duvarı anahtarını ve açık bir bağlantı noktasını gösterir.



# Title of the closing step shown when the computer has no internet connection.
welcome-connect-title = İnternete bağlanın

# The one line under that title.
welcome-connect-line = Güncellemeler ve yeni uygulamalar için bağlantı gerekir.

# Small button of that step that opens the network settings.
welcome-connect-choose = Ağ ayarları

# Main button of that step, that ends the tour without a connection.
welcome-connect-skip = Atla

# Shown on that step while the Wi-Fi networks nearby are being found.
welcome-wifi-looking = Ağlar aranıyor

# Shown on that step when the computer has no Wi-Fi.
welcome-wifi-none = Bilgisayarda Wi-Fi yok.

# Shown on that step when Wi-Fi is switched off.
welcome-wifi-off = Wi-Fi kapalı.

# Button that switches Wi-Fi on.
welcome-wifi-turn-on = Wi-Fi'ı aç

# Line at the bottom of that step.
welcome-wifi-cable = Ağ kablosu da işe yarar.

# Button beside a Wi-Fi network that joins it. $name is the network's name.
welcome-wifi-connect = { $name } ağına bağlan

# Beside the spinner on a network while it is being joined.
welcome-wifi-joining = Bağlanıyor

# Beside the network the computer is joined to.
welcome-wifi-connected = Bağlandı

# The box for a Wi-Fi network's password.
welcome-wifi-password = Parola

# Buttons beside the password box.
welcome-wifi-join = Bağlan

welcome-wifi-cancel = İptal

# Shown in red under the password box when the password was wrong.
welcome-wifi-wrong-password = Parola yanlış.

# Shown in red when a network could not be joined. $name is the network's name.
welcome-wifi-failed = { $name } ağına bağlanılamadı.

welcome-page-style = Halka veya çubuk
welcome-sentence-style = Birini seçin; Ayarlar sonra değiştirebilir.
welcome-style-ring = Halka
welcome-style-ring-line = Uygulamalar ekranın ortasında bir daire içinde.
welcome-style-bar = Çubuk
welcome-style-bar-line = Uygulamalar ekranın altındaki bir çubukta.
welcome-connect-button = Bağlan
welcome-offline-title = Bağlı değil
welcome-offline-line = Uygulama kurmak için internete bağlanın.
welcome-app-image-viewer = Resim görüntüleyici
welcome-app-document-viewer = Belge görüntüleyici
welcome-app-video-player = Video oynatıcı
welcome-wifi-failed-timed-out = { $name }: Zaman aşımı.
welcome-wifi-failed-refused = { $name }: Yönlendirici reddetti.
welcome-wifi-failed-weak = { $name }: Sinyal çok zayıf.
# At the foot of an apps page once Firefox, which is installed, has been unticked.
welcome-browser-goes = Firefox kaldırılacak.
# The main button when taking Firefox off is all there is to do.
welcome-browser-remove = Firefox'u kaldır
# In red at the foot when Firefox did not come off. $why is the reason, in Flatpak's words.
welcome-browser-kept = Trindle Firefox'u kaldıramadı. { $why }
# Name in the list of what starts at login, there only while Firefox still has to be installed.
welcome-browser-login = Firefox'u kur
