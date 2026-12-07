---
title: Memulai Washi: instal, buka, tulis, simpan
description: Instal Washi di Mac, Windows, atau Linux, buka folder catatan Markdown, tulis catatan pertama, dan pelajari cara kerja penyimpanan, tab, dan Buka Cepat.
nav: Memulai
h1: Memulai
lead: Instal Washi, buka folder catatan, dan tulis catatan pertama Anda dalam beberapa menit.
---

## Instal {#install}

| Sistem | Caranya |
|---|---|
| macOS 13 atau lebih baru | Unduh DMG, atau jalankan `brew install --cask alexrett/tap/washi`. Lihat [Washi untuk Mac](/mac/). |
| Windows 10 atau lebih baru, 64-bit | Pasang dari [Microsoft Store](https://apps.microsoft.com/detail/9NPTHDZB5XG0), jalankan installer, atau `washi.exe` portabel. Lihat [Washi untuk Windows](/windows/). |
| Linux (Ubuntu 22.04, Debian 12, Fedora 36 atau lebih baru) | Instal paket `.deb` atau `.rpm`, atau ekstrak arsipnya. Lihat [Washi untuk Linux](/linux/). |
| iPhone dan iPad, iOS 17 atau lebih baru | [App Store](https://apps.apple.com/app/id6842877409). |
| Android 12 atau lebih baru | [Google Play](https://play.google.com/store/apps/details?id=dev.malikov.washi). |

Washi gratis di semua platform. Tanpa akun, tanpa iklan, dan tanpa pelacakan.

## Buka catatan Anda {#open-your-notes}

Washi bekerja dengan file yang sudah ada di disk Anda. Tidak ada pustaka, jadi tidak ada yang perlu diimpor.

- **Folder.** File → Buka Folder (<kbd>cmd-shift-o</kbd>) menampilkan folder di bar samping. Klik catatan untuk membukanya.
- **Satu file.** File → Buka (<kbd>cmd-o</kbd>), atau seret file ke jendela.
- **File atau folder terbaru.** File → Buka Terbaru.
- **Dari terminal di Mac.** `open -a Washi notes.md folder/` membuka file sebagai tab dan folder di bar samping.

Agar Washi membuka file `.md` saat diklik dua kali, klik **Jadikan default** di bar yang bertanya “Buka file Markdown dengan Washi secara default?”, atau gunakan Pengaturan → File → File Markdown. **Jangan sekarang** menyembunyikan bar itu selamanya; tombol di Pengaturan tetap ada.

## Menulis {#write}

Tekan <kbd>cmd-n</kbd> untuk tab baru dan mulailah mengetik. Markdown berubah menjadi format saat Anda mengetik:

```markdown
# Daftar belanja

- [ ] Roti
- [x] Susu **segar**
```

Di sini `# ` menjadi judul, `- [ ] ` menjadi kotak centang, dan `**segar**` menjadi teks tebal. File tetap menyimpan Markdown-nya, jadi editor lain mana pun bisa membacanya. Lihat [Menulis dalam Markdown](/docs/writing/) untuk semua yang bisa Anda ketik.

## Menyimpan {#save}

- <kbd>cmd-s</kbd> menyimpan. Saat pertama kali, Washi menanyakan nama dan folder.
- <kbd>cmd-shift-s</kbd> menyimpan salinan dengan nama lain.
- Bar status menampilkan **diedit** selama catatan memiliki perubahan yang belum disimpan, dan **disimpan** setelah tersimpan di disk.

Teks yang belum disimpan tidak akan hilang saat Anda keluar dari app. Tab yang belum disimpan tetap disimpan dan muncul kembali saat app dibuka lagi, bahkan setelah crash.

Saat menyimpan, Washi hanya menulis ulang bagian yang Anda ubah. Blok yang tidak Anda edit tetap persis seperti semula, byte demi byte, sehingga file yang ditulis di editor lain tetap mempertahankan gayanya.

Jika catatan berubah di disk sementara ada editan yang belum disimpan di Washi, sebuah bar menanyakan versi mana yang dipakai: **Muat dari Disk** atau **Pertahankan Versi Saya**.

## Mencari catatan {#find-a-note}

- **Buka Cepat** (<kbd>cmd-p</kbd>): ketik sebagian nama catatan lalu tekan <kbd>enter</kbd>.
- **Cari di Folder** (<kbd>cmd-shift-f</kbd>): mencari teks di semua catatan dalam folder di bar samping.
- **Cari di catatan** (<kbd>cmd-f</kbd>): menyorot setiap kecocokan saat Anda mengetik.

## Tab {#tabs}

- Setiap catatan terbuka di tabnya sendiri. <kbd>cmd-w</kbd> menutupnya.
- <kbd>ctrl-tab</kbd> dan <kbd>ctrl-shift-tab</kbd>, atau <kbd>cmd-shift-]</kbd> dan <kbd>cmd-shift-[</kbd>, berpindah antartab.
- Klik kanan tab, atau gunakan menu Jendela, untuk menutup tab lain, tab di kanan atau kiri, atau semua tab.

## Selanjutnya {#next}

- [Pintasan keyboard](/docs/shortcuts/)
- [Pengaturan](/docs/settings/)
- [Tanya jawab](/docs/faq/)
