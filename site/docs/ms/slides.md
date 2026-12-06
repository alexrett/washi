---
title: Buat slaid daripada Markdown dalam Washi
description: Mainkan mana-mana nota Washi sebagai tayangan slaid: pemisah slaid, susun atur, tema, gambar, lajur dan nota penyampai dalam sintaks Marp, dan eksport ke PDF.
nav: Slaid
h1: Slaid
lead: Mana-mana nota boleh dimainkan sebagai tayangan slaid. Tulis dalam Markdown, tekan satu kekunci dan mulakan pembentangan.
---

## Mainkan nota sebagai slaid {#play-a-note-as-slides}

Paparan → Main Tayangan Slaid (<kbd>cmd-alt-p</kbd>). Semasa tayangan:

| Kekunci | Tindakan |
|---|---|
| <kbd>right</kbd> atau <kbd>space</kbd> | Slaid seterusnya |
| <kbd>left</kbd> | Slaid sebelumnya |
| <kbd>n</kbd> | Tunjukkan atau sembunyikan nota penyampai |
| <kbd>escape</kbd> | Tamatkan tayangan |

Fail → Eksport → Slaid (PDF)… menyimpan pembentangan sebagai PDF, satu slaid setiap halaman.

## Di mana slaid bermula {#where-slides-start}

- `---` pada barisnya sendiri memulakan slaid baharu.
- Nota tanpa sebarang `---` mendapat satu slaid bagi setiap tajuk `#` dan `##`, jadi nota biasa boleh dimainkan sebagai slaid seadanya.
- Teks yang tidak muat pada slaid dikecilkan.

```markdown
# Semakan Q4

Jualan dan rancangan

---

## Apa yang berjalan lancar

- Dua pasaran baharu
- Churn turun kepada 2%
```

## Mulakan daripada templat {#start-from-a-template}

- Fail → **Pembentangan Baharu** membuka pembentangan yang memaparkan setiap susun atur. Tukar teksnya dan simpan apa yang anda perlukan.
- Format → **Slaid** menyisipkan satu susun atur di kursor: Slaid Tajuk, Titik Peluru, Dua Lajur, Gambar di Kiri, Gambar di Kanan, Pemisah Bahagian atau Nota Penyampai.
- Tindakan **Jadi Slaid** [pembantu](/docs/assistant/) menukar nota atau pilihan teks menjadi pembentangan.

## Arahan {#directives}

Slaid menggunakan sintaks [Marp](https://marp.app). Seting untuk seluruh pembentangan diletakkan dalam front matter di bahagian atas nota:

```markdown
---
theme: gaia
paginate: true
footer: Semakan Q4
---
```

| Arahan | Nilai | Fungsinya |
|---|---|---|
| `theme` | `default`, `gaia`, `uncover` | Rupa pembentangan |
| `paginate` | `true`, `false` | Nombor slaid |
| `size` | `16:9`, `4:3` | Bentuk slaid |
| `header`, `footer` | sebarang teks | Teks pada setiap slaid |
| `headingDivider` | `1` hingga `6` | Mulakan slaid pada setiap tajuk peringkat ini atau lebih tinggi |
| `backgroundColor`, `color` | warna CSS | Warna slaid dan teks |
| `class` | `lead`, `invert`, `columns` | Susun atur untuk slaid |

## Susun atur {#layouts}

Kelas mengubah susun atur satu slaid. Letakkannya dalam ulasan HTML pada slaid itu:

```markdown
<!-- _class: lead -->
# Terima kasih!
```

- `lead` meletakkan kandungan slaid di tengah: sesuai untuk tajuk dan pemisah bahagian.
- `invert` menukar cerah dan gelap.
- `columns` meletakkan setiap subtajuk atau blok dalam lajurnya sendiri.

`<!-- _class: … -->` dengan garis bawah hanya terpakai pada slaid ini. `<!-- class: … -->` tanpanya terpakai pada slaid ini dan setiap slaid selepasnya.

## Gambar {#pictures}

| Anda tulis | Hasilnya |
|---|---|
| `![bg](photo.jpg)` | Gambar memenuhi slaid di belakang teks |
| `![bg contain](photo.jpg)` | Seluruh gambar muat pada slaid |
| `![bg left:40%](photo.jpg)` | Gambar memenuhi 40% sebelah kiri, teks berada di kanan |
| `![bg right](photo.jpg)` | Gambar pada separuh kanan |
| `![bg vertical](a.jpg)` | Beberapa latar belakang disusun dari atas ke bawah, bukan sebelah-menyebelah |
| `![w:300](chart.png)` | Gambar selebar 300 piksel |

## Nota penyampai {#speaker-notes}

Ulasan HTML lain ialah nota penyampai. Ia tidak dipaparkan pada slaid; tekan <kbd>n</kbd> semasa tayangan untuk membacanya.

```markdown
## Harga

- Percuma pada setiap platform

<!-- Ingatkan mereka bahawa ia sumber terbuka. -->
```

## Lalai untuk setiap pembentangan {#defaults-for-every-deck}

Seting → Slaid menetapkan tema, slaid gelap, saiz, fon, nombor slaid, pengepala dan pengaki untuk pembentangan yang tidak menetapkannya sendiri. `{title}` dalam pengepala atau pengaki digantikan dengan nama nota. Lihat [Seting](/docs/settings/#slides).
