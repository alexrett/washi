---
title: Tentang Washi: editor Markdown gratis untuk semua perangkat
description: Mengapa Washi ada, apa janjinya, bagaimana dibuat dengan Rust di atas GPUI, dan apa berikutnya. Gratis di lima platform, sumber terbuka, tanpa pelacakan.
nav: Tentang
h1: Tentang Washi
lead: Editor Markdown yang saya inginkan untuk diri sendiri, di semua perangkat yang saya punya, gratis dan tanpa perlu mendaftar apa pun.
---

## Mengapa saya membuatnya {#why}

Bertahun-tahun saya memakai Typora dan umumnya cukup puas. Lalu saya bertanya pada diri sendiri apakah Typora memberi semua yang saya butuhkan, dan jawabannya “tidak”, karena dua hal.

- Saya ingin editor yang sama di ponsel, dan Typora tidak punya app seluler.
- Satu lisensi berlaku untuk tiga perangkat. Menambah perangkat baru berarti harus melepas salah satunya. Lagi pula, kenapa editor teks harus berbayar?

Tentu ada editor lain. Obsidian bagus, tetapi sinkronisasi dan publikasinya adalah [layanan berbayar](/obsidian-alternative/). Sepertinya sekarang semua orang sudah menulis editornya sendiri, tetapi yang pernah saya coba kalau tidak berbayar, ya kurang sesuatu yang saya pakai setiap hari.

Jadi saya menulis Washi. Sekarang saya menulis dengannya setiap hari.

## Janji Washi {#promises}

- **Gratis, di semua platform.** Mac, Windows, Linux, iPhone dan iPad, serta Android. Tanpa masa uji coba, tanpa paket berbayar, tanpa kunci lisensi. Washi tidak akan menjadi produk komersial.
- **Catatan Anda adalah file biasa.** Setiap catatan adalah file `.md` di folder pilihan Anda. Editor lain mana pun bisa membukanya, hari ini maupun dua puluh tahun lagi.
- **Tanpa akun, tanpa pelacakan.** Tanpa telemetri, tanpa analitik, tanpa iklan. App hanya terhubung ke jaringan saat Anda memintanya: untuk sinkronisasi dengan Git, menampilkan gambar dari web yang ditautkan catatan, atau mengunduh Pandoc.
- **Tanpa pembaruan otomatis.** Versi baru datang dari toko aplikasi, Homebrew, atau GitHub saat Anda memilih untuk memasangnya.
- **Sumber terbuka.** Kodenya ada di [GitHub](https://github.com/alexrett/washi). Jika Anda tidak percaya pada build yang tersedia, build sendiri saja.

## Apa yang bisa dilakukan {#features}

- Markdown yang tampak seperti teks jadi selagi Anda mengetik: tabel, daftar tugas, kode dengan penyorotan, catatan kaki, tautan antarcatatan. Satu tombol untuk beralih ke sumbernya.
- Rumus dalam LaTeX, dan diagram Mermaid yang digambar langsung di catatan.
- Ekspor ke PDF, Word, HTML, EPUB, dan LaTeX.
- Pemeriksa ejaan bawaan sistem Anda, dalam bahasa Anda sendiri.
- Slide sederhana yang ditulis dalam Markdown, dengan gaya [Marp](https://marp.app/).
- Asisten yang memakai alat AI yang sudah Anda punya, seperti Claude Code, Codex, Gemini CLI, atau Ollama, langsung di dalam app desktop. Washi tidak punya layanan AI sendiri.
- Sedikit hal yang mengganggu: hampir semuanya punya pintasan keyboard, ada mode fokus dan mode mesin tik, dan ukuran teks bisa diubah dengan satu tombol.
- Skema warna terang dan gelap, serta tema buatan Anda sendiri.
- Tidak perlu menyimpan secara manual. Mulai mengetik, dan catatan sudah tersimpan di app sampai Anda memberinya tempat di disk, seperti cara Sublime Text.
- Tiga cara memiliki catatan di beberapa perangkat:
  - kirim catatan lewat app apa pun di perangkat Anda;
  - simpan folder di iCloud Drive, Dropbox, OneDrive, atau layanan sinkronisasi folder lainnya;
  - sinkronkan dengan Git. Git sudah ada di dalam app ponsel dan tablet. Di komputer, Washi memakai Git yang sudah Anda pasang, dengan bantuan di dalam app.
- Sedang dikerjakan: tata letak untuk iPhone Duo yang bisa dilipat.

Semuanya dijelaskan langkah demi langkah di [panduan pengguna](/docs/).

## Bagaimana dibuatnya {#how}

Washi ditulis dengan Rust dan menggambar antarmukanya sendiri dengan [GPUI](https://www.gpui.rs/), framework di balik editor [Zed](https://zed.dev/). Tidak ada halaman web di dalamnya: Washi cepat terbuka dan tetap ringan.

Satu basis kode melayani kelima platform. GPUI berjalan di Mac, Windows, dan Linux; untuk iPhone, iPad, dan Android, Washi membawa port GPUI-nya sendiri. Antarmukanya diterjemahkan ke 34 bahasa, begitu juga situs ini.

Baris pertama ditulis pada 29 November 2026, dan versi 1.0 dirilis pada hari yang sama. Pada minggu pertamanya, Washi sudah 14 kali rilis. Sebagian besar kodenya ditulis bersama asisten pemrograman AI: setiap pengembang yang punya harga diri suatu saat harus menulis editor teks, dan inilah milik saya.

Setiap rilis di-build untuk kelima platform di mesin build gratis GitHub. Itu butuh waktu, jadi rilis akan keluar setiap dua sampai empat minggu.

## Apa berikutnya {#next}

- App yang lebih kecil: build-nya masih membawa banyak informasi debug.
- Membuka file besar lebih cepat.
- Penyempurnaan di setiap platform. Sebagian besar pengujian saya lakukan di Mac dan iPhone; Windows, Linux, dan Android berjalan, tetapi masih butuh perhatian lebih.
- Rasa pakai yang lebih baik secara keseluruhan, dalam detail-detail kecil.
- Lebih banyak pengujian otomatis di setiap platform.

## Terima kasih {#thanks}

Washi tidak akan ada tanpa tim dan komunitas Zed serta GPUI mereka. Washi juga berdiri di atas [Typst](https://typst.app/) untuk PDF dan slide, RaTeX untuk rumus, merman untuk Mermaid, cosmic-text untuk teks, syntect dan tree-sitter untuk penyorotan kode, libgit2 untuk Git di ponsel, [Pandoc](https://pandoc.org/) untuk EPUB dan LaTeX, serta banyak proyek sumber terbuka lainnya.

## Ikut bergabung {#join}

Jika cara seperti ini dekat dengan Anda, selamat datang. Pakai Washi, [laporkan masalah dan ide](https://github.com/alexrett/washi/issues), dan kirim perubahan di [GitHub](https://github.com/alexrett/washi). Menulis seharusnya nyaman, di perangkat apa pun, dan gratis.
