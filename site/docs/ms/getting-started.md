---
title: Bermula dengan Washi: pasang, buka, tulis, simpan
description: Pasang Washi pada Mac, Windows atau Linux, buka folder nota Markdown, tulis nota pertama anda, dan ketahui cara simpan, tab dan Buka Pantas berfungsi.
nav: Bermula
h1: Bermula
lead: Pasang Washi, buka folder nota, dan tulis nota pertama anda dalam beberapa minit.
---

## Pasang {#install}

| Sistem | Caranya |
|---|---|
| macOS 13 atau lebih baharu | Muat turun DMG, atau jalankan `brew install --cask alexrett/tap/washi`. Lihat [Washi untuk Mac](/mac/). |
| Windows 10 atau lebih baharu, 64-bit | Pasang dari [Microsoft Store](https://apps.microsoft.com/detail/9NPTHDZB5XG0), jalankan pemasang, atau `washi.exe` mudah alih. Lihat [Washi untuk Windows](/windows/). |
| Linux (Ubuntu 22.04, Debian 12, Fedora 36 atau lebih baharu) | Pasang pakej `.deb` atau `.rpm`, atau nyahmampatkan arkibnya. Lihat [Washi untuk Linux](/linux/). |
| iPhone dan iPad, iOS 17 atau lebih baharu | [App Store](https://apps.apple.com/app/id6842877409). |
| Android 12 atau lebih baharu | [Google Play](https://play.google.com/store/apps/details?id=dev.malikov.washi). |

Washi percuma pada setiap platform. Tiada akaun, tiada iklan dan tiada penjejakan.

## Buka nota anda {#open-your-notes}

Washi berfungsi dengan fail yang sudah ada pada cakera anda. Tiada pustaka untuk diimport.

- **Folder.** Fail → Buka Folder (<kbd>cmd-shift-o</kbd>) memaparkan folder dalam bar sisi. Klik nota untuk membukanya.
- **Satu fail.** Fail → Buka (<kbd>cmd-o</kbd>), atau seret fail ke tetingkap.
- **Fail atau folder terkini.** Fail → Buka Terkini.
- **Dari terminal pada Mac.** `open -a Washi notes.md folder/` membuka fail sebagai tab dan folder dalam bar sisi.

Supaya Washi membuka fail `.md` apabila diklik dua kali, klik **Jadikan lalai** pada bar yang bertanya “Buka fail Markdown dengan Washi secara lalai?”, atau gunakan Seting → Fail → Fail Markdown. **Bukan sekarang** menyembunyikan bar itu untuk selamanya; butang dalam Seting kekal.

## Menulis {#write}

Tekan <kbd>cmd-n</kbd> untuk tab baharu dan mula menaip. Markdown bertukar menjadi format semasa anda menaip:

```markdown
# Senarai beli-belah

- [ ] Roti
- [x] Susu **segar**
```

Di sini `# ` menjadi tajuk, `- [ ] ` menjadi kotak semak dan `**segar**` menjadi teks tebal. Fail itu mengekalkan Markdown, jadi mana-mana editor lain boleh membacanya. Lihat [Menulis dalam Markdown](/docs/writing/) untuk semua yang boleh anda taip.

## Menyimpan {#save}

- <kbd>cmd-s</kbd> menyimpan. Kali pertama, Washi meminta nama dan folder.
- <kbd>cmd-shift-s</kbd> menyimpan salinan dengan nama lain.
- Bar status memaparkan **diedit** selagi nota mempunyai perubahan yang belum disimpan, dan **disimpan** apabila ia sudah berada pada cakera.

Teks yang belum disimpan tidak akan hilang apabila anda keluar. Tab yang belum disimpan dikekalkan dan kembali pada pelancaran seterusnya, walaupun selepas ranap.

Apabila anda menyimpan, Washi hanya menulis semula bahagian yang anda ubah. Blok yang tidak anda sunting kekal sama seperti asal, bait demi bait, jadi fail yang ditulis dalam editor lain mengekalkan gayanya.

Jika nota berubah pada cakera sedangkan ia mempunyai suntingan yang belum disimpan dalam Washi, satu bar bertanya versi mana yang hendak disimpan: **Muatkan daripada Cakera** atau **Kekalkan Versi Saya**.

## Mencari nota {#find-a-note}

- **Buka Pantas** (<kbd>cmd-p</kbd>): taip sebahagian nama nota dan tekan <kbd>enter</kbd>.
- **Cari dalam Folder** (<kbd>cmd-shift-f</kbd>): mencari teks dalam setiap nota dalam folder di bar sisi.
- **Cari dalam nota** (<kbd>cmd-f</kbd>): menyerlahkan setiap padanan semasa anda menaip.

## Tab {#tabs}

- Setiap nota dibuka dalam tabnya sendiri. <kbd>cmd-w</kbd> menutupnya.
- <kbd>ctrl-tab</kbd> dan <kbd>ctrl-shift-tab</kbd>, atau <kbd>cmd-shift-]</kbd> dan <kbd>cmd-shift-[</kbd>, beralih antara tab.
- Klik kanan pada tab, atau gunakan menu Tetingkap, untuk menutup tab lain, tab di kanan atau kiri, atau semua tab.

## Seterusnya {#next}

- [Pintasan papan kekunci](/docs/shortcuts/)
- [Seting](/docs/settings/)
- [Soal jawab](/docs/faq/)
