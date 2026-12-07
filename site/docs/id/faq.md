---
title: Tanya jawab Washi: solusi cepat dan panduan singkat
description: Jawaban cepat untuk Washi: keluar dari mode mesin tik atau fokus, memunculkan bar samping, melihat Markdown mentah, membatalkan format, sinkronisasi, ekspor.
nav: Tanya jawab
h1: Tanya jawab
lead: Jawaban singkat untuk pertanyaan yang paling sering diajukan. Pintasan ditampilkan untuk sistem Anda.
faq: true
---

## Ada yang hilang {#something-disappeared}

### Tab, bar samping, dan bar status hilang. Bagaimana memunculkannya kembali? {#the-tabs-sidebar-and-status-bar-are-gone-how-do-i-get-them-back}

Anda sedang berada di mode mesin tik. Tekan <kbd>escape</kbd> atau <kbd>f9</kbd> untuk keluar, atau klik tombol samar di kanan atas jendela. Lihat [Mode mesin tik](/docs/views/#typewriter-mode).

### Semua teks pudar kecuali satu paragraf. Bagaimana mengembalikannya? {#everything-except-one-paragraph-is-faded-how-do-i-undo-that}

Itu mode fokus. Tekan <kbd>f8</kbd>, atau pilih Tampilan → Mode Fokus.

### Bar samping hilang. Bagaimana menampilkannya lagi? {#the-sidebar-is-gone-how-do-i-show-it-again}

Tekan <kbd>cmd-\</kbd>, atau pilih Tampilan → Tampilkan atau Sembunyikan Bar Samping. Jika tab juga hilang, tekan <kbd>escape</kbd> lebih dulu.

### Saya melihat `#`, `**`, dan `|`, bukan format. Bagaimana kembali? {#i-see-and-instead-of-formatting-how-do-i-go-back}

Catatan sedang dalam mode sumber. Tekan <kbd>cmd-/</kbd> untuk melihatnya terformat lagi. File yang bukan Markdown, seperti `.txt`, `.json`, atau `.html`, selalu dibuka sebagai sumber.

### Teks tiba-tiba menjadi sangat besar atau sangat kecil. {#the-text-suddenly-got-very-big-or-very-small}

Tekan <kbd>cmd-0</kbd> untuk kembali ke ukuran sebenarnya. Untuk mengubah ukuran secara permanen, gunakan Pengaturan → Ukuran Teks.

### Panel asisten menghalangi. {#the-assistant-panel-is-in-the-way}

Tekan <kbd>cmd-shift-a</kbd> untuk menyembunyikannya.

## Menulis {#writing}

### Saya mengetik `**` atau `#` dan ingin tetap sebagai teks, bukan format. {#i-typed-or-and-want-to-keep-it-as-text-not-formatting}

Tekan <kbd>cmd-z</kbd> tepat setelah teks berubah menjadi format: satu kali urungkan mengembalikan persis apa yang Anda ketik.

### Bagaimana keluar dari blok kode? {#how-do-i-get-out-of-a-code-block}

Tekan <kbd>enter</kbd> di baris terakhir blok yang kosong, atau panah bawah di akhir catatan.

### Bagaimana keluar dari tabel? {#how-do-i-get-out-of-a-table}

Tekan <kbd>cmd-enter</kbd>. Kursor pindah ke baris setelah tabel.

### Bagaimana mengakhiri daftar? {#how-do-i-end-a-list}

Tekan <kbd>enter</kbd> pada item yang kosong.

### Bagaimana membuat baris baru tanpa paragraf baru? {#how-do-i-make-a-line-break-without-a-new-paragraph}

Tekan <kbd>shift-enter</kbd>.

### Bagaimana mengubah judul kembali menjadi teks biasa? {#how-do-i-turn-a-heading-back-into-normal-text}

Tekan <kbd>cmd-alt-0</kbd>, atau pilih Format → Paragraf.

### Tanda pisah dan tanda kutip berubah saat saya mengetik. Bagaimana menghentikannya? {#dashes-and-quotes-change-as-i-type-how-do-i-stop-it}

Nonaktifkan Pengaturan → **Tanda baca cerdas**. Untuk tetap memakainya tetapi mengganti jenis tanda kutip, gunakan Pengaturan → **Tanda kutip**. Tepat setelah perubahan terjadi, <kbd>cmd-z</kbd> mengurungkannya di tempat itu saja.

### Kurung yang saya ketik menambahkan kurung kedua. Bagaimana menghentikannya? {#a-bracket-i-type-adds-a-second-one-how-do-i-stop-it}

Nonaktifkan Pengaturan → **Tutup kurung dan tanda kutip**.

### `H~2~O` tampil sebagai coret atau teks biasa. Bagaimana mendapatkan subskrip? {#h2o-shows-as-strikethrough-or-as-plain-text-how-do-i-get-subscript}

Aktifkan Pengaturan → **Subskrip ~x~**. Awalnya nonaktif karena GitHub membaca `~` tunggal sebagai coret.

### Bagaimana menempel tanpa format? {#how-do-i-paste-without-formatting}

Tekan <kbd>cmd-shift-v</kbd>.

### Kata-kata diberi garis merah. Bagaimana menonaktifkan pemeriksaan ejaan? {#words-are-underlined-in-red-how-do-i-turn-off-spell-checking}

Nonaktifkan Pengaturan → **Periksa ejaan**. Untuk menerima satu kata, klik kanan kata itu lalu pilih **Pelajari Ejaan**.

### Pemeriksaan ejaan tidak berfungsi di Linux. {#spell-checking-doesnt-work-on-linux}

Washi memakai kamus Hunspell dari sistem. Instal kamus untuk bahasa Anda, misalnya `sudo apt install hunspell-en-us hunspell-ru`, lalu mulai ulang Washi.

## File {#files}

### Di mana catatan saya disimpan? {#where-are-my-notes-saved}

Di tempat Anda menyimpannya: Washi bekerja dengan file `.md` biasa di folder Anda sendiri. Catatan baru menanyakan lokasinya saat pertama kali Anda menekan <kbd>cmd-s</kbd>. Catatan tidak pernah disimpan di basis data tersembunyi.

### Saya keluar tanpa menyimpan. Apakah teks saya hilang? {#i-quit-without-saving-is-my-text-lost}

Tidak. Tab yang belum disimpan tetap disimpan dan muncul kembali saat Washi dibuka lagi, bahkan setelah crash.

### Catatan berubah di disk saat sedang saya buka. Lalu bagaimana? {#a-note-changed-on-disk-while-i-had-it-open-what-now}

Jika tidak ada editan yang belum disimpan, Washi memuat versi baru dengan sendirinya. Jika ada, sebuah bar meminta Anda memilih: **Muat dari Disk** memakai file di disk, **Pertahankan Versi Saya** menyimpan editan Anda.

### Bagaimana agar Washi membuka file Markdown saat diklik dua kali? {#how-do-i-make-washi-open-markdown-files-on-double-click}

Klik **Jadikan default** di bar yang menawarkannya, atau buka Pengaturan → File → File Markdown.

### Ke mana gambar disimpan saat saya meletakkannya ke catatan? {#where-do-pictures-go-when-i-drop-them-into-a-note}

Ke folder `assets` di samping catatan, dengan tautan di dalam catatan. Catatan dan gambarnya tetap bersama.

### Bagaimana menemukan catatan jika saya lupa letaknya? {#how-do-i-find-a-note-when-i-dont-remember-where-it-is}

Buka foldernya di bar samping, lalu tekan <kbd>cmd-p</kbd> untuk mencarinya berdasarkan nama, atau <kbd>cmd-shift-f</kbd> untuk mencari di teks semua catatan.

### Di mana pengaturan dan pintasan disimpan? {#where-are-the-settings-and-shortcuts-stored}

Di folder data: `~/Library/Application Support/dev.malikov.washi` di Mac, `%APPDATA%\dev.malikov.washi` di Windows, dan `~/.local/share/dev.malikov.washi` di Linux. Lihat [Folder data](/docs/settings/#data-folder).

### Bagaimana mengatur ulang semua pengaturan? {#how-do-i-reset-all-settings}

Keluar dari Washi, hapus `settings.json` dari folder data, lalu buka Washi lagi. Untuk mengatur ulang pintasan saja, gunakan **Atur Ulang Semua** di halaman Pintasan pada Pengaturan.

## Pintasan {#shortcuts}

### Bagaimana mengubah pintasan? {#how-do-i-change-a-shortcut}

Pengaturan → Pintasan, cari perintahnya, klik **Ubah**, lalu tekan tombol yang baru. Lihat [Mengubah pintasan](/docs/shortcuts/#change-a-shortcut).

### Pintasan tidak berfungsi. {#a-shortcut-doesnt-work}

Mungkin app lain menangkapnya lebih dulu, atau ada perintah Washi yang memakai tombol yang sama: Pengaturan → Pintasan menampilkan “Juga digunakan oleh” untuk tombol seperti itu. Pintasan format tidak berfungsi di mode sumber; tekan <kbd>cmd-/</kbd> untuk keluar darinya.

### F8 dan F9 tidak berfungsi di keyboard saya. {#f8-and-f9-dont-work-on-my-keyboard}

Di banyak laptop, tombol F mengatur kecerahan dan volume. Tahan Fn sambil menekannya, atau berikan tombol lain untuk perintah Mode Mesin Tik dan Mode Fokus di Pengaturan → Pintasan. Untuk keluar dari mode mesin tik, <kbd>escape</kbd> juga bisa dipakai.

## Sinkronisasi dan Git {#sync-and-git}

### Bagaimana memakai catatan yang sama di komputer dan ponsel? {#how-do-i-use-the-same-notes-on-my-computer-and-my-phone}

Simpan di repositori Git dan gunakan [sinkronisasi Git](/docs/git/), atau, antarperangkat Apple, di iCloud Drive.

### “Git tidak terinstal”. Apa yang harus saya lakukan? {#git-isnt-installed-what-do-i-do}

Instal Git: di Mac jalankan `xcode-select --install` di Terminal, di Windows instal Git for Windows, di Linux instal paket `git`.

### “Git tidak dapat masuk ke remote”. Apa yang harus saya lakukan? {#git-couldnt-sign-in-to-the-remote-what-do-i-do}

Git di komputer ini belum punya akses ke repositori. Masuk sekali di terminal, misalnya dengan `gh auth login` dan `gh auth setup-git`, atau siapkan kunci SSH. Lihat [Masuk](/docs/git/#signing-in).

### Pull berhenti karena konflik. {#pull-stopped-with-conflicts}

Buka catatan yang ditandai `!`, simpan teks yang Anda inginkan di antara baris `<<<<<<<` dan `>>>>>>>`, hapus baris penanda, simpan, lalu tekan **Lanjutkan**. **Batalkan** membatalkan pull.

### Ponsel saya membuat file bernama “(conflict …)”. {#my-phone-made-a-file-called-conflict}

Catatan itu berubah di dua perangkat sebelum keduanya tersinkron. Versi Anda tetap di tempatnya dan versi lain disimpan di sampingnya. Bandingkan keduanya, simpan yang Anda inginkan, lalu hapus salinannya.

## Ekspor dan slide {#export-and-slides}

### Ekspor ke EPUB meminta untuk mengunduh sesuatu. {#export-to-epub-asks-to-download-something}

EPUB, LaTeX, OpenDocument, dan RTF memerlukan Pandoc, pengonversi gratis berukuran sekitar 40 MB. Washi mengunduhnya sekali dan menyimpannya. PDF, Word, dan HTML tidak memerlukannya.

### Bagaimana cara mencetak? {#how-do-i-print}

File → Cetak. Di Windows dan Linux, catatan dibuka sebagai PDF di penampil sistem, lalu Anda mencetak dari sana.

### Bagaimana mengubah catatan menjadi slide? {#how-do-i-turn-a-note-into-slides}

Tampilan → Putar Tayangan Slide (<kbd>cmd-alt-p</kbd>). Baris `---` memisahkan slide; tanpa baris itu, setiap judul `#` dan `##` memulai slide baru. Lihat [Slide](/docs/slides/).

### Bagaimana melihat catatan pembicara selama tayangan slide? {#how-do-i-see-my-speaker-notes-during-a-slideshow}

Tekan <kbd>n</kbd>. Catatan pembicara adalah komentar HTML di slide: `<!-- like this -->`.

## Asisten {#assistant}

### Asisten mengatakan tidak ada asisten yang ditemukan. {#the-assistant-says-no-assistant-was-found}

Instal dan masuk ke salah satu dari Claude Code, Codex, Gemini CLI, atau Ollama, lalu buka kembali Washi. Lihat [Asisten](/docs/assistant/).

### Apakah Washi mengirim catatan saya ke suatu tempat? {#does-washi-send-my-notes-anywhere}

Hanya jika Anda memakai asisten, dan itu pun hanya ke alat AI yang Anda pilih, dengan akun Anda sendiri. Dengan Ollama, tidak ada yang keluar dari komputer. Washi sendiri tidak punya server, akun, atau pelacakan.

### Tombol Ganti di asisten tidak berfungsi. {#the-assistants-replace-button-doesnt-work}

Teks berubah saat asisten sedang bekerja, atau catatan sedang dalam mode sumber. Tekan <kbd>cmd-/</kbd> untuk keluar dari mode sumber, atau salin jawabannya dan tempel sendiri.
