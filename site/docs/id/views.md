---
title: Tampilan Washi: mode sumber, fokus, mesin tik, dan tema
description: Cara kerja mode sumber, mode fokus, mode mesin tik, bar samping, zoom, dan bar status di Washi, serta cara membuat tema warna khusus.
nav: Tampilan dan tema
h1: Tampilan dan tema
lead: Berbagai cara melihat catatan: terformat atau mentah, dengan semua elemen di sekitarnya atau tanpa apa pun, terang atau gelap.
---

## Jendela {#the-window}

- **Tab** di bagian atas: satu untuk setiap catatan yang terbuka.
- **Bar samping** di kiri, dengan tiga tab: **File** (<kbd>cmd-shift-1</kbd>), **Kerangka** (<kbd>cmd-shift-2</kbd>), dan **Cari** (<kbd>cmd-shift-f</kbd>). <kbd>cmd-\</kbd> menampilkan atau menyembunyikannya. Seret tepinya untuk mengubah lebarnya.
- **Catatan** di tengah, dalam kolom selebar pengaturan [Lebar Kolom](/docs/settings/#text).
- **Bar status** di bawah: apakah catatan sudah disimpan, jumlah kata, karakter, kalimat, dan waktu bacanya, serta tombol untuk mode sumber, mode mesin tik, tema, dan asisten.
- **Asisten** di kanan, saat sedang terbuka (<kbd>cmd-shift-a</kbd>).

## Mode sumber {#source-mode}

<kbd>cmd-/</kbd> menampilkan catatan sebagai Markdown mentah, dengan setiap `#`, `*`, dan `|` terlihat. Tekan lagi untuk kembali ke tampilan terformat. Bar status menampilkan **sumber** selama mode ini aktif.

Mode sumber berlaku per tab: catatan lain tetap terformat. Pintasan format dan menu Format hanya berfungsi di tampilan terformat.

File yang bukan Markdown, seperti HTML, JSON, atau kode sumber, selalu dibuka dalam mode sumber. Washi tidak pernah menulis ulang file itu sebagai Markdown.

## Mode mesin tik {#typewriter-mode}

<kbd>f9</kbd> mengaktifkan dan menonaktifkan mode mesin tik. Mode ini juga ada di Tampilan → Mode Mesin Tik, dan sebagai tombol di bar status.

Dalam mode mesin tik:

- baris tempat Anda mengetik tetap berada di tengah jendela, seperti pada mesin tik;
- tab, bar samping, bar status, dan asisten disembunyikan, sehingga hanya teks yang tersisa.

> **Untuk memunculkan semuanya kembali, tekan F9 lagi.** Di Mac, Tampilan → Mode Mesin Tik di bar menu juga bisa dipakai. Di Windows dan Linux, menu ikut tersembunyi bersama tab, jadi F9 adalah jalan keluarnya.

## Mode fokus {#focus-mode}

<kbd>f8</kbd> meredupkan semua paragraf kecuali yang sedang Anda tulis. Tekan lagi untuk memunculkan sisanya kembali. Mode ini juga ada di Tampilan → Mode Fokus.

Mode fokus dan mode mesin tik bisa dipakai bersamaan: aktifkan keduanya untuk halaman dengan satu paragraf terang di tengah dan tidak ada yang lain.

## Zoom {#zoom}

| Tindakan | Pintasan |
|---|---|
| Perbesar | <kbd>cmd-=</kbd> |
| Perkecil | <kbd>cmd--</kbd> |
| Ukuran Sebenarnya | <kbd>cmd-0</kbd> |

Zoom hanya mengubah catatan: tab dan bar samping tetap berukuran sama. Untuk perubahan permanen, atur [Ukuran Teks](/docs/settings/#text).

## Terang dan gelap {#light-and-dark}

<kbd>cmd-shift-l</kbd>, atau tombol matahari dan bulan di bar status, beralih antara tema terang dan gelap. Untuk mengikuti sistem, atau selalu memakai salah satunya, pilih di Pengaturan → Tema.

## Tema khusus {#custom-themes}

Tema adalah file JSON di folder `themes` di dalam [folder data](/docs/settings/#data-folder). Washi membaca folder ini selama berjalan: simpan file di sana dan temanya muncul di Pengaturan → Tema.

Mulailah dari contoh di kode sumber, [`assets/themes/washi.json`](https://github.com/alexrett/washi/blob/main/assets/themes/washi.json). Satu file berisi sekumpulan tema:

```json
{
  "name": "Paper",
  "author": "You",
  "themes": [
    {
      "name": "Paper Light",
      "mode": "light",
      "colors": {
        "background": "#FBF8F1",
        "foreground": "#2B2A27",
        "caret": "#C2410C",
        "selection.background": "#C2410C33",
        "link.foreground": "#C2410C",
        "border": "#E7E1D4",
        "sidebar.background": "#F3EEE3"
      }
    }
  ]
}
```

- `mode` bernilai `light` atau `dark`.
- `colors` menerima warna hex; warna delapan digit seperti `#C2410C33` bersifat semi-transparan.
- Warna yang tidak Anda isi memakai warna default untuk mode tersebut.
- File contoh mencantumkan semua nama warna, dari `title_bar.background` sampai `primary.background`.

## Ejaan {#spelling}

Kata yang salah eja diberi titik merah. Klik kanan kata itu untuk melihat saran, **Pelajari Ejaan**, atau **Abaikan Ejaan**. Untuk menonaktifkannya, gunakan Pengaturan → [Periksa ejaan](/docs/settings/#typing).
