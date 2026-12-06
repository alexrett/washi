---
title: Seting Washi: setiap pilihan diterangkan dengan contoh
description: Setiap seting Washi, nilai lalainya dan apa yang diubahnya: tema, fon, saiz teks, lebar lajur, bantuan menaip, tanda petik, slaid, pembantu dan fail.
nav: Seting
h1: Seting
lead: Setiap pilihan dalam Seting Washi, nilai asalnya dan apa yang diubahnya.
---

Buka Seting dengan <kbd>cmd-,</kbd>, atau daripada menu Washi pada Mac dan menu ☰ pada Windows dan Linux. Perubahan berkuat kuasa serta-merta; tiada butang Simpan. Seting mempunyai dua halaman: **Umum**, yang diterangkan di sini, dan **Pintasan**, yang diterangkan dalam [Pintasan papan kekunci](/docs/shortcuts/#change-a-shortcut).

## Penampilan {#appearance}

| Seting | Lalai | Fungsinya |
|---|---|---|
| Tema | Sistem | **Sistem** mengikut mod cerah atau gelap komputer anda. **Cerah** dan **Gelap** menetapkan salah satunya. Tema tersuai daripada folder themes juga muncul di sini. |
| Bahasa | Sistem | Bahasa menu dan mesej. Washi tersedia dalam 34 bahasa. |

<kbd>cmd-shift-l</kbd> bertukar antara cerah dan gelap pada bila-bila masa. Untuk membuat tema anda sendiri, lihat [Tema tersuai](/docs/views/#custom-themes).

## Teks {#text}

| Seting | Lalai | Fungsinya |
|---|---|---|
| Fon Teks | Sistem | Fon untuk teks nota. Mana-mana fon yang dipasang pada komputer. |
| Fon Kod | Monoruang Sistem | Fon untuk blok kod, kod sebaris dan mod sumber. |
| Saiz Teks | 16 | Saiz teks dalam poin pada zum 100%, dari 10 hingga 32. |
| Lebar Lajur | 48 | Lebar lajur teks dalam em, dari 30 hingga 120. Satu em memuatkan kira-kira dua aksara, jadi 48 memuatkan kira-kira 96 aksara sebaris. |

Contoh: dengan Saiz Teks 18 dan Lebar Lajur 40, teks lebih besar dan baris lebih pendek, jadi lebih mudah dibaca pada skrin besar. Zum (<kbd>cmd-=</kbd>, <kbd>cmd--</kbd>, <kbd>cmd-0</kbd>) mengubah saiz nota buat sementara tanpa mengubah seting ini.

## Menaip {#typing}

| Seting | Lalai | Fungsinya | Contoh |
|---|---|---|---|
| Nombor baris dalam blok kod | Mati | Menomborkan baris setiap blok kod. | |
| Superskrip ^x^ | Hidup | Teks di antara tanda sisipan dilukis lebih tinggi. Eksport menulisnya sebagai `<sup>`. | `x^2^` → x² |
| Subskrip ~x~ | Mati | Teks di antara tilde tunggal dilukis lebih rendah. Dimatikan pada mulanya kerana GitHub membaca `~` tunggal sebagai garis lorek. | `H~2~O` → H₂O |
| Tutup kurungan dan tanda petik | Hidup | Menaip kurungan atau tanda petik pembuka menambah penutupnya. Jika teks dipilih, ia membalut teks itu, dan `*`, `` ` `` serta `~` memformatnya. | `(` → `()` |
| Tanda baca pintar | Hidup | Menukar tanda mesin taip menjadi tanda tipografi. Tidak pernah di dalam kod. | `--` → —, `...` → …, `it's` → it’s |
| Tanda petik | Mengikut bahasa | Tanda petik yang ditaip oleh tanda baca pintar. | lihat di bawah |
| Kod pendek emoji | Hidup | Menukar kod di antara titik bertindih menjadi emoji, dan memaparkan senarai semasa anda menaip. | `:tada:` → 🎉 |
| Semak ejaan | Hidup | Menggariskan perkataan salah eja dengan titik merah. Klik kanan pada perkataan itu untuk cadangan, **Pelajari Ejaan** atau **Abaikan Ejaan**. | |

### Tanda petik {#quotes}

| Pilihan | Menaip `"quote"` menghasilkan |
|---|---|
| Mengikut bahasa | tanda petik bahasa Washi, daripada senarai di bawah |
| “ ” | “quote” |
| « » | «quote» |
| „ “ | „quote“ |
| Lurus | "quote", tidak berubah |

**Mengikut bahasa** mengikut bahasa menu Washi (Seting → Bahasa), bukan bahasa nota. Bahasa Rusia, Ukraine, Perancis, Sepanyol, Itali, Portugis, Catalan, Greek, Norway, Arab, Parsi dan Vietnam menggunakan « ». Bahasa Jerman, Czech, Slovak, Poland, Romania, Croatia, Hungary, Denmark, Bulgaria dan Lithuania menggunakan „ “. Semua bahasa lain menggunakan “ ”.

### Kamus ejaan {#spelling-dictionaries}

- **macOS** menggunakan kamus Mac sendiri. Perkataan yang anda pelajari dikongsi dengan app Mac lain.
- **Windows** menggunakan penyemak ejaan Windows sendiri, untuk bahasa yang ditambah dalam Seting Windows.
- **Linux** menggunakan kamus Hunspell daripada `/usr/share/hunspell` dan folder yang serupa. Pasang kamus untuk bahasa anda, contohnya `sudo apt install hunspell-de-de` atau `sudo dnf install hunspell-de`.

Setiap sistem tulisan disemak dalam bahasanya sendiri, jadi bahasa Rusia dan Inggeris dalam satu nota kedua-duanya disemak.

## Slaid {#slides}

Nilai lalai untuk setiap tayangan slaid. Seting pembentangan itu sendiri dalam front matter-nya diutamakan. Lihat [Slaid](/docs/slides/).

| Seting | Lalai | Fungsinya |
|---|---|---|
| Tema | Klasik | **Klasik**, **Hangat (Gaia)** atau **Tengah (Uncover)**: tiga tema Marp. |
| Slaid gelap | Mati | Teks cerah pada slaid gelap. Slaid dengan kelas `invert` kemudiannya menjadi cerah. |
| Saiz | 16:9 | 16:9 atau 4:3. |
| Fon slaid | Sama seperti teks | Fon untuk slaid sahaja. |
| Nombor slaid | Hidup | Nombor di penjuru setiap slaid. |
| Pengepala | kosong | Teks di bahagian atas setiap slaid. `{title}` digantikan dengan nama nota. |
| Pengaki | kosong | Teks di bahagian bawah setiap slaid, dengan `{title}` seperti dalam pengepala. |

Contoh: Pengaki `{title} · ACME` pada nota bernama `Q4 review.md` memaparkan “Q4 review · ACME” pada setiap slaid.

## Pembantu {#assistant}

| Seting | Lalai | Fungsinya |
|---|---|---|
| Pembantu | Automatik | Alat AI yang digunakan: Claude Code, Codex, Gemini CLI atau Ollama. **Automatik** mengambil yang pertama ditemui pada komputer. |
| Model untuk … | kosong | Nama model untuk alat itu. Jika kosong, lalai alat itu sendiri digunakan. |

Teks anda hanya dihantar kepada alat yang anda pilih. Lihat [Pembantu](/docs/assistant/).

## Fail {#files}

| Seting | Fungsinya |
|---|---|
| Fail Markdown | Menunjukkan sama ada Washi membuka fail `.md` apabila diklik dua kali, dengan butang untuk menjadikannya app lalai. Dipaparkan pada sistem yang membolehkan Washi menyemaknya. |
| Pandoc | Menunjukkan sama ada Pandoc dipasang, dengan butang untuk memuat turunnya. Pandoc hanya diperlukan untuk mengeksport EPUB, LaTeX, OpenDocument dan RTF. |

## Folder data {#data-folder}

Seting, pintasan, tema tersuai dan tab yang belum disimpan disimpan dalam satu folder:

| Sistem | Folder |
|---|---|
| macOS | `~/Library/Application Support/dev.malikov.washi` |
| Windows | `%APPDATA%\dev.malikov.washi` |
| Linux | `~/.local/share/dev.malikov.washi` |

Di dalamnya:

- `settings.json`: seting dalam halaman ini.
- `keymap.json`: pintasan anda sendiri. Lihat [keymap.json](/docs/shortcuts/#keymapjson).
- `themes/`: tema tersuai.

Untuk bermula semula dengan seting lalai, keluar dari Washi dan padam `settings.json`. Jika fail itu tidak boleh dibaca, Washi bermula dengan seting lalai dan menyimpan fail yang rosak sebagai `settings.json.bad`.

### settings.json {#settingsjson}

Fail ini boleh disunting secara manual semasa Washi ditutup. Setiap kunci adalah pilihan:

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

- `theme`: `"system"`, `"light"`, `"dark"` atau nama tema tersuai.
- `quotes`: `"auto"`, `"curly"`, `"guillemets"`, `"low"` atau `"straight"`.
- `font_family`, `mono_font_family`, `language`, `ai_provider`: `null` bermaksud pilihan sistem atau Automatik.
- `offer_default_app`: `false` menyembunyikan bar yang menawarkan untuk membuka fail Markdown dengan Washi.

### Seting berasingan untuk pengujian {#separate-settings-for-testing}

Tetapkan pemboleh ubah persekitaran `WASHI_SESSION_DIR` kepada folder lain untuk menjalankan Washi dengan seting dan tab belum disimpan tersendiri, contohnya untuk mencuba binaan baharu tanpa menyentuh seting anda sendiri:

```bash
WASHI_SESSION_DIR=/tmp/washi-test /Applications/Washi.app/Contents/MacOS/washi
```
