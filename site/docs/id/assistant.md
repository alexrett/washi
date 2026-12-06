---
title: Asisten Washi: edit catatan dengan alat AI Anda sendiri
description: Gunakan Claude Code, Codex, Gemini CLI, atau Ollama di Washi untuk menyempurnakan, meringkas, atau menerjemahkan catatan, atau mengubahnya jadi slide.
nav: Asisten
h1: Asisten
lead: Tanyakan sesuatu tentang catatan, atau biarkan alat AI menyempurnakan, memendekkan, atau menerjemahkannya. Washi memakai alat yang sudah Anda punya; Washi tidak punya layanan AI sendiri.
---

Asisten tersedia di app desktop untuk Mac, Windows, dan Linux.

## Yang Anda perlukan {#what-you-need}

Salah satu alat baris perintah berikut, terinstal dan sudah masuk ke akun di komputer:

| Alat | Tempat mendapatkannya |
|---|---|
| Claude Code | [claude.com/claude-code](https://claude.com/claude-code) |
| Codex | [github.com/openai/codex](https://github.com/openai/codex) |
| Gemini CLI | [github.com/google-gemini/gemini-cli](https://github.com/google-gemini/gemini-cli) |
| Ollama | [ollama.com](https://ollama.com), yang menjalankan model di komputer Anda sendiri, secara offline |

Washi menemukan alat itu sendiri. Jika tidak ada yang ditemukan, asisten akan memberi tahu; instal salah satunya lalu buka kembali Washi. Jika ada lebih dari satu, pilih di Pengaturan → Asisten, atau dengan **Pilih asisten…** di menu asisten.

Teks Anda hanya dikirim ke alat yang Anda pilih, dengan akun Anda sendiri. Dengan Ollama, teks tidak keluar dari komputer.

## Membukanya {#open-it}

<kbd>cmd-shift-a</kbd>, Tampilan → Asisten, atau tombol berkilau di bar status. Asisten terbuka di samping catatan.

## Bertanya {#ask}

Ketik pertanyaan tentang catatan lalu tekan <kbd>enter</kbd>, misalnya:

- “Apa saja pertanyaan yang belum terjawab di rencana ini?”
- “Tulis tiga judul untuk tulisan ini.”
- “Apakah nada paragraf kedua terlalu keras?”

**Hentikan** mengakhiri jawaban lebih awal. **Hapus percakapan** memulai dari awal.

## Tindakan {#actions}

Pilih teks untuk mengerjakan bagian itu saja; jika tidak ada yang dipilih, tindakan berlaku untuk seluruh catatan.

| Tindakan | Fungsinya |
|---|---|
| Sempurnakan | Kata-kata yang lebih jelas dan lancar dengan makna yang sama |
| Perbaiki Tata Bahasa | Hanya ejaan, tata bahasa, dan tanda baca |
| Sederhanakan | Kata dan kalimat yang lebih pendek |
| Lebih Pendek | Poin yang sama dengan lebih sedikit kata |
| Lebih Panjang | Lebih banyak detail dan contoh |
| Lebih Formal | Nada bisnis |
| Lebih Ramah | Nada yang lebih hangat dan santai |
| Rapikan Format | Judul, daftar, dan spasi yang konsisten di Markdown |
| Ringkas | Ringkasan singkat |
| Lanjutkan Menulis | Melanjutkan dari akhir teks |
| Terjemahkan… | Ke bahasa yang Anda pilih |
| Jadi Slide | Mengubah teks menjadi [presentasi slide](/docs/slides/) |

## Memakai jawaban {#use-the-answer}

Di bawah setiap jawaban ada tombol yang sesuai untuknya:

- **Ganti** menempatkan hasil tindakan menggantikan teks yang dipilih atau seluruh catatan.
- **Sisipkan Setelahnya** menambahkannya setelah teks, untuk **Lanjutkan Menulis**.
- **Buka di Tab Baru** menempatkannya di catatan baru, seperti yang dilakukan **Jadi Slide** dengan presentasinya.
- **Sisipkan** menempatkan jawaban atas pertanyaan di posisi kursor, atau menggantikan teks yang dipilih.
- **Salin** menyalinnya.

Satu kali <kbd>cmd-z</kbd> mengurungkan perubahan dari asisten. Pengeditan berfungsi di tampilan terformat, bukan di mode sumber.

Jika Anda mengubah teks saat asisten sedang bekerja, Washi tidak akan menggantinya; salin jawabannya saja.

## Memilih model {#choose-a-model}

Pengaturan → Asisten → **Model untuk …** menerima nama model untuk setiap alat, misalnya `sonnet` untuk Claude Code atau `llama3.2` untuk Ollama. Biarkan kosong untuk memakai default alat itu sendiri.
