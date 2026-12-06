---
title: Sinkronkan catatan dengan Git di Washi desktop dan seluler
description: Siapkan Git di Washi: commit, pull, push, dan sinkronkan dari bar samping di Mac, Windows, dan Linux, serta lewat HTTPS atau SSH di iPhone, iPad, dan Android.
nav: Git dan sinkronisasi
h1: Git dan sinkronisasi
lead: Simpan catatan di repositori Git, dan catatan yang sama muncul di setiap komputer dan ponsel, lengkap dengan seluruh riwayatnya.
---

Washi tidak punya cloud sendiri. Agar catatan yang sama ada di mana-mana, simpan di repositori Git, misalnya repositori privat di GitHub, GitLab, atau server Anda sendiri. Di iPhone dan iPad, iCloud Drive adalah pilihan lainnya.

## Di komputer {#on-the-computer}

### Yang Anda perlukan {#what-you-need}

Washi menjalankan perintah `git` yang terinstal di komputer, jadi pengaturan Git, kunci SSH, dan kata sandi tersimpan Anda tetap berlaku.

| Sistem | Instal Git |
|---|---|
| macOS | Jalankan `xcode-select --install` di Terminal, atau `brew install git` |
| Windows | Instal [Git for Windows](https://git-scm.com/download/win) |
| Linux | `sudo apt install git`, `sudo dnf install git`, atau paket dari distribusi Anda |

### Menyiapkan repositori {#set-up-a-repository}

Jika catatan Anda sudah berada di repositori, langsung ke langkah 3.

1. Buat repositori privat yang kosong, misalnya di GitHub: **New repository**, beri nama `notes`, pilih **Private**.
2. Klon di terminal:
  ```bash
  git clone https://github.com/you/notes.git ~/Notes
  ```
3. Di Washi, File → Buka Folder (<kbd>cmd-shift-o</kbd>) lalu pilih foldernya.

Bagian bawah tab **File** di bar samping kini menampilkan panel Git: cabang, jumlah file yang berubah, kotak untuk pesan commit, dan empat tombol.

Catatan yang belum ada di repositori bisa dijadikan repositori dengan `git init` di foldernya, lalu `git remote add origin <address>`.

### Panel Git {#the-git-panel}

| Tombol | Fungsinya | Sama dengan |
|---|---|---|
| Commit | Menyimpan setiap perubahan di folder ke riwayat. | `git add -A` dan `git commit` |
| Pull | Mengambil commit dari server, dengan tetap mempertahankan perubahan Anda yang belum di-commit. | `git pull --rebase --autostash` |
| Push | Mengirim commit Anda ke server. | `git push` |
| Sinkronkan | Commit, lalu Pull, lalu Push, dan berhenti pada masalah pertama. | ketiganya |

- **Pesan commit** bersifat opsional. Tanpa pesan, Washi menulisnya dari nama file, seperti “Update notes: Plan.md and Ideas.md”.
- <kbd>enter</kbd> di kotak pesan melakukan commit.
- **Tanpa remote**, Sinkronkan hanya melakukan commit.
- **Cabang yang belum pernah di-push** dikirim ke `origin` (atau ke satu-satunya remote) dan diatur untuk melacaknya, seperti yang dilakukan `git push -u origin <branch>`.

Biasanya **Sinkronkan** adalah satu-satunya tombol yang Anda perlukan: tulis, tekan Sinkronkan, dan komputer lain mendapatkan catatan itu saat sinkronisasi berikutnya.

### Huruf file di bar samping {#file-letters-in-the-sidebar}

| Huruf | Arti |
|---|---|
| M | Diubah sejak commit terakhir |
| A | Ditambahkan ke commit berikutnya |
| U | Baru, belum ada di Git |
| R | Diganti namanya |
| D | Dihapus |
| ! | Mengalami konflik |

Folder yang berisi perubahan juga ditandai.

### Konflik {#conflicts}

Jika baris yang sama diubah di dua komputer, Pull atau Sinkronkan berhenti dan memberi tahu, misalnya “Rebase terhenti: konflik di 1 file. Perbaiki, lalu klik Lanjutkan.” File yang berkonflik ditandai `!`.

1. Buka setiap catatan yang ditandai. Git telah memasukkan kedua versi ke dalamnya, di antara baris penanda:
  ```text
  <<<<<<< HEAD
  Teks dari server
  =======
  Teks Anda
  >>>>>>> Your commit
  ```
2. Edit catatan untuk menyimpan yang Anda inginkan, hapus baris penanda, lalu simpan.
3. Tekan **Lanjutkan**.

**Batalkan** menyerah dan mengembalikan semuanya seperti sebelum Pull.

### Masuk {#signing-in}

Jika Washi menampilkan “Git tidak dapat masuk ke remote”, Git di komputer ini belum punya akses ke repositori. Siapkan sekali di terminal; setelah itu Washi memakai cara masuk yang sama. Salah satu cara berikut bisa dipakai:

- **GitHub CLI:** `gh auth login`, lalu `gh auth setup-git`.
- **SSH:** buat kunci dengan `ssh-keygen -t ed25519`, tambahkan kunci publiknya ke akun Anda (di GitHub: Settings → SSH and GPG keys), lalu klon dengan alamat `git@github.com:you/notes.git`.
- **Pengelola kredensial:** Git for Windows dan Keychain di Mac mengingat kata sandi atau token setelah `git pull` pertama di terminal.

## Di iPhone, iPad, dan Android {#on-iphone-ipad-and-android}

App seluler tidak memerlukan Git terinstal: sinkronisasi sudah bawaan.

### Masuk dengan GitHub {#sign-in-with-github}

1. Buka Pengaturan → **Simpan Catatan** → **Repositori Git**.
2. Ketuk **Masuk dengan GitHub**, lalu **Salin Kode dan Buka GitHub**.
3. Tempel kode di halaman GitHub dan izinkan akses. Washi menunggu dan melanjutkan sendiri.
4. Pilih repositori untuk catatan, atau ketuk **Repositori Baru** untuk membuatnya; repositori itu bisa privat.

Washi mengklon repositori ke folder di perangkat dan menyimpan catatan Anda di sana.

### Server Git lainnya {#any-other-git-server}

Pilih **Server Lain** atau **Atur Manual**, lalu isi:

- **Alamat**: `https://…/notes.git` atau `git@…:you/notes.git`.
- **Cabang**: biarkan kosong untuk cabang default repositori.
- Untuk alamat HTTPS, **Nama Pengguna** dan **Token Akses**: token akses pribadi dengan akses baca dan tulis ke repositori. Token disimpan di Rantai Kunci di iPhone dan iPad, dan terenkripsi di Android.
- Untuk alamat SSH, **Kunci SSH**: ketuk **Buat Kunci**, lalu **Salin Kunci Publik**, dan tambahkan ke server. Di GitHub, tempatnya di Settings → SSH and GPG keys, atau di deploy keys repositori dengan akses tulis. Atau ketuk **Tempel Kunci Privat** untuk memakai kunci yang sudah Anda miliki, beserta frasa sandinya jika ada.
- **Nama Penulis** dan **Email Penulis** untuk commit Anda.

Lalu ketuk **Klon dan Gunakan**.

### Cara kerja sinkronisasi di seluler {#how-mobile-sync-works}

- Jika **Sinkronkan Otomatis** aktif, Washi menyinkronkan saat dibuka dan setelah Anda keluar dari catatan.
- Tombol **Sinkronkan** di Pengaturan menyinkronkan kapan saja.
- Sinkronisasi melakukan commit atas perubahan Anda, mengambil perubahan dari server, dan mengirim perubahan Anda.
- Sinkronisasi tidak pernah berhenti karena konflik. Jika catatan berubah di kedua sisi, versi Anda tetap di tempatnya dan versi server disimpan di sampingnya sebagai `Plan (conflict 3f2a9c1).md`. Bandingkan keduanya, simpan yang Anda inginkan, lalu hapus salinannya.
- Jika kunci SSH server tidak sama dengan sebelumnya, Washi menolak terhubung dan memberi tahu Anda, untuk melindungi Anda dari server palsu.

## Tanpa Git {#without-git}

- **iCloud Drive** (iPhone, iPad, dan Mac): di iOS, pilih Pengaturan → Simpan Catatan → **iCloud Drive**. Di Mac, buka folder iCloud Drive di Washi dengan File → Buka Folder.
- **Folder apa pun yang tersinkron**: folder Dropbox, OneDrive, Google Drive, atau Syncthing berfungsi seperti folder lain di komputer. Buka dengan File → Buka Folder.
