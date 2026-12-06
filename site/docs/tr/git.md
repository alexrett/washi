---
title: Washi'de masaüstü ve mobilde notları Git ile eşitleyin
description: Washi'de Git'i kurun: Mac, Windows ve Linux'ta kenar çubuğundan commit, pull, push ve eşitleme; iPhone, iPad ve Android'de HTTPS veya SSH ile eşitleme.
nav: Git ve eşitleme
h1: Git ve eşitleme
lead: Notlarınızı bir Git deposunda tutun; aynı notlar tüm geçmişiyle birlikte her bilgisayarda ve telefonda görünsün.
---

Washi'nin kendi bulutu yoktur. Aynı notlara her yerde sahip olmak için onları bir Git deposunda tutun; örneğin GitHub'da, GitLab'da veya kendi sunucunuzda özel bir depoda. iPhone ve iPad'de diğer seçenek iCloud Drive'dır.

## Bilgisayarda {#on-the-computer}

### Gerekenler {#what-you-need}

Washi bilgisayarda yüklü olan `git` komutunu çalıştırır, bu yüzden kendi Git ayarlarınız, SSH anahtarlarınız ve kayıtlı parolalarınız geçerlidir.

| Sistem | Git'i kurun |
|---|---|
| macOS | Terminal'de `xcode-select --install` ya da `brew install git` komutunu çalıştırın |
| Windows | [Git for Windows](https://git-scm.com/download/win)'u kurun |
| Linux | `sudo apt install git`, `sudo dnf install git` ya da dağıtımınızın paketi |

### Bir depo kurun {#set-up-a-repository}

Notlarınız zaten bir depodaysa 3. adıma geçin.

1. Boş, özel bir depo oluşturun, örneğin GitHub'da: **New repository**, adını `notes` koyun, **Private**'ı seçin.
2. Terminalde klonlayın:
  ```bash
  git clone https://github.com/you/notes.git ~/Notes
  ```
3. Washi'de Dosya → Klasör Aç (<kbd>cmd-shift-o</kbd>) ile klasörü seçin.

Kenar çubuğundaki **Dosyalar** sekmesinin altında artık Git paneli görünür: dal, değişen dosya sayısı, commit mesajı için bir kutu ve dört düğme.

Henüz bir depoda olmayan notlar, klasörlerinde `git init` ve ardından `git remote add origin <address>` ile depoya dönüştürülebilir.

### Git paneli {#the-git-panel}

| Düğme | Ne yapar | Karşılığı |
|---|---|---|
| Commit | Klasördeki her değişikliği geçmişe kaydeder. | `git add -A` ve `git commit` |
| Pull | Commit'lenmemiş değişikliklerinizi koruyarak sunucudaki commit'leri getirir. | `git pull --rebase --autostash` |
| Push | Commit'lerinizi sunucuya gönderir. | `git push` |
| Eşzamanla | Commit, ardından Pull, ardından Push; ilk sorunda durur. | üçü birden |

- **Commit mesajı** isteğe bağlıdır. Mesaj yoksa Washi dosya adlarından bir mesaj yazar, örneğin “Update notes: Plan.md and Ideas.md”.
- Mesaj kutusunda <kbd>enter</kbd> commit yapar.
- **Uzak depo yoksa** Eşzamanla yalnızca commit yapar.
- **Hiç push edilmemiş bir dal**, `git push -u origin <branch>` gibi `origin`'e (ya da tek uzak depoya) gönderilir ve onu izleyecek şekilde ayarlanır.

Çoğu zaman ihtiyacınız olan tek düğme **Eşzamanla**'dır: yazın, Eşzamanla'ya basın; diğer bilgisayar notları bir sonraki eşitlemede alır.

### Kenar çubuğundaki dosya harfleri {#file-letters-in-the-sidebar}

| Harf | Anlamı |
|---|---|
| M | Son commit'ten beri değişti |
| A | Bir sonraki commit'e eklendi |
| U | Yeni, henüz Git'te değil |
| R | Yeniden adlandırıldı |
| D | Silindi |
| ! | Çakışmada |

İçinde değişiklik olan bir klasör de işaretlenir.

### Çakışmalar {#conflicts}

Aynı satırlar iki bilgisayarda değiştiğinde Pull veya Eşzamanla durur ve bunu bildirir, örneğin “Rebase durdu: 1 dosyada çakışma var. Bunları düzeltin, ardından Devam Et'e basın.” Çakışan dosyalar `!` ile işaretlenir.

1. İşaretli her notu açın. Git iki sürümü de işaret satırları arasına koymuştur:
  ```text
  <<<<<<< HEAD
  Sunucudaki metin
  =======
  Sizin metniniz
  >>>>>>> Your commit
  ```
2. Notu istediğiniz şekilde düzenleyin, işaret satırlarını silin ve kaydedin.
3. **Devam Et**'e basın.

**İptal Et** ise vazgeçer ve her şeyi Pull'dan önceki haline döndürür.

### Oturum açma {#signing-in}

Washi “Git uzak depoya giriş yapamadı” diyorsa, bu bilgisayardaki Git'in depoya henüz erişimi yoktur. Bunu bir kez terminalde ayarlayın; Washi sonrasında aynı oturumu kullanır. Bunlardan herhangi biri işe yarar:

- **GitHub CLI:** `gh auth login`, ardından `gh auth setup-git`.
- **SSH:** `ssh-keygen -t ed25519` ile bir anahtar oluşturun, açık anahtarı hesabınıza ekleyin (GitHub'da: Settings → SSH and GPG keys) ve `git@github.com:you/notes.git` adresiyle klonlayın.
- **Kimlik bilgisi yöneticisi:** Git for Windows ve Mac'in Anahtar Zinciri, terminaldeki ilk `git pull`'dan sonra parolayı veya belirteci hatırlar.

## iPhone, iPad ve Android'de {#on-iphone-ipad-and-android}

Mobil uygulamalar Git'in kurulu olmasını gerektirmez: eşitleme yerleşiktir.

### GitHub ile oturum açın {#sign-in-with-github}

1. Ayarlar → **Notları Sakla** → **Git Deposu**'nu açın.
2. **GitHub ile Oturum Aç**'a, ardından **Kodu Kopyala ve GitHub’ı Aç**'a dokunun.
3. Kodu GitHub sayfasına yapıştırın ve erişime izin verin. Washi bekler ve kendisi devam eder.
4. Notlar için bir depo seçin ya da yeni bir tane oluşturmak için **Yeni Depo**'ya dokunun; depo özel olabilir.

Washi depoyu cihazdaki bir klasöre klonlar ve notlarınızı orada tutar.

### Başka herhangi bir Git sunucusu {#any-other-git-server}

**Başka Sunucu** veya **Elle Ayarla**'yı seçin ve şunları doldurun:

- **Adres**: `https://…/notes.git` veya `git@…:you/notes.git`.
- **Dal**: deponun varsayılanı için boş bırakın.
- HTTPS adresi için **Kullanıcı Adı** ve **Erişim Belirteci**: depoya okuma ve yazma erişimi olan bir kişisel erişim belirteci. Belirteç iPhone ve iPad'de Anahtar Zinciri'nde, Android'de şifrelenmiş olarak saklanır.
- SSH adresi için **SSH Anahtarı**: **Anahtar Oluştur**'a, ardından **Açık Anahtarı Kopyala**'ya dokunun ve anahtarı sunucuya ekleyin. GitHub'da bu, Settings → SSH and GPG keys ya da deponun yazma erişimli deploy keys bölümüdür. Ya da zaten sahip olduğunuz bir anahtarı, varsa parolasıyla birlikte kullanmak için **Özel Anahtarı Yapıştır**'a dokunun.
- Commit'leriniz için **Yazar Adı** ve **Yazar E-postası**.

Ardından **Klonla ve Kullan**'a dokunun.

### Mobil eşitleme nasıl çalışır {#how-mobile-sync-works}

- **Otomatik Eşitle** açıkken Washi, açıldığında ve bir nottan çıktığınızda eşitler.
- Ayarlar'daki **Eşzamanla** düğmesi istediğiniz zaman eşitler.
- Eşitleme değişikliklerinizi commit'ler, sunucudakileri getirir ve sizinkileri gönderir.
- Bir çakışmada asla durmaz. Bir not iki tarafta da değiştiğinde sizin sürümünüz yerinde kalır, sunucununki yanına `Plan (conflict 3f2a9c1).md` olarak kaydedilir. İkisini karşılaştırın, istediğinizi tutun ve kopyayı silin.
- Bir sunucunun SSH anahtarı öncekiyle aynı değilse Washi sizi sahte bir sunucudan korumak için bağlanmayı reddeder ve bunu bildirir.

## Git olmadan {#without-git}

- **iCloud Drive** (iPhone, iPad ve Mac): iOS'ta Ayarlar → Notları Sakla → **iCloud Drive**'ı seçin. Mac'te iCloud Drive klasörünü Washi'de Dosya → Klasör Aç ile açın.
- **Herhangi bir eşitlenen klasör**: Dropbox, OneDrive, Google Drive veya Syncthing klasörleri bilgisayardaki diğer klasörler gibi çalışır. Onları Dosya → Klasör Aç ile açın.
