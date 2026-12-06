---
title: Membuat slide dari Markdown di Washi
description: Putar catatan Washi apa pun sebagai tayangan slide: pemisah slide, tata letak, tema, gambar, kolom, dan catatan pembicara dalam sintaks Marp, serta ekspor PDF.
nav: Slide
h1: Slide
lead: Catatan apa pun bisa diputar sebagai tayangan slide. Tulis dalam Markdown, tekan satu tombol, dan mulailah presentasi.
---

## Memutar catatan sebagai slide {#play-a-note-as-slides}

Tampilan → Putar Tayangan Slide (<kbd>cmd-alt-p</kbd>). Selama tayangan:

| Tombol | Tindakan |
|---|---|
| <kbd>right</kbd> atau <kbd>space</kbd> | Slide berikutnya |
| <kbd>left</kbd> | Slide sebelumnya |
| <kbd>n</kbd> | Tampilkan atau sembunyikan catatan pembicara |
| <kbd>escape</kbd> | Akhiri tayangan |

File → Ekspor → Slide (PDF)… menyimpan presentasi sebagai PDF, satu slide per halaman.

## Di mana slide dimulai {#where-slides-start}

- `---` di barisnya sendiri memulai slide baru.
- Catatan tanpa `---` sama sekali mendapat satu slide untuk setiap judul `#` dan `##`, jadi catatan biasa bisa langsung diputar sebagai slide.
- Teks yang tidak muat di slide diperkecil.

```markdown
# Tinjauan Q4

Penjualan dan rencana

---

## Yang berjalan baik

- Dua pasar baru
- Churn turun menjadi 2%
```

## Mulai dari templat {#start-from-a-template}

- File → **Presentasi Baru** membuka presentasi yang menampilkan semua tata letak. Ubah teksnya dan simpan yang Anda perlukan.
- Format → **Slide** menyisipkan satu tata letak di posisi kursor: Slide Judul, Poin-poin, Dua Kolom, Gambar di Kiri, Gambar di Kanan, Pemisah Bagian, atau Catatan Pembicara.
- Tindakan **Jadi Slide** dari [asisten](/docs/assistant/) mengubah catatan atau teks yang dipilih menjadi presentasi.

## Direktif {#directives}

Slide memakai sintaks [Marp](https://marp.app). Pengaturan untuk seluruh presentasi ditulis di front matter di bagian atas catatan:

```markdown
---
theme: gaia
paginate: true
footer: Tinjauan Q4
---
```

| Direktif | Nilai | Fungsinya |
|---|---|---|
| `theme` | `default`, `gaia`, `uncover` | Tampilan presentasi |
| `paginate` | `true`, `false` | Nomor slide |
| `size` | `16:9`, `4:3` | Bentuk slide |
| `header`, `footer` | teks apa pun | Teks di setiap slide |
| `headingDivider` | `1` sampai `6` | Memulai slide di setiap judul pada tingkat ini atau lebih tinggi |
| `backgroundColor`, `color` | warna CSS | Warna slide dan teks |
| `class` | `lead`, `invert`, `columns` | Tata letak untuk slide |

## Tata letak {#layouts}

Kelas mengubah tata letak satu slide. Tulis dalam komentar HTML di slide tersebut:

```markdown
<!-- _class: lead -->
# Terima kasih!
```

- `lead` menengahkan isi slide: cocok untuk judul dan pemisah bagian.
- `invert` menukar terang dan gelap.
- `columns` menempatkan setiap subjudul atau blok di kolomnya sendiri.

`<!-- _class: … -->` dengan garis bawah hanya berlaku untuk slide ini. `<!-- class: … -->` tanpa garis bawah berlaku untuk slide ini dan setiap slide sesudahnya.

## Gambar {#pictures}

| Yang Anda tulis | Hasilnya |
|---|---|
| `![bg](photo.jpg)` | Gambar memenuhi slide di belakang teks |
| `![bg contain](photo.jpg)` | Seluruh gambar muat di slide |
| `![bg left:40%](photo.jpg)` | Gambar memenuhi 40% bagian kiri, teks berada di kanan |
| `![bg right](photo.jpg)` | Gambar di separuh kanan |
| `![bg vertical](a.jpg)` | Beberapa latar ditumpuk dari atas ke bawah, bukan berdampingan |
| `![w:300](chart.png)` | Gambar selebar 300 piksel |

## Catatan pembicara {#speaker-notes}

Komentar HTML lainnya adalah catatan pembicara. Catatan ini tidak tampil di slide; tekan <kbd>n</kbd> selama tayangan untuk membacanya.

```markdown
## Harga

- Gratis di semua platform

<!-- Ingatkan bahwa ini open source. -->
```

## Default untuk setiap presentasi {#defaults-for-every-deck}

Pengaturan → Slide menentukan tema, slide gelap, ukuran, font, nomor slide, header, dan footer untuk presentasi yang tidak mengaturnya sendiri. `{title}` di header atau footer diganti dengan nama catatan. Lihat [Pengaturan](/docs/settings/#slides).
