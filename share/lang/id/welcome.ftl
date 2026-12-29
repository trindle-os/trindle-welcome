
# machine translated (Indonesian), not yet reviewed by a person.

# Name of the welcome window, and the title of its first page.
welcome-title = Selamat datang di Trindle

# Title of the second page, about opening the ring.
welcome-page-ring = Buka ring
# Shown when the desktop has the bar, in place of the title above: the page about opening the menu.
welcome-page-ring-bar = Buka menu

# Title of the third page, where the first apps are picked.
welcome-page-apps = Pilih aplikasi

# Title of the fourth page, where more apps are picked.
welcome-page-more-apps = Lebih banyak pilihan

# Title of the fifth page, about plugins.
welcome-page-plugins = Plugin menambah fitur

# Title of the sixth page, about crash reports.
welcome-page-reports = Bantu perbaiki Trindle

# Title of the last page, with a few things worth knowing.
welcome-page-know = Informasi berguna

# Sentence under the title of the first page.
welcome-sentence-hello = Semua yang diperlukan ada dalam satu lingkaran, yang disebut ring.
# Shown when the desktop has the bar, in place of the sentence above.
welcome-sentence-hello-bar = Semua yang diperlukan ada di bilah atau di menunya.

# Sentence under the title of the third page.
welcome-sentence-apps = Aplikasi di sini adalah Flatpak dari Flathub.

# Sentence under the title of the fourth page.
welcome-sentence-more-apps = Aplikasi di sini adalah Flatpak dari Flathub.

# Sentence under the title of the fifth page.
welcome-sentence-plugins = Plugin adalah tambahan dari Aplikasi, dan hanya dapat melakukan apa yang diizinkan.

# Sentence under the title of the last page.
welcome-sentence-know = Beberapa hal yang membuat Trindle berbeda.

# Top right of every page: where the person is in the tour.
welcome-step = Langkah { $n } dari { $total }

# Read out by the screen reader when a page opens: its title, where it is in the tour, then its sentence.
welcome-page-spoken = { $title }. Langkah { $n } dari { $total }. { $sentence }

# Note written in the file that marks the tour as seen (welcome-done in the settings folder).
welcome-done-file-note = Tur Welcome sudah dilihat, dan bisa dibuka dari Semua aplikasi. Hapus file ini untuk melihatnya lagi saat login berikutnya.

# Name of the round button at the foot that closes the tour.
welcome-close = Tutup

# Name of the round button at the foot that goes to the page before.
welcome-back = Kembali

# Name of the main button at the foot of most pages, that goes to the next page.
welcome-next = Lanjut

# Name of the main button at the foot of the apps page once some are picked.
welcome-install = Pasang aplikasi yang dipilih

# Name of the main button at the foot of the last page, that ends the tour.
welcome-start = Mulai memakai Trindle

# Foot of the apps pages while the computer is offline.
welcome-offline = Sambungkan ke internet untuk memasang aplikasi.

# Name of the round button at the foot that installs the failed apps again.
welcome-retry = Coba lagi

# Foot while apps are going in: their names.
welcome-installing = Memasang { $names }.

# Foot while apps are going in: their names, then how long is left.
welcome-installing-left = Memasang { $names }, { $left }.

# Foot after apps went in: they are in the ring now.
welcome-installed =
    { $n ->
       *[other] { $names } sekarang ada di ring.
    }
# Foot after apps went in: they are in the menu now. Shown when the desktop has the bar, in place of the message above.
welcome-installed-bar =
    { $n ->
       *[other] { $names } sekarang ada di menu.
    }

# Red line at the foot when the apps could not be installed, with what Flatpak said.
welcome-failed = Trindle tidak dapat memasang aplikasi. { $why }

# Said when Flatpak gave no reason for the apps not going in.
welcome-flatpak-refused = Flatpak tidak memasangnya.

# Foot of the apps pages: the apps picked so far.
welcome-chosen = Dipilih: { $names }.

# Names of apps when there are more than three: the first two, then how many others.
welcome-named-more = { $first }, { $second } dan { $more } lainnya

# Head of a card of apps: web browsers.
welcome-kind-browser = Peramban web

# Head of a card of apps: email programs.
welcome-kind-email = Email

# Head of a card of apps: chat programs.
welcome-kind-chat = Obrolan

# Head of a card of apps: office programs.
welcome-kind-office = Perkantoran

# Head of a card of apps: music and video players.
welcome-kind-media = Musik dan video

# Head of a card of apps: pictures and drawing.
welcome-kind-pictures = Gambar dan menggambar

# Head of a card of apps: notes and passwords.
welcome-kind-notes = Catatan dan kata sandi

# Head of a card of apps: PDF readers and games.
welcome-kind-pdf = PDF dan gim

# Shown in a card of apps when none of them is on Flathub.
welcome-kind-empty = Tidak satu pun ada di Flathub saat ini.

# Beside an app that has been installed.
welcome-app-installed = Terpasang

welcome-flatpak-off = Flatpak nonaktif
welcome-flatpak-needed = Aplikasi di halaman ini memerlukan Flatpak.
welcome-flatpak-switch = Flatpak
welcome-flatpak-not-on = Flatpak tidak diaktifkan.
# Beside an app that is going in now.
welcome-app-installing = Memasang

# Name of the round button on an app's row that picks it, once picked.
welcome-app-picked = { $name }, dipilih

# Name of the round button on an app's row that picks it.
welcome-app-pick = Pilih { $name }

# Head of the card that lists the plugins on offer.
welcome-plugins-card = Plugin

# Name of the button that opens Apps at its Plugins page.
welcome-plugins-open = Buka plugin di Aplikasi

# Said in the plugins card while there are none to show.
welcome-plugins-none = Plugin yang tersedia ada di Aplikasi.

# The one question about crash reports.
welcome-reports-question = Kirim laporan saat terjadi masalah, untuk membantu memperbaiki Trindle? Laporan selalu ditampilkan lebih dahulu.

# Second note under the question about crash reports.
welcome-reports-settings = Dapat diubah di Pengaturan, di bawah Laporan masalah.

# The answer that turns crash reports off.
# SAFETY: needs a human review before it ships
welcome-reports-no = Tidak

# The answer that turns crash reports on.
# SAFETY: needs a human review before it ships
welcome-reports-yes = Ya, tinjau dulu

# Name the screen reader gives to the choice between the two answers.
welcome-reports-choice = Kirim laporan saat terjadi masalah

# Head of a card on the last page.
welcome-know-boxes = Aplikasi berjalan di kotaknya sendiri

# Line in that card.
welcome-know-boxes-line = Izin di Aplikasi menunjukkan apa yang dapat dipakai tiap aplikasi.

# Head of a card on the last page.
welcome-know-updates = Pembaruan keamanan terpasang otomatis

# Line in that card.
welcome-know-updates-line = Pembaruan itu terpasang setiap hari tanpa bertanya. Pembaruan lain menunggu untuk dipasang.

# Head of a card on the last page.
welcome-know-ring = Pengaturan dan Aplikasi ada di ring
# Head of a card on the last page. Shown when the desktop has the bar, in place of the head above.
welcome-know-ring-bar = Pengaturan dan Aplikasi ada di bilah

# Line in that card.
welcome-know-ring-line = Letaknya di tengah ring, di atas waktu.
# Line in that card. Shown when the desktop has the bar, in place of the line above.
welcome-know-ring-line-bar = Keduanya ada di daftar Alat, di ujung kiri.

# Head of a card on the last page.
welcome-know-help = Bantuan ada di Pengaturan

# Line in that card.
welcome-know-help-line = Buka tur lagi dari Semua aplikasi, tempat namanya Welcome.

# Title of the first page, which asks how much the person knows.
welcome-page-level = Tingkat pengalaman

# Sentence under that title.
welcome-sentence-level = Pilih yang paling dekat, dan tur akan melewati apa yang sudah diketahui.

# Name of the answer for someone who has not used Linux.
welcome-level-new = Baru mengenal Linux

# Line in that answer's card.
welcome-level-new-line = Setiap halaman, termasuk cara kerja desktop Linux mana pun.

# Name of the answer for someone who has used Linux.
welcome-level-linux = Pernah memakai Linux

# Line in that answer's card.
welcome-level-linux-line = Hanya yang khas Trindle. Dasar-dasar Linux dilewati.

# Name of the answer for someone who has used Trindle.
welcome-level-trindle = Pernah memakai Trindle

# Line in that answer's card.
welcome-level-trindle-line = Menutup tur sekarang dan tidak menampilkannya lagi.

# Title of the page about files and folders.
welcome-page-files = File

# Sentence under that title.
welcome-sentence-files = Semua file ada di folder rumah.

# Title of the page about getting software.
welcome-page-software = Mendapatkan perangkat lunak

# Sentence under that title.
welcome-sentence-software = Aplikasi berasal dari Aplikasi, bukan dari file penyiapan yang diunduh dari web.

# Title of the page about the administrator password.
# SAFETY: needs a human review before it ships
welcome-page-admin = Kata sandi administrator

# Sentence under that title.
welcome-sentence-admin = Sebelum perubahan memengaruhi seluruh komputer, kata sandi diminta.

# Title of the page about snapshots.
welcome-page-snapshots = Snapshot

# Sentence under that title.
welcome-sentence-snapshots = Trindle menyimpan salinan sistem, jadi pembaruan dapat dibatalkan.

# Title of the page about the person's own words.
welcome-page-words = Kata kustom

# Sentence under that title.
welcome-sentence-words = Ubah kata apa pun yang ditampilkan Trindle, atau tambahkan bahasa lain.

# Head of a card on the files page.
welcome-files-home = Folder rumah

# Line in that card.
welcome-files-home-line = Dokumen, Unduhan, dan Gambar ada di dalamnya. Folders terbuka di sana.

# Head of a card on the files page.
welcome-files-drives = Tanpa huruf drive

# Line in that card.
welcome-files-drives-line = Flash disk USB atau disk lain muncul di Folders saat dicolokkan.

# Head of a card on the files page.
welcome-files-hidden = File tersembunyi

# Line in that card.
welcome-files-hidden-line = File dan folder dengan nama yang diawali titik, seperti .config, disembunyikan. Isinya pengaturan sebuah aplikasi.

# Head of a card on the software page.
welcome-software-exe = Tanpa file penyiapan

# Line in that card.
welcome-software-exe-line = File penyiapan Windows, yang berakhiran .exe, tidak berjalan di sini. Cari aplikasinya di Aplikasi.

# Head of a card on the software page.
welcome-software-updates = Pembaruan di satu tempat

# Line in that card.
welcome-software-updates-line = Aplikasi dan Pengaturan menjaga semuanya tetap mutakhir, jadi tidak ada aplikasi yang butuh pembaru sendiri.

# Head of a card on the administrator password page.
# SAFETY: needs a human review before it ships
welcome-admin-why = Mengapa diminta

# Line in that card.
# SAFETY: needs a human review before it ships
welcome-admin-why-line = Memasang sesuatu untuk semua orang, atau mengubah disk, memengaruhi setiap pengguna. Jadi komputer meminta kata sandi dahulu.

# Head of a card on the administrator password page.
# SAFETY: needs a human review before it ships
welcome-admin-who = Kata sandi siapa

# Line in that card.
welcome-admin-who-line = Kata sandi seorang administrator, biasanya yang dipakai untuk masuk.

# Head of a card on the administrator password page.
# SAFETY: needs a human review before it ships
welcome-admin-not = Kapan tidak diminta

# Line in that card.
welcome-admin-not-line = Tidak diperlukan untuk aplikasi yang dipasang hanya untuk satu orang, atau untuk file pribadi.

# Head of a card on the snapshots page.
welcome-snap-taken = Dibuat otomatis

# Line in that card.
welcome-snap-taken-line = Pada sistem Btrfs, Trindle membuat snapshot sebelum dan sesudah setiap perubahan perangkat lunak.

# Head of a card on the snapshots page.
welcome-snap-boot = Jika tidak mau menyala

# Line in that card.
welcome-snap-boot-line = Di menu boot, pilih snapshot Trindle, lalu pilih sebuah snapshot.

# Head of a card on the custom words page.
welcome-words-change = Ubah sebuah kata

# Line in that card.
welcome-words-change-line = Temukan kata apa pun yang ditampilkan Trindle dan ketik penggantinya. Misalnya, ganti "Click here to open the file" dengan "Open it, brew".

# Head of a card on the custom words page.
# SAFETY: needs a human review before it ships
welcome-words-share = Bagikan satu lembar

# Line in that card.
welcome-words-share-line = Ekspor kata ke file, atau impor yang dikirim teman. Trindle memeriksanya sebelum dipakai.

# Head of a card on the custom words page.
welcome-words-all = Semua program sekaligus

# Line in that card.
welcome-words-all-line = Seluruh Trindle mengambil kata-katanya dari satu tempat, jadi perubahan terlihat di mana-mana.

# Line under the cards on the custom words page, saying where it is done.
welcome-words-where = Ada di Pengaturan, di bawah Wilayah dan bahasa. Bantuan menjelaskannya langkah demi langkah.

# Name of the round button that opens that Settings page.
welcome-words-open = Buka Wilayah dan bahasa

# Sentence under the title of the open-the-ring page, when one click at the edge opens it.
welcome-sentence-ring-one = Dorong penunjuk ke tepi layar mana pun dan klik sekali.

# Sentence under the title of the open-the-ring page, when the edge is set to a double click.
welcome-sentence-ring-two = Dorong penunjuk ke tepi layar mana pun dan klik dua kali.
# Sentence under the title of the open-the-menu page. Shown when the desktop has the bar, in place of the two sentences above.
welcome-sentence-ring-bar = Klik tombol menu di ujung kiri bilah.

# Sentence under the title of the crash reports page.
welcome-sentence-reports-plain = Laporan bersifat anonim, dan setiap laporan membantu memperbaiki masalah.

# Title of the page about the half circles at the top of the screen that show what is in use.
welcome-page-marks = Tanda di bagian atas

# Sentence under that title.
welcome-sentence-marks = Setengah lingkaran di atas berarti sebuah program sedang memakai sesuatu yang bersifat pribadi.

# Under each answer on the first page: how many pages that answer shows.
welcome-level-pages =
    { $n ->
       *[other] { $n } halaman
    }

# Under the answer for someone who has used Trindle.
welcome-level-closes = Menutup tur

# First point on the ring page, marked on the picture: the apps round the outside.
welcome-hello-apps = Aplikasi

# Line under it.
welcome-hello-apps-line = Letaknya di sekeliling. Klik kanan satu untuk menyimpannya di sana.
# Shown when the desktop has the bar, in place of the line above: the apps are in the menu, and keeping one puts it on the bar.
welcome-hello-apps-line-bar = Letaknya di menu. Klik kanan satu untuk menyimpannya di bilah.

# Second point: the round buttons in the middle.
welcome-hello-switches = Sakelar cepat

# Line under it.
welcome-hello-switches-line = Suara, Wi-Fi, Bluetooth, dan lainnya. Masing-masing cukup satu klik.
# Second point on the first page, marked on the picture. Shown when the desktop has the bar, in place of the head of the quick switches: the sliders and switches in the menu's left column.
welcome-hello-switches-bar = Penggeser dan sakelar
# Line under it. Shown when the desktop has the bar, in place of the line above.
welcome-hello-switches-line-bar = Penggeser untuk suara dan kecerahan, sakelar untuk mikrofon, Bluetooth, dan Wi-Fi.

# Third point: the clock.
welcome-hello-time = Waktu dan tanggal

# Line under it.
welcome-hello-time-line = Selalu ada di tengah.
# Shown when the desktop has the bar, in place of the line above.
welcome-hello-time-line-bar = Letaknya di ujung kanan bilah.

# Fourth point: the button at the bottom of the middle that lists every app.
welcome-hello-all = Semua aplikasi

# Line under it.
welcome-hello-all-line = Tombol di bagian bawah menampilkan semuanya.
# Shown when the desktop has the bar, in place of the line above.
welcome-hello-all-line-bar = Tombol menu di ujung kiri bilah menampilkan semuanya.

# First point on the open-the-ring page.
welcome-ring-edge = Dorong ke tepi

# Line under it.
welcome-ring-edge-line = Tepi mana pun bisa, bahkan saat jendela memenuhi layar.

# Second point, when one click opens the ring.
welcome-ring-click-one = Klik sekali

# Second point, when the edge is set to a double click.
welcome-ring-click-two = Klik dua kali

# Line under either.
welcome-ring-click-line = Ring terbuka di tengah layar.
# Second point on the open-the-menu page. Shown when the desktop has the bar, in place of the points about the edge and the clicks.
welcome-ring-menu-bar = Klik tombol menu
# Line under it.
welcome-ring-menu-line-bar = Letaknya di ujung kiri bilah.

# Fourth point.
welcome-ring-super = Atau tekan tombol Super

# Line under it.
welcome-ring-super-line = Biasanya bergambar logo Windows.

# Last point.
welcome-ring-close = Tutup

# Line under it.
welcome-ring-close-line = Klik di mana saja di luarnya, atau tekan Escape.
# First point on the open-the-ring page, beside a small picture of the ring with letters typed. All apps is the ring's button, as the desktop names it.
welcome-ring-type = Ring berisi favorit. Ketik untuk mencari aplikasi apa pun, atau buka Semua aplikasi.
# First point on the open-the-menu page, beside a small picture of the menu with letters typed. Shown when the desktop has the bar.
welcome-ring-type-bar = Ketik untuk mencari aplikasi
# Line under it.
welcome-ring-type-line-bar = Menu menyempit ke aplikasi yang cocok. Enter membuka yang pertama.

# Point on the files page, marked on the Trash.
welcome-files-trash = Tempat Sampah

# Line under it.
welcome-files-trash-line = File yang dihapus disimpan di sana sampai tempat sampah dikosongkan.

# Point on the software page, marked on the search box in the picture of Apps.
welcome-software-search = Cari aplikasi apa pun

# Line under it.
welcome-software-search-line = Ketik nama, atau telusuri menurut jenis di sebelah kiri.

# Point on the software page, marked on an app's install button.
welcome-software-install = Satu klik memasangnya

# Line under it.
welcome-software-install-line = Terpasang hanya untuk satu orang, tanpa kata sandi.

# Fourth point on the administrator password page.
welcome-admin-care = Hanya untuk yang dimulai

# Line under it.
welcome-admin-care-line = Ketik hanya untuk perubahan yang diminta sendiri, jangan pernah karena sebuah situs web atau pesan menyuruhnya.

# Head of the made-up password window in the picture on that page.
welcome-admin-sample-title = Kata sandi administrator

# What the made-up password window asks.
welcome-admin-sample-message = Autentikasi diperlukan untuk memasang program bagi semua pengguna komputer.

# The line under it in the made-up window.
welcome-admin-sample-note = Ketik kata sandi untuk mengizinkannya.

# The main button of the made-up window.
welcome-admin-sample-allow = Izinkan

# First point on the crash reports page.
welcome-reports-anon = Anonim

# Line under it.
welcome-reports-anon-line = Laporan tidak pernah berisi nama, alamat email, atau nama komputer.

# Second point.
welcome-reports-private = Tidak ada yang pribadi

# Line under it.
welcome-reports-private-line = Tanpa file, kata sandi, atau nama Wi-Fi. Nama folder, nama lain, dan alamat email dikosongkan.

# Point on the marks page, marked on the top edge of the picture.
welcome-marks-where = Tengah atas layar

# Line under it.
welcome-marks-where-line = Tanda itu tetap berada di atas semua jendela selama sebuah program memakai sesuatu yang bersifat pribadi.

# Head of the key of colours on the marks page.
welcome-marks-key = Arti setiap warna

# Point on the snapshots page, marked on the list.
welcome-snap-back = Kembali dengan satu klik

# Line under it.
welcome-snap-back-line = Mengembalikan sistem seperti pada saat itu.

# Point on the snapshots page, marked on the camera button.
welcome-snap-take = Buat satu sekarang

# Line under it.
welcome-snap-take-line = Lakukan kapan saja, sebelum mencoba sesuatu yang baru.

# Head of the column of the made-up word sheet that holds what Trindle says.
welcome-words-sheet-said = Kata Trindle

# Head of the column that holds the person's own words.
welcome-words-sheet-yours = Kata kustom

# Made-up own words in the sheet, in place of "Start using Trindle".
welcome-words-sheet-start = Mulai

# Made-up own words in the sheet, in place of "Install the chosen apps".
welcome-words-sheet-install = Pasang semuanya

# Made-up own words in the sheet, in place of "Close".
welcome-words-sheet-close = Selesai

# What the screen reader says for the screenshot of the ring.
welcome-picture-ring-shot = Ring yang terbuka. Aplikasi ada di sekelilingnya, sakelar cepat dan waktu di tengah, dan tombol semua aplikasi di bagian bawah. Angka menandai setiap bagian.
# Shown when the desktop has the bar, in place of the message above.
welcome-picture-ring-shot-bar = Bilah di sepanjang bagian bawah layar, dengan menunya terbuka. Aplikasi memenuhi menu, penggeser dan sakelar ada di kolom kirinya, tombol menu di ujung kiri bilah, dan waktu di ujung kanan. Angka menandai setiap bagian.

# What the screen reader says for the moving picture of opening the ring.
welcome-picture-ring-open = Sebuah layar. Penunjuk bergerak ke tepi paling atas dan mengklik, lalu ring terbuka di tengah. Kemudian tombol Super ditekan, dan ring terbuka lagi.
# Shown when the desktop has the bar, in place of the message above.
welcome-picture-ring-open-bar = Sebuah layar dengan bilah di sepanjang bagian bawah dan menunya terbuka. Penunjuk ada di tombol menu di ujung kiri. Di bawah layar ada tombol Super, yang juga membuka menu.

# What the screen reader says for the screenshot of Folders.
welcome-picture-folders = Folders menampilkan folder rumah, berisi Dokumen, Unduhan, Musik, dan Gambar. Angka menandai setiap bagian.

# What the screen reader says for the screenshot of Apps.
welcome-picture-apps = Aplikasi, terbuka di Temukan. Ada kotak pencarian dan daftar aplikasi populer, masing-masing dengan tombol pasang. Angka menandai setiap bagian.

# What the screen reader says for the screenshot of the Plugins page in Apps.
welcome-picture-plugins-shot = Aplikasi, terbuka di Plugin. Setiap plugin menampilkan apa yang diminta, dan memiliki tombol pasang.

# What the screen reader says for the screenshot of the report window.
welcome-picture-report = Jendela Laporkan masalah atau beri masukan. Ada kotak untuk menjelaskan masalah, dan satu baris yang menyebut isi laporan.

# What the screen reader says for the screenshot of Settings, Snapshots.
welcome-picture-snapshots = Pengaturan, Snapshot. Menampilkan daftar snapshot, masing-masing dengan tombol untuk kembali ke sana, dan tombol untuk membuat snapshot baru. Angka menandai setiap bagian.

# What the screen reader says for the picture of the password window.
welcome-picture-admin = Jendela kata sandi administrator di atas layar yang diredupkan. Jendela ini meminta kata sandi untuk memasang program bagi semua orang.

# What the screen reader says for the picture of the marks at the top of the screen.
welcome-picture-marks = Bagian atas layar dengan tiga setengah lingkaran menggantung dari tengah tepi atas, masing-masing dengan warnanya sendiri.

# What the screen reader says for the picture of a word sheet.
welcome-picture-sheet = Lembar kata. Kata-kata Trindle ada di kiri, dan kata-kata seseorang ada di kanan.

# First point on the plugins page.
welcome-plugins-in-apps = Di Aplikasi, di bawah Plugin

# Line under it.
welcome-plugins-in-apps-line = Setiap plugin diuji sebelum didaftarkan, dan satu klik memasangnya.

# Second point on the plugins page.
welcome-plugins-allowed = Hanya yang diizinkan

# Line under it.
welcome-plugins-allowed-line = Setiap plugin menyebut apa yang dibutuhkan, dan berjalan di kotaknya sendiri.

# Head of the list of plugins on offer now, read from the catalogue.
welcome-plugins-now = Tersedia sekarang

# Above the list of what an answer on the first page adds, for someone new to Linux.
welcome-level-adds = Menambahkan dasar-dasarnya:

# Above the list for someone who has used Linux.
welcome-level-shows = Menampilkan bagian khas Trindle:

# In the card for someone who has used Trindle: where the tour is found again.
welcome-level-again = Buka Welcome lagi dari Semua aplikasi.
welcome-beta-heading = Trindle beta
welcome-beta-line = Masukan Anda sangat kami harapkan.
welcome-beta-send = Laporkan masalah atau beri masukan

# What the screen reader says for the picture on the Good to know card about boxes.
welcome-picture-know-boxes = Aplikasi, Izin. Sakelar yang menunjukkan saat sebuah program memakai jaringan atau membuka file.

# What the screen reader says for the picture on the Good to know card about updates.
welcome-picture-know-updates = Aplikasi, Pembaruan. Sakelar Pembaruan keamanan menyala, diatur setiap hari.

# What the screen reader says for the picture on the Good to know card about the ring.
welcome-picture-know-ring = Bagian tengah ring. Tombol bulat untuk Pengaturan, Aplikasi, dan lainnya ada di atas waktu.
# Shown when the desktop has the bar, in place of the message above.
welcome-picture-know-ring-bar = Ujung kiri bilah. Pengaturan dan Aplikasi ada di daftar yang dibuka tombol Alat.

# What the screen reader says for the picture on the Good to know card about Help.
welcome-picture-know-help = Daftar di Pengaturan, dengan Bantuan di bagian bawah.

# Title of the firewall page.
welcome-page-firewall = Firewall

# The one sentence under the firewall page's title.
welcome-sentence-firewall = Pilih apakah komputer lain boleh terhubung.

# Heading of the first point on the firewall page.
welcome-firewall-on = Memblokir koneksi masuk

# Line under it.
welcome-firewall-on-line = Perangkat lain di jaringan tidak dapat menjangkau komputer kecuali komputer menghubungi mereka lebih dahulu. Menjelajah, pembaruan, dan printer tetap berfungsi.

# Heading of the second point on the firewall page.
welcome-firewall-ports = Port ditutup

# Line under it.
welcome-firewall-ports-line = Jika orang lain terhubung ke sebuah program di komputer, seperti server game, port-nya harus dibuka di Pengaturan, di bawah Firewall dan pemblokiran.

# The question on the firewall page.
welcome-firewall-question = Nyalakan firewall?

# Answer: switch the firewall on.
welcome-firewall-yes = Nyalakan

# Answer: leave the firewall off.
welcome-firewall-no = Biarkan mati

# Tooltip of the two answers.
welcome-firewall-choice = Firewall

# Small note under the answers.
welcome-firewall-settings = Dapat diubah nanti di Pengaturan, di bawah Firewall dan pemblokiran.

# Red words when the firewall could not be switched and no reason was given.
welcome-firewall-not-changed = Trindle tidak dapat mengubah firewall.

# What the firewall page's picture shows, for the screen reader.
welcome-picture-firewall = Pengaturan, Firewall dan pemblokiran. Menampilkan sakelar firewall dan sebuah port yang terbuka.



# Title of the closing step shown when the computer has no internet connection.
welcome-connect-title = Hubungkan ke internet

# The one line under that title.
welcome-connect-line = Koneksi diperlukan untuk pembaruan dan aplikasi baru.

# Small button of that step that opens the network settings.
welcome-connect-choose = Pengaturan jaringan

# Main button of that step, that ends the tour without a connection.
welcome-connect-skip = Lewati

# Shown on that step while the Wi-Fi networks nearby are being found.
welcome-wifi-looking = Mencari jaringan

# Shown on that step when the computer has no Wi-Fi.
welcome-wifi-none = Komputer tidak punya Wi-Fi.

# Shown on that step when Wi-Fi is switched off.
welcome-wifi-off = Wi-Fi mati.

# Button that switches Wi-Fi on.
welcome-wifi-turn-on = Nyalakan Wi-Fi

# Line at the bottom of that step.
welcome-wifi-cable = Kabel jaringan juga bisa.

# Button beside a Wi-Fi network that joins it. $name is the network's name.
welcome-wifi-connect = Sambungkan ke { $name }

# Beside the spinner on a network while it is being joined.
welcome-wifi-joining = Menyambung

# Beside the network the computer is joined to.
welcome-wifi-connected = Tersambung

# The box for a Wi-Fi network's password.
welcome-wifi-password = Kata sandi

# Buttons beside the password box.
welcome-wifi-join = Sambung

welcome-wifi-cancel = Batal

# Shown in red under the password box when the password was wrong.
welcome-wifi-wrong-password = Kata sandi salah.

# Shown in red when a network could not be joined. $name is the network's name.
welcome-wifi-failed = Tidak dapat menyambung ke { $name }.

welcome-page-style = Ring atau bilah
welcome-sentence-style = Pilih satu; Pengaturan dapat mengubahnya nanti.
welcome-style-ring = Ring
welcome-style-ring-line = Aplikasi dalam lingkaran, di tengah layar.
welcome-style-bar = Bilah
welcome-style-bar-line = Aplikasi dalam bilah di bagian bawah layar.
welcome-connect-button = Hubungkan
welcome-offline-title = Tidak terhubung
welcome-offline-line = Untuk memasang aplikasi, sambungkan ke internet.
welcome-app-image-viewer = Penampil gambar
welcome-app-document-viewer = Penampil dokumen
welcome-app-video-player = Pemutar video
welcome-wifi-failed-timed-out = { $name }: Waktu habis.
welcome-wifi-failed-refused = { $name }: Ditolak router.
welcome-wifi-failed-weak = { $name }: Sinyal terlalu lemah.
# At the foot of an apps page once Firefox, which is installed, has been unticked.
welcome-browser-goes = Firefox akan dihapus.
# The main button when taking Firefox off is all there is to do.
welcome-browser-remove = Hapus Firefox
# In red at the foot when Firefox did not come off. $why is the reason, in Flatpak's words.
welcome-browser-kept = Trindle tidak dapat menghapus Firefox. { $why }
# Name in the list of what starts at login, there only while Firefox still has to be installed.
welcome-browser-login = Pasang Firefox
