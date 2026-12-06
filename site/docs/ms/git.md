---
title: Segerak nota dengan Git dalam Washi desktop dan mudah alih
description: Sediakan Git dalam Washi: commit, pull, push dan segerak dari bar sisi pada Mac, Windows dan Linux, serta melalui HTTPS atau SSH pada iPhone, iPad dan Android.
nav: Git dan penyegerakan
h1: Git dan penyegerakan
lead: Simpan nota anda dalam repositori Git dan nota yang sama muncul pada setiap komputer dan telefon, dengan seluruh sejarahnya disimpan.
---

Washi tidak mempunyai awan sendiri. Untuk mempunyai nota yang sama di mana-mana, simpan nota dalam repositori Git, contohnya repositori peribadi di GitHub, GitLab atau pelayan anda sendiri. Pada iPhone dan iPad, iCloud Drive ialah pilihan lain.

## Pada komputer {#on-the-computer}

### Apa yang anda perlukan {#what-you-need}

Washi menjalankan arahan `git` yang dipasang pada komputer, jadi seting Git, kunci SSH dan kata laluan tersimpan anda sendiri terpakai.

| Sistem | Pasang Git |
|---|---|
| macOS | Jalankan `xcode-select --install` dalam Terminal, atau `brew install git` |
| Windows | Pasang [Git for Windows](https://git-scm.com/download/win) |
| Linux | `sudo apt install git`, `sudo dnf install git` atau pakej daripada distribusi anda |

### Sediakan repositori {#set-up-a-repository}

Jika nota anda sudah berada dalam repositori, langkau ke langkah 3.

1. Cipta repositori peribadi yang kosong, contohnya di GitHub: **New repository**, namakan `notes`, pilih **Private**.
2. Klon dalam terminal:
  ```bash
  git clone https://github.com/you/notes.git ~/Notes
  ```
3. Dalam Washi, Fail → Buka Folder (<kbd>cmd-shift-o</kbd>) dan pilih folder itu.

Bahagian bawah tab **Fail** dalam bar sisi kini memaparkan panel Git: cabang, bilangan fail yang berubah, kotak untuk mesej commit dan empat butang.

Nota yang belum berada dalam repositori boleh dijadikan repositori dengan `git init` dalam foldernya, kemudian `git remote add origin <address>`.

### Panel Git {#the-git-panel}

| Butang | Fungsinya | Sama seperti |
|---|---|---|
| Commit | Menyimpan setiap perubahan dalam folder ke sejarah. | `git add -A` dan `git commit` |
| Pull | Membawa masuk commit dari pelayan, sambil mengekalkan perubahan anda yang belum di-commit. | `git pull --rebase --autostash` |
| Push | Menghantar commit anda ke pelayan. | `git push` |
| Segerak | Commit, kemudian Pull, kemudian Push, dan berhenti pada masalah pertama. | ketiga-tiganya |

- **Mesej commit** adalah pilihan. Tanpanya, Washi menulis mesej daripada nama fail, seperti “Update notes: Plan.md and Ideas.md”.
- <kbd>enter</kbd> dalam kotak mesej membuat commit.
- **Tanpa remote**, Segerak hanya membuat commit.
- **Cabang yang belum pernah di-push** dihantar ke `origin` (atau satu-satunya remote) dan ditetapkan untuk menjejakinya, seperti yang dilakukan oleh `git push -u origin <branch>`.

Selalunya **Segerak** ialah satu-satunya butang yang anda perlukan: tulis, tekan Segerak, dan komputer lain mendapat nota itu pada penyegerakan seterusnya.

### Huruf fail dalam bar sisi {#file-letters-in-the-sidebar}

| Huruf | Maksud |
|---|---|
| M | Diubah sejak commit terakhir |
| A | Ditambah ke commit seterusnya |
| U | Baharu, belum ada dalam Git |
| R | Dinamakan semula |
| D | Dipadam |
| ! | Dalam konflik |

Folder yang mengandungi perubahan juga ditanda.

### Konflik {#conflicts}

Apabila baris yang sama berubah pada dua komputer, Pull atau Segerak berhenti dan memberitahu anda, contohnya “Rebase terhenti: konflik dalam 1 fail. Betulkan, kemudian klik Teruskan.” Fail yang berkonflik ditanda `!`.

1. Buka setiap nota yang ditanda. Git telah meletakkan kedua-dua versi di dalamnya, di antara baris penanda:
  ```text
  <<<<<<< HEAD
  Teks dari pelayan
  =======
  Teks anda
  >>>>>>> Your commit
  ```
2. Sunting nota untuk mengekalkan apa yang anda mahu, padam baris penanda dan simpan.
3. Tekan **Teruskan**.

**Batalkan** menyerah dan mengembalikan semuanya seperti sebelum Pull.

### Log masuk {#signing-in}

Jika Washi memaparkan “Git tidak dapat log masuk ke remote”, Git pada komputer ini belum mempunyai akses ke repositori. Sediakannya sekali dalam terminal; selepas itu Washi menggunakan log masuk yang sama. Mana-mana cara ini boleh digunakan:

- **GitHub CLI:** `gh auth login`, kemudian `gh auth setup-git`.
- **SSH:** buat kunci dengan `ssh-keygen -t ed25519`, tambah kunci awam ke akaun anda (di GitHub: Settings → SSH and GPG keys), dan klon dengan alamat `git@github.com:you/notes.git`.
- **Pengurus kelayakan:** Git for Windows dan Keychain Mac mengingati kata laluan atau token selepas `git pull` pertama dalam terminal.

## Pada iPhone, iPad dan Android {#on-iphone-ipad-and-android}

App mudah alih tidak memerlukan Git dipasang: penyegerakan sudah terbina dalam.

### Log masuk dengan GitHub {#sign-in-with-github}

1. Buka Seting → **Simpan Nota** → **Repositori Git**.
2. Ketik **Log Masuk dengan GitHub**, kemudian **Salin Kod dan Buka GitHub**.
3. Tampal kod pada halaman GitHub dan benarkan akses. Washi menunggu dan meneruskan sendiri.
4. Pilih repositori untuk nota, atau ketik **Repositori Baharu** untuk menciptanya; ia boleh menjadi peribadi.

Washi mengklon repositori ke dalam folder pada peranti dan menyimpan nota anda di situ.

### Mana-mana pelayan Git lain {#any-other-git-server}

Pilih **Pelayan Lain** atau **Sediakan Secara Manual**, dan isikan:

- **Alamat**: `https://…/notes.git` atau `git@…:you/notes.git`.
- **Cabang**: biarkan kosong untuk cabang lalai repositori.
- Untuk alamat HTTPS, **Nama Pengguna** dan **Token Akses**: token akses peribadi dengan akses baca dan tulis ke repositori. Token disimpan dalam Keychain pada iPhone dan iPad, dan disulitkan pada Android.
- Untuk alamat SSH, **Kunci SSH**: ketik **Cipta Kunci**, kemudian **Salin Kunci Awam**, dan tambahkannya ke pelayan. Di GitHub, tempatnya ialah Settings → SSH and GPG keys, atau deploy keys repositori dengan akses tulis. Atau ketik **Tampal Kunci Peribadi** untuk menggunakan kunci yang sudah anda miliki, bersama frasa laluannya jika ada.
- **Nama Penulis** dan **E-mel Penulis** untuk commit anda.

Kemudian ketik **Klon dan Gunakan**.

### Cara penyegerakan mudah alih berfungsi {#how-mobile-sync-works}

- Apabila **Segerak Secara Automatik** dihidupkan, Washi menyegerak apabila ia dibuka dan selepas anda keluar dari nota.
- Butang **Segerak** dalam Seting menyegerak pada bila-bila masa.
- Penyegerakan membuat commit untuk perubahan anda, membawa masuk perubahan pelayan dan menghantar perubahan anda.
- Ia tidak pernah berhenti kerana konflik. Apabila nota berubah di kedua-dua belah, versi anda kekal dan versi pelayan disimpan di sebelahnya sebagai `Plan (conflict 3f2a9c1).md`. Bandingkan kedua-duanya, simpan apa yang anda mahu dan padam salinan itu.
- Jika kunci SSH pelayan bukan kunci yang dimilikinya sebelum ini, Washi enggan menyambung dan memberitahu anda, untuk melindungi anda daripada pelayan palsu.

## Tanpa Git {#without-git}

- **iCloud Drive** (iPhone, iPad dan Mac): pada iOS, pilih Seting → Simpan Nota → **iCloud Drive**. Pada Mac, buka folder iCloud Drive dalam Washi dengan Fail → Buka Folder.
- **Mana-mana folder yang disegerakkan**: folder Dropbox, OneDrive, Google Drive atau Syncthing berfungsi seperti folder lain pada komputer. Bukanya dengan Fail → Buka Folder.
