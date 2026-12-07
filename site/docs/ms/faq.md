---
title: Soal jawab Washi: penyelesaian pantas dan panduan ringkas
description: Jawapan pantas untuk Washi: keluar dari mod mesin taip atau fokus, dapatkan semula bar sisi, lihat Markdown mentah, buat asal format, fail, segerak, eksport.
nav: Soal jawab
h1: Soal jawab
lead: Jawapan ringkas kepada soalan yang paling kerap ditanya. Pintasan dipaparkan untuk sistem anda.
faq: true
---

## Sesuatu hilang {#something-disappeared}

### Tab, bar sisi dan bar status hilang. Bagaimana mendapatkannya semula? {#the-tabs-sidebar-and-status-bar-are-gone-how-do-i-get-them-back}

Anda berada dalam mod mesin taip. Tekan <kbd>escape</kbd> atau <kbd>f9</kbd> untuk keluar, atau klik butang pudar di penjuru kanan atas tetingkap. Lihat [Mod mesin taip](/docs/views/#typewriter-mode).

### Semuanya pudar kecuali satu perenggan. Bagaimana membatalkannya? {#everything-except-one-paragraph-is-faded-how-do-i-undo-that}

Itu mod fokus. Tekan <kbd>f8</kbd>, atau pilih Paparan → Mod Fokus.

### Bar sisi hilang. Bagaimana memaparkannya semula? {#the-sidebar-is-gone-how-do-i-show-it-again}

Tekan <kbd>cmd-\</kbd>, atau pilih Paparan → Tunjukkan atau Sembunyikan Bar Sisi. Jika tab juga hilang, tekan <kbd>escape</kbd> dahulu.

### Saya nampak `#`, `**` dan `|`, bukan format. Bagaimana untuk kembali? {#i-see-and-instead-of-formatting-how-do-i-go-back}

Nota berada dalam mod sumber. Tekan <kbd>cmd-/</kbd> untuk melihatnya berformat semula. Fail yang bukan Markdown, seperti `.txt`, `.json` atau `.html`, sentiasa dibuka sebagai sumber.

### Teks tiba-tiba menjadi sangat besar atau sangat kecil. {#the-text-suddenly-got-very-big-or-very-small}

Tekan <kbd>cmd-0</kbd> untuk kembali ke saiz sebenar. Untuk menukar saiz secara kekal, gunakan Seting → Saiz Teks.

### Panel pembantu menghalang. {#the-assistant-panel-is-in-the-way}

Tekan <kbd>cmd-shift-a</kbd> untuk menyembunyikannya.

## Menulis {#writing}

### Saya menaip `**` atau `#` dan mahu mengekalkannya sebagai teks, bukan format. {#i-typed-or-and-want-to-keep-it-as-text-not-formatting}

Tekan <kbd>cmd-z</kbd> sejurus selepas ia bertukar menjadi format: satu buat asal mengembalikan tepat apa yang anda taip.

### Bagaimana keluar dari blok kod? {#how-do-i-get-out-of-a-code-block}

Tekan <kbd>enter</kbd> pada baris terakhir blok yang kosong, atau anak panah bawah di hujung nota.

### Bagaimana keluar dari jadual? {#how-do-i-get-out-of-a-table}

Tekan <kbd>cmd-enter</kbd>. Kursor beralih ke baris selepas jadual.

### Bagaimana menamatkan senarai? {#how-do-i-end-a-list}

Tekan <kbd>enter</kbd> pada item kosong.

### Bagaimana membuat baris baharu tanpa perenggan baharu? {#how-do-i-make-a-line-break-without-a-new-paragraph}

Tekan <kbd>shift-enter</kbd>.

### Bagaimana menukar tajuk kembali menjadi teks biasa? {#how-do-i-turn-a-heading-back-into-normal-text}

Tekan <kbd>cmd-alt-0</kbd>, atau pilih Format → Perenggan.

### Sempang dan tanda petik berubah semasa saya menaip. Bagaimana menghentikannya? {#dashes-and-quotes-change-as-i-type-how-do-i-stop-it}

Matikan Seting → **Tanda baca pintar**. Untuk mengekalkannya tetapi menukar tanda petik, gunakan Seting → **Tanda petik**. Sejurus selepas perubahan, <kbd>cmd-z</kbd> membuat asal perubahan itu di tempat tersebut sahaja.

### Kurungan yang saya taip menambah kurungan kedua. Bagaimana menghentikannya? {#a-bracket-i-type-adds-a-second-one-how-do-i-stop-it}

Matikan Seting → **Tutup kurungan dan tanda petik**.

### `H~2~O` dipaparkan sebagai garis lorek atau teks biasa. Bagaimana mendapatkan subskrip? {#h2o-shows-as-strikethrough-or-as-plain-text-how-do-i-get-subscript}

Hidupkan Seting → **Subskrip ~x~**. Ia dimatikan pada mulanya kerana GitHub membaca `~` tunggal sebagai garis lorek.

### Bagaimana menampal tanpa format? {#how-do-i-paste-without-formatting}

Tekan <kbd>cmd-shift-v</kbd>.

### Perkataan bergaris merah. Bagaimana mematikan semakan ejaan? {#words-are-underlined-in-red-how-do-i-turn-off-spell-checking}

Matikan Seting → **Semak ejaan**. Untuk menerima satu perkataan, klik kanan padanya dan pilih **Pelajari Ejaan**.

### Semakan ejaan tidak berfungsi pada Linux. {#spell-checking-doesnt-work-on-linux}

Washi menggunakan kamus Hunspell sistem. Pasang kamus untuk bahasa anda, contohnya `sudo apt install hunspell-en-us hunspell-ru`, dan mulakan semula Washi.

## Fail {#files}

### Di manakah nota saya disimpan? {#where-are-my-notes-saved}

Di tempat anda menyimpannya: Washi berfungsi dengan fail `.md` biasa dalam folder anda sendiri. Nota baharu meminta lokasi kali pertama anda menekan <kbd>cmd-s</kbd>. Nota tidak pernah disimpan dalam pangkalan data tersembunyi.

### Saya keluar tanpa menyimpan. Adakah teks saya hilang? {#i-quit-without-saving-is-my-text-lost}

Tidak. Tab yang belum disimpan dikekalkan dan kembali apabila Washi dimulakan semula, walaupun selepas ranap.

### Nota berubah pada cakera semasa saya membukanya. Apa sekarang? {#a-note-changed-on-disk-while-i-had-it-open-what-now}

Jika anda tiada suntingan yang belum disimpan, Washi memuatkan versi baharu dengan sendirinya. Jika ada, satu bar meminta anda memilih: **Muatkan daripada Cakera** mengambil fail pada cakera, **Kekalkan Versi Saya** mengekalkan suntingan anda.

### Bagaimana menjadikan Washi membuka fail Markdown apabila diklik dua kali? {#how-do-i-make-washi-open-markdown-files-on-double-click}

Klik **Jadikan lalai** pada bar yang menawarkannya, atau pergi ke Seting → Fail → Fail Markdown.

### Ke mana gambar pergi apabila saya melepaskannya ke dalam nota? {#where-do-pictures-go-when-i-drop-them-into-a-note}

Ke folder `assets` di sebelah nota, dengan pautan dalam nota. Nota dan gambarnya kekal bersama.

### Bagaimana mencari nota apabila saya tidak ingat di mana ia berada? {#how-do-i-find-a-note-when-i-dont-remember-where-it-is}

Buka foldernya dalam bar sisi, kemudian tekan <kbd>cmd-p</kbd> untuk mencarinya mengikut nama, atau <kbd>cmd-shift-f</kbd> untuk mencari dalam teks setiap nota.

### Di manakah seting dan pintasan disimpan? {#where-are-the-settings-and-shortcuts-stored}

Dalam folder data: `~/Library/Application Support/dev.malikov.washi` pada Mac, `%APPDATA%\dev.malikov.washi` pada Windows dan `~/.local/share/dev.malikov.washi` pada Linux. Lihat [Folder data](/docs/settings/#data-folder).

### Bagaimana menetapkan semula semua seting? {#how-do-i-reset-all-settings}

Keluar dari Washi, padam `settings.json` daripada folder data dan mulakan Washi semula. Untuk menetapkan semula pintasan sahaja, gunakan **Set Semula Semua** pada halaman Pintasan dalam Seting.

## Pintasan {#shortcuts}

### Bagaimana menukar pintasan? {#how-do-i-change-a-shortcut}

Seting → Pintasan, cari arahan itu, klik **Tukar** dan tekan kekunci baharu. Lihat [Menukar pintasan](/docs/shortcuts/#change-a-shortcut).

### Pintasan tidak berfungsi. {#a-shortcut-doesnt-work}

App lain mungkin mengambilnya dahulu, atau arahan Washi lain mungkin menggunakan kekunci yang sama: Seting → Pintasan memaparkan “Turut digunakan oleh” untuk kekunci sedemikian. Pintasan pemformatan tidak berfungsi dalam mod sumber; tekan <kbd>cmd-/</kbd> untuk keluar daripadanya.

### F8 dan F9 tidak berfungsi pada papan kekunci saya. {#f8-and-f9-dont-work-on-my-keyboard}

Pada banyak komputer riba, kekunci F mengawal kecerahan dan kelantangan. Tahan Fn sambil menekannya, atau berikan kekunci lain kepada arahan Mod Mesin Taip dan Mod Fokus dalam Seting → Pintasan. Untuk keluar dari mod mesin taip, <kbd>escape</kbd> juga boleh digunakan.

## Segerak dan Git {#sync-and-git}

### Bagaimana menggunakan nota yang sama pada komputer dan telefon saya? {#how-do-i-use-the-same-notes-on-my-computer-and-my-phone}

Simpan nota dalam repositori Git dan gunakan [penyegerakan Git](/docs/git/), atau, antara peranti Apple, dalam iCloud Drive.

### “Git tidak dipasang”. Apa yang perlu saya buat? {#git-isnt-installed-what-do-i-do}

Pasang Git: pada Mac jalankan `xcode-select --install` dalam Terminal, pada Windows pasang Git for Windows, pada Linux pasang pakej `git`.

### “Git tidak dapat log masuk ke remote”. Apa yang perlu saya buat? {#git-couldnt-sign-in-to-the-remote-what-do-i-do}

Git pada komputer ini belum mempunyai akses ke repositori. Log masuk sekali dalam terminal, contohnya dengan `gh auth login` dan `gh auth setup-git`, atau sediakan kunci SSH. Lihat [Log masuk](/docs/git/#signing-in).

### Pull berhenti kerana konflik. {#pull-stopped-with-conflicts}

Buka nota yang ditanda `!`, kekalkan teks yang anda mahu di antara baris `<<<<<<<` dan `>>>>>>>`, padam baris penanda, simpan dan tekan **Teruskan**. **Batalkan** membatalkan pull.

### Telefon saya membuat fail bernama “(conflict …)”. {#my-phone-made-a-file-called-conflict}

Nota itu berubah pada dua peranti sebelum ia disegerakkan. Versi anda kekal di tempatnya dan versi lain disimpan di sebelahnya. Bandingkan kedua-duanya, simpan apa yang anda mahu dan padam salinan itu.

## Eksport dan slaid {#export-and-slides}

### Eksport ke EPUB meminta untuk memuat turun sesuatu. {#export-to-epub-asks-to-download-something}

EPUB, LaTeX, OpenDocument dan RTF memerlukan Pandoc, penukar percuma kira-kira 40 MB. Washi memuat turunnya sekali dan menyimpannya. PDF, Word dan HTML tidak memerlukannya.

### Bagaimana mencetak? {#how-do-i-print}

Fail → Cetak. Pada Windows dan Linux, nota dibuka sebagai PDF dalam pemapar sistem, dan anda mencetak dari situ.

### Bagaimana menukar nota menjadi slaid? {#how-do-i-turn-a-note-into-slides}

Paparan → Main Tayangan Slaid (<kbd>cmd-alt-p</kbd>). Baris dengan `---` memisahkan slaid; tanpanya, setiap tajuk `#` dan `##` memulakan satu slaid. Lihat [Slaid](/docs/slides/).

### Bagaimana melihat nota penyampai semasa tayangan slaid? {#how-do-i-see-my-speaker-notes-during-a-slideshow}

Tekan <kbd>n</kbd>. Nota penyampai ialah ulasan HTML pada slaid: `<!-- like this -->`.

## Pembantu {#assistant}

### Pembantu mengatakan tiada pembantu ditemui. {#the-assistant-says-no-assistant-was-found}

Pasang dan log masuk ke salah satu daripada Claude Code, Codex, Gemini CLI atau Ollama, kemudian buka semula Washi. Lihat [Pembantu](/docs/assistant/).

### Adakah Washi menghantar nota saya ke mana-mana? {#does-washi-send-my-notes-anywhere}

Hanya jika anda menggunakan pembantu, dan itu pun hanya kepada alat AI yang anda pilih, di bawah akaun anda sendiri. Dengan Ollama, tiada apa-apa yang meninggalkan komputer. Washi sendiri tiada pelayan, akaun atau penjejakan.

### Butang Gantikan pembantu tidak berfungsi. {#the-assistants-replace-button-doesnt-work}

Teks berubah semasa pembantu sedang bekerja, atau nota berada dalam mod sumber. Tekan <kbd>cmd-/</kbd> untuk keluar dari mod sumber, atau salin jawapan dan tampalkannya sendiri.
