---
title: Pembantu Washi: sunting nota dengan alat AI anda sendiri
description: Gunakan Claude Code, Codex, Gemini CLI atau Ollama dalam Washi untuk memperbaik, memendekkan, menterjemah atau meringkaskan nota, atau menjadikannya slaid.
nav: Pembantu
h1: Pembantu
lead: Tanya tentang nota, atau biarkan alat AI memperbaik, memendekkan atau menterjemahkannya. Washi menggunakan alat yang sudah anda miliki; ia tiada perkhidmatan AI sendiri.
---

Pembantu tersedia dalam app desktop pada Mac, Windows dan Linux.

## Apa yang anda perlukan {#what-you-need}

Salah satu alat baris arahan ini, dipasang dan sudah log masuk pada komputer:

| Alat | Tempat mendapatkannya |
|---|---|
| Claude Code | [claude.com/claude-code](https://claude.com/claude-code) |
| Codex | [github.com/openai/codex](https://github.com/openai/codex) |
| Gemini CLI | [github.com/google-gemini/gemini-cli](https://github.com/google-gemini/gemini-cli) |
| Ollama | [ollama.com](https://ollama.com), yang menjalankan model pada komputer anda sendiri, di luar talian |

Washi menemui alat itu sendiri. Jika tiada yang ditemui, pembantu akan memberitahu anda; pasang salah satu dan buka semula Washi. Jika ada lebih daripada satu, pilih dalam Seting → Pembantu, atau dengan **Pilih pembantu…** dalam menu pembantu.

Teks anda hanya dihantar kepada alat yang anda pilih, di bawah akaun anda sendiri. Dengan Ollama, teks tidak meninggalkan komputer.

## Membukanya {#open-it}

<kbd>cmd-shift-a</kbd>, Paparan → Pembantu, atau butang berkilau dalam bar status. Ia dibuka di sebelah nota.

## Bertanya {#ask}

Taip soalan tentang nota dan tekan <kbd>enter</kbd>, contohnya:

- “Apakah soalan yang masih terbuka dalam rancangan ini?”
- “Tulis tiga tajuk untuk catatan ini.”
- “Adakah nada perenggan kedua terlalu kasar?”

**Henti** menamatkan jawapan lebih awal. **Kosongkan perbualan** bermula semula.

## Tindakan {#actions}

Pilih teks untuk mengerjakan bahagian itu sahaja; jika tiada yang dipilih, tindakan berfungsi pada seluruh nota.

| Tindakan | Fungsinya |
|---|---|
| Perbaik | Susunan kata yang lebih jelas dan lancar dengan makna yang sama |
| Betulkan Tatabahasa | Ejaan, tatabahasa dan tanda baca sahaja |
| Permudahkan | Perkataan dan ayat yang lebih pendek |
| Lebih Pendek | Perkara yang sama dalam lebih sedikit perkataan |
| Lebih Panjang | Lebih banyak butiran dan contoh |
| Lebih Formal | Nada perniagaan |
| Lebih Mesra | Nada yang lebih mesra dan santai |
| Kemaskan Pemformatan | Tajuk, senarai dan jarak yang konsisten dalam Markdown |
| Ringkaskan | Ringkasan pendek |
| Teruskan Menulis | Menyambung dari tempat teks berakhir |
| Terjemah… | Ke bahasa yang anda pilih |
| Jadi Slaid | Menukar teks menjadi [pembentangan slaid](/docs/slides/) |

## Gunakan jawapan {#use-the-answer}

Di bawah setiap jawapan terdapat butang yang sesuai dengannya:

- **Gantikan** meletakkan hasil tindakan di tempat pilihan atau nota.
- **Sisip Selepas** menambahnya selepas teks, untuk **Teruskan Menulis**.
- **Buka dalam Tab Baharu** meletakkannya dalam nota baharu, seperti yang dilakukan **Jadi Slaid** dengan pembentangannya.
- **Sisip** meletakkan jawapan kepada soalan di kursor, atau di tempat pilihan.
- **Salin** menyalinnya.

Satu <kbd>cmd-z</kbd> membuat asal apa yang diubah oleh pembantu. Suntingan berfungsi dalam paparan berformat, bukan dalam mod sumber.

Jika anda mengubah teks semasa pembantu sedang bekerja, Washi tidak akan menggantikannya; salin jawapan sebaliknya.

## Pilih model {#choose-a-model}

Seting → Pembantu → **Model untuk …** menerima nama model bagi setiap alat, contohnya `sonnet` untuk Claude Code atau `llama3.2` untuk Ollama. Biarkan kosong untuk menggunakan lalai alat itu sendiri.
