---
title: Menulis Markdown di Washi: sintaks dengan contoh
description: Apa yang diketik di Washi untuk judul, daftar, tugas, tabel, kode, rumus, diagram, tautan, tautan wiki, gambar, catatan kaki, dan peringatan, dengan contoh.
nav: Menulis dalam Markdown
h1: Menulis dalam Markdown
lead: Ketik Markdown dan Washi langsung memformatnya. File tetap menyimpan Markdown-nya, jadi app lain mana pun bisa membacanya.
---

## Cara kerjanya {#how-it-works}

Washi tidak punya pratinjau terpisah. Saat Anda mengetik `## ` di awal baris, baris itu langsung menjadi judul. Saat Anda menutup `**bold**`, tanda bintangnya hilang dan kata itu menjadi tebal. Satu kali <kbd>cmd-z</kbd> mengembalikan teks aslinya jika Anda memang ingin tanda bintangnya.

Anda juga bisa memformat dengan pintasan dan menu Format, tanpa mengetik Markdown sama sekali. Untuk melihat dan mengedit Markdown mentah, tekan <kbd>cmd-/</kbd> untuk [mode sumber](/docs/views/#source-mode).

## Teks {#text}

| Yang Anda ketik | Hasilnya | Atau tekan |
|---|---|---|
| `**bold**` | **tebal** | <kbd>cmd-b</kbd> |
| `*italic*` | *miring* | <kbd>cmd-i</kbd> |
| `~~struck~~` | dicoret | <kbd>cmd-shift-x</kbd> |
| backtick di kedua sisi | `code` | <kbd>cmd-e</kbd> |
| `<mark>marked</mark>` | disorot | <kbd>cmd-shift-h</kbd> |
| `x^2^` | x² (superskrip) | |
| `H~2~O` | H₂O (subskrip, jika diaktifkan di Pengaturan) | |
| `[Washi](https://washi.malikov.tech)` | tautan | <kbd>cmd-k</kbd> |

Saat ada teks yang dipilih, mengetik `*`, `` ` `` atau `~` mengapit pilihan itu dengan tanda tersebut. Tanda kurung dan tanda kutip juga mengapit pilihan.

<kbd>shift-enter</kbd> memulai baris baru di dalam paragraf yang sama.

## Judul {#headings}

Ketik satu sampai enam `#` dan spasi di awal baris:

```markdown
# Judul 1
## Judul 2
### Judul 3
```

Atau tekan <kbd>cmd-1</kbd> sampai <kbd>cmd-6</kbd>. <kbd>cmd-alt-0</kbd> mengubah judul kembali menjadi teks biasa. Judul muncul di Kerangka pada bar samping (<kbd>cmd-shift-2</kbd>); klik salah satunya untuk melompat ke sana.

## Daftar dan tugas {#lists-and-tasks}

| Yang Anda ketik di awal baris | Hasilnya |
|---|---|
| `- ` atau `* ` atau `+ ` | daftar berpoin |
| `1. ` | daftar bernomor |
| `[ ] ` atau `- [ ] ` | tugas yang belum dicentang |
| `[x] ` | tugas yang sudah dicentang |
| `> ` | kutipan |
| `---` lalu <kbd>enter</kbd> | garis horizontal |

- <kbd>tab</kbd> menjorokkan item daftar, <kbd>shift-tab</kbd> mengembalikannya.
- <kbd>enter</kbd> pada item kosong mengakhiri daftar.
- Klik kotak centang untuk mencentangnya.
- Pintasan menu Format: daftar berpoin <kbd>cmd-alt-u</kbd>, daftar bernomor <kbd>cmd-alt-o</kbd>, daftar tugas <kbd>cmd-alt-x</kbd>, kutipan <kbd>cmd-alt-q</kbd>.

## Peringatan {#alerts}

Peringatan gaya GitHub adalah kutipan dengan label di baris pertamanya:

```markdown
> [!TIP]
> Tekan Esc untuk keluar dari mode mesin tik.
```

Labelnya adalah `[!NOTE]`, `[!TIP]`, `[!IMPORTANT]`, `[!WARNING]`, dan `[!CAUTION]`. Masing-masing digambar dengan warnanya sendiri.

## Tabel {#tables}

Ketik baris header lalu tekan <kbd>enter</kbd>:

```markdown
| Nama | Harga |
```

Washi membuat tabel dengan header itu dan satu baris kosong. Atau sisipkan tabel dengan <kbd>cmd-alt-t</kbd>. Lalu:

- <kbd>tab</kbd> dan <kbd>shift-tab</kbd> berpindah antarsel. <kbd>tab</kbd> di sel terakhir menambah baris.
- <kbd>cmd-alt-up</kbd> dan <kbd>cmd-alt-down</kbd> menyisipkan baris di atas atau di bawah.
- <kbd>cmd-alt-left</kbd> dan <kbd>cmd-alt-right</kbd> menyisipkan kolom di kiri atau di kanan.
- <kbd>cmd-alt-backspace</kbd> menghapus baris atau kolom.
- Pegangan di samping baris atau di atas kolom membuka menu: sisipkan, hapus, dan perataan kolom.
- <kbd>cmd-enter</kbd> keluar dari tabel ke baris setelahnya.

Sel yang disalin dari Excel, Numbers, atau Google Sheets ditempel sebagai tabel.

## Kode {#code}

Ketik tiga backtick dan nama bahasanya, lalu <kbd>enter</kbd>:

````markdown
```python
print("hello")
```
````

Atau tekan <kbd>cmd-alt-c</kbd>. Kode diwarnai sesuai bahasanya. Saat kursor berada di blok kode, tombol bahasa muncul di sudutnya. Nomor baris bisa diaktifkan di [Pengaturan](/docs/settings/#typing).

Untuk keluar dari blok kode, tekan <kbd>enter</kbd> di baris terakhirnya yang kosong, atau panah bawah di akhir catatan.

## Rumus {#math}

Rumus memakai sintaks LaTeX dan digambar dengan KaTeX:

```markdown
Sebaris: $E = mc^2$

$$
\int_0^1 x^2 \, dx = \frac{1}{3}
$$
```

<kbd>cmd-alt-b</kbd> menyisipkan blok matematika. Rumus kimia bisa ditulis dengan `\ce{…}`, misalnya `$\ce{H2O}$`.

## Diagram {#diagrams}

Blok kode Mermaid digambar sebagai diagram:

````markdown
```mermaid
graph LR
  Ide --> Draf --> Selesai
```
````

Flowchart, diagram urutan, diagram Gantt, diagram lingkaran, dan jenis Mermaid lainnya bisa dipakai.

## Tautan {#links}

- Pilih teks lalu tekan <kbd>cmd-k</kbd> untuk menambahkan tautan. Saat kursor berada di tautan, panel kecil menampilkan alamatnya; <kbd>cmd-k</kbd> membukanya untuk diedit.
- <kbd>cmd|ctrl</kbd>-klik tautan, atau letakkan kursor di dalamnya lalu tekan <kbd>cmd-enter</kbd>, untuk membukanya.
- Tautan ke catatan lain bersifat relatif terhadap catatan: `[Plan](notes/plan.md)`. `[Plan](notes/plan.md#step-2)` membuka catatan itu di judul tersebut. `[Ideas](ideas)` menemukan `ideas.md`.
- `[Up](#top)` melompat ke judul di catatan yang sama.
- Tautan ke file lain membukanya di app masing-masing.

### Tautan wiki {#wiki-links}

Tulis nama catatan di dalam kurung siku ganda untuk menautkannya dari mana saja di folder:

```markdown
Lihat [[Plan]], [[Plan#Step 2]] atau [[Plan|rencananya]].
```

Mengetik `[[` menampilkan daftar catatan di folder. Jika tidak ada catatan dengan nama itu, membuka tautannya akan membuat catatan baru. Saat diekspor, tautan wiki menjadi tautan biasa.

## Gambar {#pictures}

```markdown
![Kucing di atas keyboard](assets/cat.jpg)
```

- Letakkan gambar ke catatan: gambar disalin ke folder `assets` di samping catatan dan ditautkan.
- Atau pilih Format → Gambar… untuk memilih gambar: gambar disisipkan di posisi kursor dan disalin ke `assets` dengan cara yang sama.
- Klik gambar untuk mengatur ukurannya (Asli, atau 25 sampai 100% lebar kolom) dan deskripsinya.
- Gambar dari web bisa disimpan ke `assets` dengan **Simpan ke assets**, sehingga catatan tetap berfungsi saat offline.

## Catatan kaki dan daftar isi {#footnotes-and-contents}

```markdown
Washi menyimpan file biasa.[^1]

[^1]: Tepatnya, Markdown.
```

Baris berisi `[TOC]` menampilkan daftar isi yang dibuat dari judul-judul.

## HTML {#html}

HTML yang dipakai file README digambar seperti di GitHub: `<p align="center">`, `<img width="200">`, `<details>` dan `<summary>`, `<kbd>`, `<b>`, `<br>`, tautan, dan tabel. `<video>`, `<audio>`, dan `<iframe>` tampil sebagai kartu yang terbuka saat diklik. Klik blok HTML untuk mengedit sumbernya.

## Bantuan mengetik {#typing-help}

Masing-masing bisa dinonaktifkan di [Pengaturan](/docs/settings/#typing).

| Fitur | Contoh |
|---|---|
| Tutup kurung dan tanda kutip | `(` menambahkan `)`; `"` menambahkan tanda kutip penutup |
| Tanda baca cerdas | `--` menjadi —, `...` menjadi …, `"text"` menjadi “text” |
| Kode pendek emoji | `:smile:` menjadi 😄; mengetik `:sm` menampilkan daftar |
| Ejaan | kata yang salah eja diberi titik merah; klik kanan untuk saran |

Tanda baca cerdas tidak pernah mengubah teks di dalam kode.

## Menu klik kanan {#right-click-menu}

Klik kanan di mana saja pada halaman untuk perintah yang Anda perlukan saat menulis:

- pada kata yang salah eja, saran ejaan lebih dulu, lalu **Pelajari Ejaan** dan **Abaikan Ejaan**;
- Potong, Salin, Tempel, dan Tempel sebagai Teks Biasa;
- **Format**: tebal, miring, coret, sorot, kode sebaris, dan tautan;
- **Gaya Paragraf**: teks normal, judul 1 sampai 6, kutipan, dan daftar;
- **Sisipkan**: tabel, gambar, blok kode, blok matematika, dan garis horizontal;
- **Tabel**, di dalam tabel: tambahkan baris dan kolom, atau hapus baris atau kolom di posisi kursor.

Klik kanan tidak memindahkan kursor: perintah bekerja pada teks yang dipilih, atau menyisipkan di posisi kursor.

## Menempel {#pasting}

- Teks yang disalin dari Word, Google Docs, Pages, atau halaman web ditempel sebagai Markdown yang bersih.
- <kbd>cmd-shift-v</kbd> menempel sebagai teks biasa, tanpa format.
- Menyalin dari Washi memberikan teks terformat ke app lain.
