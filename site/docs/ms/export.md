---
title: Eksport Markdown ke PDF, Word, HTML dan EPUB dalam Washi
description: Cara mengeksport nota Washi ke PDF, Word, HTML, slaid, EPUB, LaTeX, OpenDocument atau RTF, mencetak, berkongsi dan menyalin teks berformat ke app lain.
nav: Eksport, cetak, kongsi
h1: Eksport, cetak dan kongsi
lead: Tukar nota menjadi PDF, dokumen Word, halaman web atau e-buku, lengkap dengan gambar, formula dan rajahnya.
---

## Eksport {#export}

Fail → Eksport, kemudian pilih format. Washi bertanya di mana fail itu hendak disimpan.

| Format | Item menu | Catatan |
|---|---|---|
| PDF | PDF… (<kbd>cmd-shift-e</kbd>) | Disusun seperti nota, dengan pemisah halaman. |
| Word | Word (.docx)… | Boleh dibuka dalam Word, Pages, Google Docs dan LibreOffice. |
| HTML | HTML… | Satu halaman web yang boleh dibuka dalam mana-mana pelayar atau diletakkan di laman web. |
| Slaid | Slaid (PDF)… | Nota sebagai tayangan slaid, satu slaid setiap halaman. Lihat [Slaid](/docs/slides/). |
| EPUB | EPUB (Pandoc)… | E-buku untuk Apple Books, Kobo dan pembaca lain. |
| LaTeX | LaTeX (Pandoc)… | Fail `.tex` untuk LaTeX. |
| OpenDocument | OpenDocument (Pandoc)… | Fail `.odt` untuk LibreOffice. |
| RTF | RTF (Pandoc)… | Teks kaya untuk pemproses kata yang lebih lama. |

Setiap eksport menyertakan gambar, formula, rajah Mermaid, jadual, nota kaki dan jadual kandungan `[TOC]`. Pautan wiki menjadi pautan biasa.

## Pandoc {#pandoc}

EPUB, LaTeX, OpenDocument dan RTF dihasilkan oleh [Pandoc](https://pandoc.org), penukar percuma. Kali pertama anda memilih salah satunya, Washi menawarkan untuk memuat turun Pandoc, kira-kira 40 MB, dan menyimpannya untuk kemudian. Anda juga boleh mendapatkannya lebih awal dalam Seting → Fail → Pandoc.

PDF, Word, HTML dan slaid tidak memerlukan Pandoc.

## Cetak {#print}

Fail → Cetak menyusun nota sama seperti eksport PDF.

- **macOS** memaparkan dialog cetak biasa, tempat anda juga boleh menyimpan sebagai PDF.
- **Windows dan Linux** membuka PDF dalam pemapar PDF sistem; cetak dari situ.

## Kongsi {#share}

Pada Mac, Fail → Kongsi menghantar nota melalui menu perkongsian sistem: Mail, Mesej, AirDrop, Nota dan app lain.

## Salin dan tampal {#copy-and-paste}

- Menyalin teks daripada Washi memberikan teks berformat kepada app lain: teks tebal kekal tebal dalam Mail, Word atau Google Docs.
- Menampal daripada Word, Google Docs, Pages atau halaman web menghasilkan Markdown yang bersih, tanpa fon dan warna halaman itu.
- <kbd>cmd-shift-v</kbd> menampal sebagai teks biasa.

## Pada telefon dan tablet {#on-the-phone-and-tablet}

Butang kongsi dalam nota menawarkan **Kongsi Fail Markdown**, **Eksport sebagai PDF**, **Eksport sebagai Word** dan **Eksport sebagai HTML**.
