---
title: Pengaturan Washi: setiap opsi dijelaskan dengan contoh
description: Semua pengaturan Washi, nilai default-nya, dan apa yang diubahnya: tema, font, ukuran teks, lebar kolom, bantuan mengetik, tanda kutip, slide, asisten, file.
nav: Pengaturan
h1: Pengaturan
lead: Setiap opsi di Pengaturan Washi, nilai awalnya, dan apa yang diubahnya.
---

Buka Pengaturan dengan <kbd>cmd-,</kbd>, atau dari menu Washi di Mac dan menu ☰ di Windows dan Linux. Perubahan langsung berlaku; tidak ada tombol Simpan. Pengaturan punya dua halaman: **Umum**, yang dijelaskan di sini, dan **Pintasan**, yang dijelaskan di [Pintasan keyboard](/docs/shortcuts/#change-a-shortcut).

## Tampilan {#appearance}

| Pengaturan | Default | Fungsinya |
|---|---|---|
| Tema | Sistem | **Sistem** mengikuti mode terang atau gelap komputer Anda. **Terang** dan **Gelap** memakai salah satunya secara tetap. Tema khusus dari folder themes juga muncul di sini. |
| Bahasa | Sistem | Bahasa menu dan pesan. Washi tersedia dalam 34 bahasa. |

<kbd>cmd-shift-l</kbd> beralih antara terang dan gelap kapan saja. Untuk membuat tema Anda sendiri, lihat [Tema khusus](/docs/views/#custom-themes).

## Teks {#text}

| Pengaturan | Default | Fungsinya |
|---|---|---|
| Font Teks | Sistem | Font untuk teks catatan. Font apa pun yang terinstal di komputer. |
| Font Kode | Monospasi Sistem | Font untuk blok kode, kode sebaris, dan mode sumber. |
| Ukuran Teks | 16 | Ukuran teks dalam poin pada zoom 100%, dari 10 sampai 32. |
| Lebar Kolom | 48 | Lebar kolom teks dalam em, dari 30 sampai 120. Satu em memuat sekitar dua karakter, jadi 48 memuat sekitar 96 karakter per baris. |

Contoh: dengan Ukuran Teks 18 dan Lebar Kolom 40, teks menjadi lebih besar dan barisnya lebih pendek, sehingga lebih mudah dibaca di layar besar. Zoom (<kbd>cmd-=</kbd>, <kbd>cmd--</kbd>, <kbd>cmd-0</kbd>) mengubah ukuran catatan untuk sementara tanpa mengubah pengaturan ini.

## Pengetikan {#typing}

| Pengaturan | Default | Fungsinya | Contoh |
|---|---|---|---|
| Nomor baris di blok kode | Nonaktif | Memberi nomor pada baris setiap blok kode. | |
| Superskrip ^x^ | Aktif | Teks di antara tanda sisipan digambar lebih tinggi. Saat diekspor, ditulis sebagai `<sup>`. | `x^2^` → x² |
| Subskrip ~x~ | Nonaktif | Teks di antara tilde tunggal digambar lebih rendah. Awalnya nonaktif karena GitHub membaca `~` tunggal sebagai coret. | `H~2~O` → H₂O |
| Tutup kurung dan tanda kutip | Aktif | Mengetik kurung atau tanda kutip pembuka akan menambahkan penutupnya. Jika ada teks yang dipilih, teks itu diapit, dan `*`, `` ` `` serta `~` memformatnya. | `(` → `()` |
| Tanda baca cerdas | Aktif | Mengubah tanda ketik mesin tik menjadi tanda tipografis. Tidak pernah di dalam kode. | `--` → —, `...` → …, `it's` → it’s |
| Tanda kutip | Sesuai bahasa | Tanda kutip yang diketik oleh tanda baca cerdas. | lihat di bawah |
| Kode pendek emoji | Aktif | Mengubah kode di antara titik dua menjadi emoji, dan menampilkan daftar saat Anda mengetik. | `:tada:` → 🎉 |
| Periksa ejaan | Aktif | Menandai kata yang salah eja dengan titik merah. Klik kanan kata itu untuk melihat saran, **Pelajari Ejaan**, atau **Abaikan Ejaan**. | |

### Tanda kutip {#quotes}

| Pilihan | Mengetik `"quote"` menghasilkan |
|---|---|
| Sesuai bahasa | tanda kutip untuk bahasa Washi, sesuai daftar di bawah |
| “ ” | “quote” |
| « » | «quote» |
| „ “ | „quote“ |
| Lurus | "quote", tidak berubah |

**Sesuai bahasa** mengikuti bahasa menu Washi (Pengaturan → Bahasa), bukan bahasa catatan. Bahasa Rusia, Ukraina, Prancis, Spanyol, Italia, Portugis, Katalan, Yunani, Norwegia, Arab, Persia, dan Vietnam memakai « ». Bahasa Jerman, Ceko, Slowakia, Polandia, Rumania, Kroasia, Hungaria, Denmark, Bulgaria, dan Lituania memakai „ “. Semua bahasa lain memakai “ ”.

### Kamus ejaan {#spelling-dictionaries}

- **macOS** memakai kamus Mac sendiri. Kata yang Anda pelajari dibagikan dengan app Mac lain.
- **Windows** memakai pemeriksa ejaan bawaan Windows, untuk bahasa yang ditambahkan di Pengaturan Windows.
- **Linux** memakai kamus Hunspell dari `/usr/share/hunspell` dan folder serupa. Instal kamus untuk bahasa Anda, misalnya `sudo apt install hunspell-de-de` atau `sudo dnf install hunspell-de`.

Setiap sistem tulisan diperiksa dalam bahasanya sendiri, jadi teks Rusia dan Inggris dalam satu catatan sama-sama diperiksa.

## Slide {#slides}

Nilai default untuk setiap tayangan slide. Pengaturan presentasi itu sendiri di front matter-nya lebih diutamakan. Lihat [Slide](/docs/slides/).

| Pengaturan | Default | Fungsinya |
|---|---|---|
| Tema | Klasik | **Klasik**, **Hangat (Gaia)**, atau **Rata Tengah (Uncover)**: tiga tema Marp. |
| Slide gelap | Nonaktif | Teks terang pada slide gelap. Slide dengan kelas `invert` kemudian menjadi terang. |
| Ukuran | 16:9 | 16:9 atau 4:3. |
| Font slide | Sama dengan teks | Font khusus untuk slide. |
| Nomor slide | Aktif | Nomor di sudut setiap slide. |
| Header | kosong | Teks di bagian atas setiap slide. `{title}` diganti dengan nama catatan. |
| Footer | kosong | Teks di bagian bawah setiap slide, dengan `{title}` seperti pada header. |

Contoh: Footer `{title} · ACME` pada catatan bernama `Q4 review.md` menampilkan “Q4 review · ACME” di setiap slide.

## Asisten {#assistant}

| Pengaturan | Default | Fungsinya |
|---|---|---|
| Asisten | Otomatis | Alat AI yang dipakai: Claude Code, Codex, Gemini CLI, atau Ollama. **Otomatis** memakai yang pertama ditemukan di komputer. |
| Model untuk … | kosong | Nama model untuk alat tersebut. Jika kosong, dipakai default alat itu sendiri. |

Teks Anda hanya dikirim ke alat yang Anda pilih. Lihat [Asisten](/docs/assistant/).

## File {#files}

| Pengaturan | Fungsinya |
|---|---|
| File Markdown | Menunjukkan apakah Washi membuka file `.md` saat diklik dua kali, dengan tombol untuk menjadikannya app default. Ditampilkan di sistem tempat Washi bisa memeriksanya. |
| Pandoc | Menunjukkan apakah Pandoc sudah terinstal, dengan tombol untuk mengunduhnya. Pandoc hanya diperlukan untuk ekspor EPUB, LaTeX, OpenDocument, dan RTF. |

## Folder data {#data-folder}

Pengaturan, pintasan, tema khusus, dan tab yang belum disimpan disimpan di satu folder:

| Sistem | Folder |
|---|---|
| macOS | `~/Library/Application Support/dev.malikov.washi` |
| Windows | `%APPDATA%\dev.malikov.washi` |
| Linux | `~/.local/share/dev.malikov.washi` |

Isinya:

- `settings.json`: pengaturan di halaman ini.
- `keymap.json`: pintasan Anda sendiri. Lihat [keymap.json](/docs/shortcuts/#keymapjson).
- `themes/`: tema khusus.

Untuk memulai ulang dengan pengaturan default, keluar dari Washi dan hapus `settings.json`. Jika file itu tidak bisa dibaca, Washi dimulai dengan pengaturan default dan menyimpan file yang rusak sebagai `settings.json.bad`.

### settings.json {#settingsjson}

File ini bisa diedit secara manual selama Washi tertutup. Setiap kunci bersifat opsional:

```json
{
  "theme": "dark",
  "font_family": "Georgia",
  "mono_font_family": "JetBrains Mono",
  "font_size": 18,
  "content_width": 40,
  "language": "en",
  "auto_pair": true,
  "smart_punctuation": true,
  "quotes": "curly",
  "emoji_shortcodes": true,
  "spell_check": true,
  "code_line_numbers": false,
  "superscript": true,
  "subscript": false,
  "ai_provider": null,
  "ai_models": { "claude": "sonnet" },
  "offer_default_app": true,
  "slides": {
    "theme": "gaia",
    "dark": false,
    "size": "16:9",
    "paginate": true,
    "header": "",
    "footer": "{title}",
    "font_family": null
  }
}
```

- `theme`: `"system"`, `"light"`, `"dark"`, atau nama tema khusus.
- `quotes`: `"auto"`, `"curly"`, `"guillemets"`, `"low"`, atau `"straight"`.
- `font_family`, `mono_font_family`, `language`, `ai_provider`: `null` berarti pilihan sistem atau Otomatis.
- `offer_default_app`: `false` menyembunyikan bar yang menawarkan untuk membuka file Markdown dengan Washi.

### Pengaturan terpisah untuk pengujian {#separate-settings-for-testing}

Atur variabel lingkungan `WASHI_SESSION_DIR` ke folder lain untuk menjalankan Washi dengan pengaturan dan tab belum tersimpan tersendiri, misalnya untuk mencoba build baru tanpa menyentuh milik Anda:

```bash
WASHI_SESSION_DIR=/tmp/washi-test /Applications/Washi.app/Contents/MacOS/washi
```
