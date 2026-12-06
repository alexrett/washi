---
title: Washi hakkında: her cihaz için ücretsiz Markdown düzenleyici
description: Washi neden var, ne vaat ediyor, Rust ve GPUI ile nasıl yapıldı ve sırada ne var. Beş platformda ücretsiz, açık kaynak, izleme yok.
nav: Hakkında
h1: Washi hakkında
lead: Kendim için istediğim bir Markdown düzenleyici: sahip olduğum her cihazda, ücretsiz ve hiçbir yere kaydolmadan.
---

## Neden yaptım {#why}

Yıllarca Typora kullandım ve genel olarak memnundum. Sonra kendime ihtiyacım olan her şeyi bana verip vermediğini sordum; cevap iki kez “hayır” oldu.

- Aynı düzenleyiciyi telefonumda da istiyordum, ama Typora'nın mobil uygulaması yok.
- Bir lisans üç cihazda çalışıyor. Yenisini eklemek için birinden vazgeçmek gerekiyor. Hem bir metin düzenleyici neden para tutsun ki?

Elbette başka düzenleyiciler de var. Obsidian iyi bir tanesi, ama eşitleme ve yayınlama [ücretli hizmetler](/obsidian-alternative/). Görünen o ki artık herkes kendi düzenleyicisini yazmış; ama denediklerim ya ücretliydi ya da her gün kullandığım bir şey eksikti.

Ben de Washi'yi yazdım. Artık her gün içinde yazdığım düzenleyici bu.

## Washi'nin vaatleri {#promises}

- **Her platformda ücretsiz.** Mac, Windows, Linux, iPhone ve iPad ile Android. Deneme süresi, ücretli sürüm, lisans anahtarı yok. Ticari bir ürüne dönüşmeyecek.
- **Notlarınız sade dosyalardır.** Her not, seçtiğiniz bir klasördeki bir `.md` dosyasıdır. Başka her düzenleyici onları açar, bugün de yirmi yıl sonra da.
- **Hesap yok, izleme yok.** Telemetri, analiz ve reklam yok. Uygulama ağa yalnızca siz istediğinizde bağlanır: Git ile eşitlemek, bir notun bağlantı verdiği web'deki bir resmi göstermek ya da Pandoc'u indirmek için.
- **Otomatik güncelleme yok.** Yeni sürümler, siz yüklemeyi seçtiğinizde mağazadan, Homebrew'dan ya da GitHub'dan gelir.
- **Açık kaynak.** Kod [GitHub'da](https://github.com/alexrett/washi). Hazır bir derlemeye güvenmiyorsanız kendiniz derleyin.

## Neler yapabilir {#features}

- Siz yazarken bitmiş metin gibi görünen Markdown: tablolar, görev listeleri, vurgulanmış kod, dipnotlar, notlar arası bağlantılar. Tek tuşla kaynağa geçersiniz.
- Notun içinde LaTeX formülleri ve doğrudan çizilen Mermaid diyagramları.
- PDF, Word, HTML, EPUB ve LaTeX olarak dışa aktarma.
- Kendi sisteminizin yazım denetimi, kendi dillerinizde.
- Markdown ile yazılan, [Marp](https://marp.app/) tarzında basit slaytlar.
- Zaten sahip olduğunuz yapay zekâ aracını (Claude Code, Codex, Gemini CLI ya da Ollama gibi) kullanan bir asistan, doğrudan masaüstü uygulamasının içinde. Washi'nin kendine ait bir yapay zekâ hizmeti yok.
- Dikkatinizi dağıtacak pek bir şey yok: neredeyse her şeyin bir klavye kısayolu var, odak modu ve daktilo modu var, metin boyutu tek tuşla değişiyor.
- Açık ve koyu renk düzenleri ile kendi temalarınız.
- Elle kaydedilecek bir şey yok. Yazmaya başlayın; siz diskte bir yer verene kadar not uygulamada zaten saklanır, tıpkı Sublime Text'teki gibi.
- Notlarınızı birden fazla cihazda bulundurmanın üç yolu:
  - bir notu cihazınızdaki herhangi bir uygulamayla gönderin;
  - klasörü iCloud Drive, Dropbox, OneDrive ya da başka bir klasör eşitleme hizmetinde tutun;
  - Git ile eşitleyin. Git, telefon ve tablet uygulamalarına yerleşiktir. Bilgisayarda Washi, sizdeki Git'i uygulama içindeki bir yardımcıyla kullanır.
- Üzerinde çalışılıyor: katlanabilir iPhone Duo için bir yerleşim.

Her şey [kullanım kılavuzunda](/docs/) adım adım anlatılıyor.

## Nasıl yapıldı {#how}

Washi, Rust ile yazıldı ve arayüzünü [Zed](https://zed.dev/) düzenleyicisinin arkasındaki çatı olan [GPUI](https://www.gpui.rs/) ile kendisi çiziyor. İçinde bir web sayfası yok: hızlı açılıyor ve hafif kalıyor.

Tek bir kod tabanı beş platformun hepsine hizmet ediyor. GPUI, Mac, Windows ve Linux'ta çalışıyor; iPhone, iPad ve Android için Washi'nin kendi uyarlamaları var. Arayüz, bu site gibi, 34 dile çevrildi.

İlk satır 29 Kasım 2026'da yazıldı ve 1.0 sürümü aynı gün çıktı. İlk haftasında Washi'nin 14 sürümü oldu. Kodun çoğunu bir yapay zekâ kodlama asistanıyla birlikte yazdım: kendine saygısı olan her geliştirici bir gün kendi metin düzenleyicisini yazmak zorundadır, bu da benimki.

Her sürüm, beş platformun hepsi için GitHub'ın ücretsiz derleme makinelerinde derleniyor. Bu zaman aldığı için sürümler iki ila dört haftada bir çıkacak.

## Sırada ne var {#next}

- Daha küçük uygulamalar: derlemeler hâlâ çok fazla hata ayıklama bilgisi taşıyor.
- Büyük dosyaların daha hızlı açılması.
- Her platformda cilalama. Testlerimin çoğunu Mac ve iPhone'da yapıyorum; Windows, Linux ve Android çalışıyor ama daha fazla ilgiye ihtiyaçları var.
- Genel olarak, küçük ayrıntılarda daha iyi bir his.
- Her platformda daha fazla otomatik test.

## Teşekkürler {#thanks}

Zed ekibi ve topluluğu ile onların GPUI'si olmasaydı Washi olmazdı. Washi ayrıca PDF ve slaytlar için [Typst](https://typst.app/), formüller için RaTeX, Mermaid için merman, metin için cosmic-text, kod vurgulama için syntect ve tree-sitter, telefonlarda Git için libgit2, EPUB ve LaTeX için [Pandoc](https://pandoc.org/) ve daha birçok açık kaynak projeye dayanıyor.

## Katılın {#join}

Bu yaklaşım size yakın geliyorsa hoş geldiniz. Washi'yi kullanın, [sorunları ve fikirleri bildirin](https://github.com/alexrett/washi/issues) ve değişikliklerinizi [GitHub'da](https://github.com/alexrett/washi) gönderin. Metin yazmak her cihazda rahat ve ücretsiz olmalı.
