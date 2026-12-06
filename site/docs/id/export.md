---
title: Ekspor Markdown ke PDF, Word, HTML, dan EPUB di Washi
description: Cara mengekspor catatan Washi ke PDF, Word, HTML, slide, EPUB, LaTeX, OpenDocument, atau RTF, mencetak, membagikan, dan menyalin teks terformat ke app lain.
nav: Ekspor, cetak, bagikan
h1: Ekspor, cetak, dan bagikan
lead: Ubah catatan menjadi PDF, dokumen Word, halaman web, atau e-book, lengkap dengan gambar, rumus, dan diagramnya.
---

## Ekspor {#export}

File → Ekspor, lalu pilih format. Washi menanyakan di mana file akan disimpan.

| Format | Item menu | Keterangan |
|---|---|---|
| PDF | PDF… (<kbd>cmd-shift-e</kbd>) | Disusun seperti catatannya, dengan pemisah halaman. |
| Word | Word (.docx)… | Bisa dibuka di Word, Pages, Google Docs, dan LibreOffice. |
| HTML | HTML… | Satu halaman web yang bisa dibuka di browser apa pun atau dipasang di situs. |
| Slide | Slide (PDF)… | Catatan sebagai tayangan slide, satu slide per halaman. Lihat [Slide](/docs/slides/). |
| EPUB | EPUB (Pandoc)… | E-book untuk Apple Books, Kobo, dan pembaca lainnya. |
| LaTeX | LaTeX (Pandoc)… | File `.tex` untuk LaTeX. |
| OpenDocument | OpenDocument (Pandoc)… | File `.odt` untuk LibreOffice. |
| RTF | RTF (Pandoc)… | Teks kaya untuk pengolah kata lama. |

Setiap ekspor menyertakan gambar, rumus, diagram Mermaid, tabel, catatan kaki, dan daftar isi `[TOC]`. Tautan wiki menjadi tautan biasa.

## Pandoc {#pandoc}

EPUB, LaTeX, OpenDocument, dan RTF dibuat oleh [Pandoc](https://pandoc.org), sebuah pengonversi gratis. Saat pertama kali Anda memilih salah satunya, Washi menawarkan untuk mengunduh Pandoc, sekitar 40 MB, dan menyimpannya untuk nanti. Anda juga bisa mengunduhnya lebih awal di Pengaturan → File → Pandoc.

PDF, Word, HTML, dan slide tidak memerlukan Pandoc.

## Cetak {#print}

File → Cetak menyusun catatan sama seperti ekspor PDF.

- **macOS** menampilkan dialog cetak biasa, tempat Anda juga bisa menyimpan sebagai PDF.
- **Windows dan Linux** membuka PDF di penampil PDF sistem; cetak dari sana.

## Bagikan {#share}

Di Mac, File → Bagikan mengirim catatan lewat menu berbagi sistem: Mail, Pesan, AirDrop, Catatan, dan app lainnya.

## Salin dan tempel {#copy-and-paste}

- Menyalin teks dari Washi memberikan teks terformat ke app lain: teks tebal tetap tebal di Mail, Word, atau Google Docs.
- Menempel dari Word, Google Docs, Pages, atau halaman web menghasilkan Markdown yang bersih, tanpa font dan warna halaman tersebut.
- <kbd>cmd-shift-v</kbd> menempel sebagai teks biasa.

## Di ponsel dan tablet {#on-the-phone-and-tablet}

Tombol bagikan di catatan menawarkan **Bagikan File Markdown**, **Ekspor sebagai PDF**, **Ekspor sebagai Word**, dan **Ekspor sebagai HTML**.
