---
title: Washi asistanı: kendi yapay zekâ aracınızla not düzenleme
description: Washi'de Claude Code, Codex, Gemini CLI veya Ollama ile notu iyileştirin, kısaltın, çevirin, özetleyin veya slayta dönüştürün. Kendi yapay zekâ hizmeti yok.
nav: Asistan
h1: Asistan
lead: Bir not hakkında soru sorun ya da bir yapay zekâ aracının onu iyileştirmesine, kısaltmasına veya çevirmesine izin verin. Washi zaten sahip olduğunuz bir aracı kullanır; kendi yapay zekâ hizmeti yoktur.
---

Asistan Mac, Windows ve Linux'taki masaüstü uygulamasında bulunur.

## Gerekenler {#what-you-need}

Bilgisayarda kurulu ve oturum açılmış olarak şu komut satırı araçlarından biri:

| Araç | Nereden edinilir |
|---|---|
| Claude Code | [claude.com/claude-code](https://claude.com/claude-code) |
| Codex | [github.com/openai/codex](https://github.com/openai/codex) |
| Gemini CLI | [github.com/google-gemini/gemini-cli](https://github.com/google-gemini/gemini-cli) |
| Ollama | [ollama.com](https://ollama.com); modelleri kendi bilgisayarınızda, çevrimdışı çalıştırır |

Washi aracı kendisi bulur. Hiçbirini bulamazsa asistan bunu söyler; birini kurun ve Washi'yi yeniden açın. Birden fazlası varsa Ayarlar → Asistan'dan ya da asistanın menüsündeki **Asistan seç…** ile seçin.

Metniniz yalnızca seçtiğiniz araca, kendi hesabınızla gider. Ollama ile metin bilgisayardan çıkmaz.

## Açın {#open-it}

<kbd>cmd-shift-a</kbd>, Görüntü → Asistan ya da durum çubuğundaki parıltı düğmesi. Notun yanında açılır.

## Sorun {#ask}

Not hakkında bir soru yazın ve <kbd>enter</kbd> tuşuna basın, örneğin:

- “Bu plandaki açık sorular neler?”
- “Bu yazı için üç başlık yaz.”
- “İkinci paragrafın tonu fazla sert mi?”

**Durdur** yanıtı erken bitirir. **Konuşmayı temizle** baştan başlar.

## İşlemler {#actions}

Yalnızca bir kısım üzerinde çalışmak için o metni seçin; hiçbir şey seçili değilse işlem notun tamamında çalışır.

| İşlem | Ne yapar |
|---|---|
| İyileştir | Aynı anlamla daha açık, daha akıcı ifade |
| Dilbilgisini Düzelt | Yalnızca yazım, dilbilgisi ve noktalama |
| Sadeleştir | Daha kısa sözcükler ve cümleler |
| Daha Kısa | Aynı noktalar daha az sözcükle |
| Daha Uzun | Daha fazla ayrıntı ve örnek |
| Daha Resmî | İş dünyasına uygun bir ton |
| Daha Samimi | Daha sıcak, daha rahat bir ton |
| Biçimi Düzenle | Markdown'da tutarlı başlıklar, listeler ve boşluklar |
| Özetle | Kısa bir özet |
| Yazmaya Devam Et | Metnin bittiği yerden devam eder |
| Çevir… | Seçtiğiniz dile |
| Slayta dönüştür | Metni bir [slayt sunusuna](/docs/slides/) dönüştürür |

## Yanıtı kullanın {#use-the-answer}

Her yanıtın altında ona uyan düğmeler bulunur:

- **Değiştir**, bir işlemin sonucunu seçimin veya notun yerine koyar.
- **Sonrasına Ekle**, **Yazmaya Devam Et** için sonucu metnin arkasına ekler.
- **Yeni sekmede aç**, **Slayta dönüştür**'ün sunusunda yaptığı gibi sonucu yeni bir nota koyar.
- **Ekle**, bir sorunun yanıtını imlecin olduğu yere ya da seçimin yerine koyar.
- **Kopyala** onu kopyalar.

Tek bir <kbd>cmd-z</kbd> asistanın değiştirdiğini geri alır. Düzenlemeler kaynak modunda değil, biçimlendirilmiş görünümde çalışır.

Asistan çalışırken metni değiştirdiyseniz Washi onun yerine yazmaz; bunun yerine yanıtı kopyalayın.

## Bir model seçin {#choose-a-model}

Ayarlar → Asistan → **… Modeli** her araç için bir model adı alır, örneğin Claude Code için `sonnet` veya Ollama için `llama3.2`. Aracın kendi varsayılanı için boş bırakın.
