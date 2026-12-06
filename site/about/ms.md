---
title: Tentang Washi: editor Markdown percuma untuk semua peranti
description: Mengapa Washi wujud, apa janjinya, cara ia dibina dengan Rust di atas GPUI dan apa seterusnya. Percuma di lima platform, sumber terbuka, tanpa penjejakan.
nav: Tentang
h1: Tentang Washi
lead: Editor Markdown yang saya mahukan untuk diri sendiri, pada setiap peranti yang saya miliki, percuma dan tanpa perlu mendaftar apa-apa.
---

## Mengapa saya membuatnya {#why}

Bertahun-tahun saya menggunakan Typora dan secara umumnya berpuas hati. Kemudian saya bertanya kepada diri sendiri sama ada ia memberikan semua yang saya perlukan, dan jawapannya “tidak”, atas dua sebab.

- Saya mahukan editor yang sama pada telefon, dan Typora tiada app mudah alih.
- Satu lesen berfungsi pada tiga peranti. Menambah peranti baharu bermakna melepaskan salah satu daripadanya. Lagipun, mengapa editor teks perlu berbayar?

Sudah tentu ada editor lain. Obsidian memang bagus, tetapi penyegerakan dan penerbitannya ialah [perkhidmatan berbayar](/obsidian-alternative/). Nampaknya semua orang sudah menulis editor sendiri sekarang, tetapi yang pernah saya cuba sama ada berbayar atau kekurangan sesuatu yang saya gunakan setiap hari.

Jadi saya menulis Washi. Kini saya menulis dengannya setiap hari.

## Janji Washi {#promises}

- **Percuma, pada setiap platform.** Mac, Windows, Linux, iPhone dan iPad, serta Android. Tiada tempoh percubaan, tiada pelan berbayar, tiada kunci lesen. Ia tidak akan menjadi produk komersial.
- **Nota anda ialah fail biasa.** Setiap nota ialah fail `.md` dalam folder yang anda pilih. Mana-mana editor lain boleh membukanya, hari ini dan dua puluh tahun akan datang.
- **Tiada akaun, tiada penjejakan.** Tiada telemetri, tiada analitik, tiada iklan. App hanya menyambung ke rangkaian apabila anda memintanya: untuk menyegerak dengan Git, memaparkan gambar dari web yang dipautkan oleh nota, atau memuat turun Pandoc.
- **Tiada kemas kini automatik.** Versi baharu datang dari gedung aplikasi, Homebrew atau GitHub apabila anda memilih untuk memasangnya.
- **Sumber terbuka.** Kodnya ada di [GitHub](https://github.com/alexrett/washi). Jika anda tidak mempercayai binaan yang disediakan, bina sendiri.

## Apa yang boleh dilakukannya {#features}

- Markdown yang kelihatan seperti teks siap semasa anda menaip: jadual, senarai tugasan, kod dengan penyerlahan, nota kaki, pautan antara nota. Satu kekunci untuk bertukar kepada sumbernya.
- Formula dalam LaTeX, dan rajah Mermaid yang dilukis terus dalam nota.
- Eksport ke PDF, Word, HTML, EPUB dan LaTeX.
- Penyemak ejaan sistem anda sendiri, dalam bahasa anda sendiri.
- Slaid ringkas yang ditulis dalam Markdown, mengikut gaya [Marp](https://marp.app/).
- Pembantu yang menggunakan alat AI yang sudah anda miliki, seperti Claude Code, Codex, Gemini CLI atau Ollama, terus dalam app desktop. Washi tiada perkhidmatan AI sendiri.
- Sedikit sahaja gangguan: hampir semua perkara ada pintasan papan kekunci, ada mod fokus dan mod mesin taip, dan saiz teks berubah dengan satu tekanan kekunci.
- Skema warna cerah dan gelap, serta tema anda sendiri.
- Tiada apa-apa untuk disimpan secara manual. Mula menaip dan nota sudah disimpan dalam app sehingga anda memberinya tempat pada cakera, seperti cara Sublime Text.
- Tiga cara untuk memiliki nota anda pada beberapa peranti:
  - hantar nota melalui mana-mana app pada peranti anda;
  - simpan folder dalam iCloud Drive, Dropbox, OneDrive atau perkhidmatan penyegerakan folder lain;
  - segerak dengan Git. Git terbina dalam app telefon dan tablet. Pada komputer, Washi menggunakan Git yang anda sudah ada, dengan pembantu dalam app.
- Sedang diusahakan: susun atur untuk iPhone Duo yang boleh dilipat.

Semuanya diterangkan langkah demi langkah dalam [panduan pengguna](/docs/).

## Cara ia dibina {#how}

Washi ditulis dalam Rust dan melukis antara mukanya sendiri dengan [GPUI](https://www.gpui.rs/), rangka kerja di sebalik editor [Zed](https://zed.dev/). Tiada halaman web di dalamnya: ia dibuka dengan pantas dan kekal ringan.

Satu pangkalan kod digunakan untuk kelima-lima platform. GPUI berjalan pada Mac, Windows dan Linux; untuk iPhone, iPad dan Android, Washi membawa port GPUI sendiri. Antara muka diterjemahkan ke dalam 34 bahasa, begitu juga laman ini.

Baris pertama ditulis pada 29 November 2026, dan versi 1.0 dikeluarkan pada hari yang sama. Dalam minggu pertamanya, Washi sudah 14 kali dikeluarkan. Kebanyakan kod ditulis bersama pembantu pengekodan AI: setiap pembangun yang menghormati diri sendiri perlu menulis editor teks pada suatu masa, dan inilah editor saya.

Setiap keluaran dibina untuk kelima-lima platform pada mesin binaan percuma GitHub. Ini mengambil masa, jadi keluaran baharu akan muncul setiap dua hingga empat minggu.

## Apa seterusnya {#next}

- App yang lebih kecil: binaan masih membawa banyak maklumat nyahpepijat.
- Membuka fail besar dengan lebih pantas.
- Penambahbaikan pada setiap platform. Kebanyakan ujian saya dibuat pada Mac dan iPhone; Windows, Linux dan Android berfungsi, tetapi memerlukan lebih perhatian.
- Rasa penggunaan yang lebih baik secara keseluruhan, dalam perincian kecil.
- Lebih banyak ujian automatik pada setiap platform.

## Terima kasih {#thanks}

Washi tidak akan wujud tanpa pasukan dan komuniti Zed serta GPUI mereka. Ia juga berdiri di atas [Typst](https://typst.app/) untuk PDF dan slaid, RaTeX untuk formula, merman untuk Mermaid, cosmic-text untuk teks, syntect dan tree-sitter untuk penyerlahan kod, libgit2 untuk Git pada telefon, [Pandoc](https://pandoc.org/) untuk EPUB dan LaTeX, serta banyak lagi projek sumber terbuka.

## Sertai kami {#join}

Jika cara ini dekat di hati anda, selamat datang. Gunakan Washi, [laporkan masalah dan idea](https://github.com/alexrett/washi/issues), dan hantar perubahan di [GitHub](https://github.com/alexrett/washi). Menulis sepatutnya selesa, pada mana-mana peranti, dan percuma.
