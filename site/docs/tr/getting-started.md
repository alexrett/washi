---
title: Washi ile başlarken: kurun, açın, yazın, kaydedin
description: Washi'yi Mac, Windows veya Linux'a kurun, bir Markdown not klasörü açın, ilk notunuzu yazın; kaydetme, sekmeler ve Hızlı Aç nasıl çalışır öğrenin.
nav: Başlarken
h1: Başlarken
lead: Washi'yi kurun, bir not klasörü açın ve birkaç dakikada ilk notunuzu yazın.
---

## Kurulum {#install}

| Sistem | Nasıl |
|---|---|
| macOS 13 veya üstü | DMG'yi indirin ya da `brew install --cask alexrett/tap/washi` komutunu çalıştırın. Bkz. [Mac için Washi](/mac/). |
| Windows 10 veya üstü, 64 bit | [Microsoft Store](https://apps.microsoft.com/detail/9NPTHDZB5XG0)'dan kurun ya da yükleyiciyi veya taşınabilir `washi.exe` dosyasını çalıştırın. Bkz. [Windows için Washi](/windows/). |
| Linux (Ubuntu 22.04, Debian 12, Fedora 36 veya üstü) | `.deb` ya da `.rpm` paketini kurun veya arşivi açın. Bkz. [Linux için Washi](/linux/). |
| iPhone ve iPad, iOS 17 veya üstü | [App Store](https://apps.apple.com/app/id6842877409). |
| Android 12 veya üstü | [Google Play](https://play.google.com/store/apps/details?id=dev.malikov.washi). |

Washi her platformda ücretsizdir. Hesap, reklam ve izleme yoktur.

## Notlarınızı açın {#open-your-notes}

Washi, diskinizde zaten bulunan dosyalarla çalışır. İçe aktarılacak bir kitaplık yoktur.

- **Bir klasör.** Dosya → Klasör Aç (<kbd>cmd-shift-o</kbd>) klasörü kenar çubuğunda gösterir. Açmak için bir nota tıklayın.
- **Tek bir dosya.** Dosya → Aç (<kbd>cmd-o</kbd>) ya da dosyayı pencereye sürükleyin.
- **Son kullanılan bir dosya veya klasör.** Dosya → Son Kullanılanı Aç.
- **Mac'te terminalden.** `open -a Washi notes.md folder/` dosyaları sekme olarak, klasörü de kenar çubuğunda açar.

`.md` dosyalarının çift tıklayınca Washi'de açılması için “Markdown dosyaları varsayılan olarak Washi ile açılsın mı?” diye soran şeritte **Varsayılan yap**'a tıklayın ya da Ayarlar → Dosyalar → Markdown dosyaları'nı kullanın. **Şimdi değil** şeridi kalıcı olarak gizler; Ayarlar'daki düğme yerinde kalır.

## Yazın {#write}

Yeni bir sekme için <kbd>cmd-n</kbd> tuşlarına basın ve yazmaya başlayın. Markdown siz yazarken biçimlendirmeye dönüşür:

```markdown
# Alışveriş listesi

- [ ] Ekmek
- [x] **Taze** süt
```

Burada `# ` bir başlığa, `- [ ] ` bir onay kutusuna, `**Taze**` ise kalın metne dönüşür. Dosya Markdown'ı korur, böylece başka herhangi bir düzenleyici de onu okuyabilir. Yazabileceğiniz her şey için [Markdown ile yazmak](/docs/writing/) sayfasına bakın.

## Kaydedin {#save}

- <kbd>cmd-s</kbd> kaydeder. İlk seferde Washi bir ad ve klasör sorar.
- <kbd>cmd-shift-s</kbd> farklı bir adla bir kopya kaydeder.
- Notta kaydedilmemiş değişiklikler varken durum çubuğunda **düzenlendi**, not diske yazıldığında **kaydedildi** yazar.

Uygulamadan çıkmak kaydedilmemiş metni kaybettirmez. Kaydedilmemiş sekmeler saklanır ve bir sonraki açılışta, bir çökmeden sonra bile geri gelir.

Kaydederken Washi yalnızca değiştirdiğiniz kısımları geri yazar. Düzenlemediğiniz bloklar bayt bayt olduğu gibi kalır, böylece başka bir düzenleyicide yazılmış bir dosya kendi stilini korur.

Washi'de kaydedilmemiş düzenlemeleri olan bir not diskte değişirse, bir şerit hangi sürümün tutulacağını sorar: **Diskten yükle** veya **Benim sürümümü koru**.

## Bir not bulun {#find-a-note}

- **Hızlı Aç** (<kbd>cmd-p</kbd>): notun adının bir kısmını yazın ve <kbd>enter</kbd> tuşuna basın.
- **Klasörde Ara** (<kbd>cmd-shift-f</kbd>): kenar çubuğundaki klasörün tüm notlarında metin arar.
- **Notta bul** (<kbd>cmd-f</kbd>): siz yazarken her eşleşmeyi vurgular.

## Sekmeler {#tabs}

- Her not kendi sekmesinde açılır. <kbd>cmd-w</kbd> sekmeyi kapatır.
- <kbd>ctrl-tab</kbd> ve <kbd>ctrl-shift-tab</kbd> ya da <kbd>cmd-shift-]</kbd> ve <kbd>cmd-shift-[</kbd> sekmeler arasında geçiş yapar.
- Diğer sekmeleri, sağdaki veya soldaki sekmeleri ya da tüm sekmeleri kapatmak için bir sekmeye sağ tıklayın veya Pencere menüsünü kullanın.

## Sırada {#next}

- [Klavye kısayolları](/docs/shortcuts/)
- [Ayarlar](/docs/settings/)
- [Sorular ve yanıtlar](/docs/faq/)
