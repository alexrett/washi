---
title: Paparan Washi: mod sumber, fokus, mesin taip dan tema
description: Cara mod sumber, mod fokus, mod mesin taip, bar sisi, zum dan bar status berfungsi dalam Washi, dan cara membuat tema warna tersuai.
nav: Paparan dan tema
h1: Paparan dan tema
lead: Cara-cara melihat nota: berformat atau mentah, dengan segala-galanya di sekelilingnya atau tiada apa-apa, cerah atau gelap.
---

## Tetingkap {#the-window}

- **Tab** di bahagian atas: satu bagi setiap nota yang dibuka.
- **Bar sisi** di sebelah kiri, dengan tiga tab: **Fail** (<kbd>cmd-shift-1</kbd>), **Rangka** (<kbd>cmd-shift-2</kbd>) dan **Cari** (<kbd>cmd-shift-f</kbd>). <kbd>cmd-\</kbd> menunjukkan atau menyembunyikannya. Seret tepinya untuk mengubah lebarnya.
- **Nota** di tengah, dalam lajur selebar seting [Lebar Lajur](/docs/settings/#text).
- **Bar status** di bahagian bawah: sama ada nota sudah disimpan, bilangan perkataan, aksara, ayat dan masa membacanya, serta butang untuk mod sumber, mod mesin taip, tema dan pembantu.
- **Pembantu** di sebelah kanan, apabila ia dibuka (<kbd>cmd-shift-a</kbd>).

## Mod sumber {#source-mode}

<kbd>cmd-/</kbd> memaparkan nota sebagai Markdown mentah, dengan setiap `#`, `*` dan `|` kelihatan. Tekan sekali lagi untuk kembali ke paparan berformat. Bar status memaparkan **sumber** selagi mod ini aktif.

Mod sumber adalah bagi setiap tab: nota lain kekal berformat. Pintasan pemformatan dan menu Format hanya berfungsi dalam paparan berformat.

Fail yang bukan Markdown, seperti HTML, JSON atau kod sumber, sentiasa dibuka dalam mod sumber. Washi tidak pernah menulis semula fail itu sebagai Markdown.

## Mod mesin taip {#typewriter-mode}

<kbd>f9</kbd> menghidupkan dan mematikan mod mesin taip. Ia juga ada dalam Paparan → Mod Mesin Taip, dan pada butang dalam bar status.

Dalam mod mesin taip:

- baris tempat anda menaip kekal di tengah tetingkap, seperti pada mesin taip;
- tab, bar sisi, bar status dan pembantu disembunyikan, jadi hanya teks yang tinggal.

> **Untuk mendapatkan semuanya semula, tekan F9 sekali lagi.** Pada Mac, Paparan → Mod Mesin Taip dalam bar menu juga boleh digunakan. Pada Windows dan Linux, menu turut tersembunyi bersama tab, jadi F9 ialah jalan keluarnya.

## Mod fokus {#focus-mode}

<kbd>f8</kbd> memalapkan setiap perenggan kecuali perenggan yang sedang anda tulis. Tekan sekali lagi untuk mengembalikan yang lain. Ia juga ada dalam Paparan → Mod Fokus.

Mod fokus dan mod mesin taip boleh digunakan bersama: hidupkan kedua-duanya untuk halaman dengan satu perenggan terang di tengah dan tiada apa-apa lagi.

## Zum {#zoom}

| Tindakan | Pintasan |
|---|---|
| Zum Masuk | <kbd>cmd-=</kbd> |
| Zum Keluar | <kbd>cmd--</kbd> |
| Saiz Sebenar | <kbd>cmd-0</kbd> |

Zum hanya mengubah nota: tab dan bar sisi kekal pada saiz yang sama. Untuk perubahan kekal, tetapkan [Saiz Teks](/docs/settings/#text).

## Cerah dan gelap {#light-and-dark}

<kbd>cmd-shift-l</kbd>, atau butang matahari dan bulan dalam bar status, bertukar antara tema cerah dan gelap. Untuk mengikut sistem, atau sentiasa menggunakan satu tema, pilih dalam Seting → Tema.

## Tema tersuai {#custom-themes}

Tema ialah fail JSON dalam folder `themes` di dalam [folder data](/docs/settings/#data-folder). Washi membaca folder itu semasa ia berjalan: simpan fail di situ dan temanya muncul dalam Seting → Tema.

Mulakan daripada contoh dalam kod sumber, [`assets/themes/washi.json`](https://github.com/alexrett/washi/blob/main/assets/themes/washi.json). Satu fail mengandungi satu set tema:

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

- `mode` ialah `light` atau `dark`.
- `colors` menerima warna hex; warna lapan digit seperti `#C2410C33` adalah separa lut sinar.
- Warna yang tidak anda nyatakan menggunakan warna lalai bagi mod itu.
- Fail contoh menyenaraikan setiap nama warna, dari `title_bar.background` hingga `primary.background`.

## Ejaan {#spelling}

Perkataan salah eja diberi titik merah. Klik kanan pada perkataan itu untuk cadangan, **Pelajari Ejaan** atau **Abaikan Ejaan**. Untuk mematikannya, gunakan Seting → [Semak ejaan](/docs/settings/#typing).
