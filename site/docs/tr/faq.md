---
title: Washi sorular ve yanıtlar: hızlı çözümler ve nasıl yapılır
description: Washi için hızlı yanıtlar: daktilo veya odak modundan çıkma, kenar çubuğunu geri getirme, ham Markdown, biçimi geri alma, dosyalar, eşitleme, dışa aktarma.
nav: Sorular ve yanıtlar
h1: Sorular ve yanıtlar
lead: En çok sorulanlara kısa yanıtlar. Kısayollar sisteminize göre gösterilir.
faq: true
---

## Bir şey kayboldu {#something-disappeared}

### Sekmeler, kenar çubuğu ve durum çubuğu kayboldu. Nasıl geri getiririm? {#the-tabs-sidebar-and-status-bar-are-gone-how-do-i-get-them-back}

Daktilo modundasınız. Çıkmak için <kbd>escape</kbd> veya <kbd>f9</kbd> tuşuna basın ya da pencerenin sağ üst köşesindeki soluk düğmeye tıklayın. Bkz. [Daktilo modu](/docs/views/#typewriter-mode).

### Bir paragraf dışında her şey soluk. Bunu nasıl geri alırım? {#everything-except-one-paragraph-is-faded-how-do-i-undo-that}

Bu odak modudur. <kbd>f8</kbd> tuşuna basın ya da Görüntü → Odak Modu'nu seçin.

### Kenar çubuğu kayboldu. Nasıl yeniden gösteririm? {#the-sidebar-is-gone-how-do-i-show-it-again}

<kbd>cmd-\</kbd> tuşlarına basın ya da Görüntü → Kenar Çubuğunu Göster veya Gizle'yi seçin. Sekmeler de kaybolduysa önce <kbd>escape</kbd> tuşuna basın.

### Biçimlendirme yerine `#`, `**` ve `|` görüyorum. Nasıl geri dönerim? {#i-see-and-instead-of-formatting-how-do-i-go-back}

Not kaynak modunda. Yeniden biçimlendirilmiş görmek için <kbd>cmd-/</kbd> tuşlarına basın. `.txt`, `.json` veya `.html` gibi Markdown olmayan dosyalar her zaman kaynak olarak açılır.

### Metin birden çok büyüdü ya da çok küçüldü. {#the-text-suddenly-got-very-big-or-very-small}

Gerçek boyuta dönmek için <kbd>cmd-0</kbd> tuşlarına basın. Boyutu kalıcı olarak değiştirmek için Ayarlar → Metin Boyutu'nu kullanın.

### Asistan paneli önümde duruyor. {#the-assistant-panel-is-in-the-way}

Gizlemek için <kbd>cmd-shift-a</kbd> tuşlarına basın.

## Yazma {#writing}

### `**` veya `#` yazdım ve bunu biçimlendirme değil, metin olarak tutmak istiyorum. {#i-typed-or-and-want-to-keep-it-as-text-not-formatting}

Biçimlendirmeye dönüştükten hemen sonra <kbd>cmd-z</kbd> tuşlarına basın: tek bir geri alma tam olarak yazdığınızı geri getirir.

### Kod bloğundan nasıl çıkarım? {#how-do-i-get-out-of-a-code-block}

Bloğun boş son satırında <kbd>enter</kbd> tuşuna ya da notun sonunda aşağı ok tuşuna basın.

### Tablodan nasıl çıkarım? {#how-do-i-get-out-of-a-table}

<kbd>cmd-enter</kbd> tuşlarına basın. İmleç tablodan sonraki satıra geçer.

### Bir listeyi nasıl bitiririm? {#how-do-i-end-a-list}

Boş bir öğede <kbd>enter</kbd> tuşuna basın.

### Yeni paragraf açmadan nasıl satır atlarım? {#how-do-i-make-a-line-break-without-a-new-paragraph}

<kbd>shift-enter</kbd> tuşlarına basın.

### Bir başlığı nasıl yeniden normal metne çeviririm? {#how-do-i-turn-a-heading-back-into-normal-text}

<kbd>cmd-alt-0</kbd> tuşlarına basın ya da Biçim → Paragraf'ı seçin.

### Ben yazarken tireler ve tırnaklar değişiyor. Bunu nasıl durdururum? {#dashes-and-quotes-change-as-i-type-how-do-i-stop-it}

Ayarlar → **Akıllı noktalama**'yı kapatın. Açık tutup yalnızca tırnak işaretlerini değiştirmek için Ayarlar → **Tırnak işaretleri**'ni kullanın. Bir değişiklikten hemen sonra <kbd>cmd-z</kbd> onu yalnızca o yerde geri alır.

### Yazdığım parantez ikinci bir parantez ekliyor. Bunu nasıl durdururum? {#a-bracket-i-type-adds-a-second-one-how-do-i-stop-it}

Ayarlar → **Parantezleri ve tırnakları kapat**'ı kapatın.

### `H~2~O` üstü çizili ya da düz metin olarak görünüyor. Alt simgeyi nasıl elde ederim? {#h2o-shows-as-strikethrough-or-as-plain-text-how-do-i-get-subscript}

Ayarlar → **Alt simge ~x~**'i açın. GitHub tek bir `~` işaretini üstü çizili olarak okuduğu için başta kapalıdır.

### Biçimlendirme olmadan nasıl yapıştırırım? {#how-do-i-paste-without-formatting}

<kbd>cmd-shift-v</kbd> tuşlarına basın.

### Sözcüklerin altı kırmızı çiziliyor. Yazım denetimini nasıl kapatırım? {#words-are-underlined-in-red-how-do-i-turn-off-spell-checking}

Ayarlar → **Yazımı denetle**'yi kapatın. Tek bir sözcüğü kabul etmek için sözcüğe sağ tıklayın ve **Yazımı Öğren**'i seçin.

### Linux'ta yazım denetimi çalışmıyor. {#spell-checking-doesnt-work-on-linux}

Washi sistemin Hunspell sözlüklerini kullanır. Dilleriniz için olanları kurun, örneğin `sudo apt install hunspell-en-us hunspell-ru`, ve Washi'yi yeniden başlatın.

## Dosyalar {#files}

### Notlarım nereye kaydediliyor? {#where-are-my-notes-saved}

Onları nereye kaydederseniz oraya: Washi kendi klasörlerinizdeki sıradan `.md` dosyalarıyla çalışır. Yeni bir not, <kbd>cmd-s</kbd> tuşlarına ilk bastığınızda bir konum sorar. Notlar asla gizli bir veritabanında tutulmaz.

### Kaydetmeden çıktım. Metnim kayboldu mu? {#i-quit-without-saving-is-my-text-lost}

Hayır. Kaydedilmemiş sekmeler saklanır ve Washi bir sonraki açılışında, bir çökmeden sonra bile geri gelir.

### Ben notu açıkken not diskte değişti. Şimdi ne olacak? {#a-note-changed-on-disk-while-i-had-it-open-what-now}

Kaydedilmemiş düzenlemeniz yoksa Washi yeni sürümü kendisi yükler. Varsa bir şerit seçim yapmanızı ister: **Diskten yükle** diskteki dosyayı alır, **Benim sürümümü koru** düzenlemelerinizi tutar.

### Washi'nin Markdown dosyalarını çift tıklayınca açmasını nasıl sağlarım? {#how-do-i-make-washi-open-markdown-files-on-double-click}

Bunu öneren şeritte **Varsayılan yap**'a tıklayın ya da Ayarlar → Dosyalar → Markdown dosyaları'na gidin.

### Bir nota bıraktığım resimler nereye gider? {#where-do-pictures-go-when-i-drop-them-into-a-note}

Notun yanındaki `assets` klasörüne gider ve notta bir bağlantı oluşur. Notunuz ve resimleri bir arada kalır.

### Nerede olduğunu hatırlamadığım bir notu nasıl bulurum? {#how-do-i-find-a-note-when-i-dont-remember-where-it-is}

Klasörünü kenar çubuğunda açın, ardından ada göre bulmak için <kbd>cmd-p</kbd>, tüm notların metninde aramak için <kbd>cmd-shift-f</kbd> tuşlarına basın.

### Ayarlar ve kısayollar nerede saklanıyor? {#where-are-the-settings-and-shortcuts-stored}

Veri klasöründe: Mac'te `~/Library/Application Support/dev.malikov.washi`, Windows'ta `%APPDATA%\dev.malikov.washi` ve Linux'ta `~/.local/share/dev.malikov.washi`. Bkz. [Veri klasörü](/docs/settings/#data-folder).

### Tüm ayarları nasıl sıfırlarım? {#how-do-i-reset-all-settings}

Washi'den çıkın, veri klasöründeki `settings.json` dosyasını silin ve Washi'yi yeniden başlatın. Yalnızca kısayolları sıfırlamak için Ayarlar'ın Kısayollar sayfasındaki **Tümünü Sıfırla**'yı kullanın.

## Kısayollar {#shortcuts}

### Bir kısayolu nasıl değiştiririm? {#how-do-i-change-a-shortcut}

Ayarlar → Kısayollar'da komutu bulun, **Değiştir**'e tıklayın ve yeni tuşlara basın. Bkz. [Kısayol değiştirme](/docs/shortcuts/#change-a-shortcut).

### Bir kısayol çalışmıyor. {#a-shortcut-doesnt-work}

Başka bir uygulama onu önce yakalıyor olabilir ya da Washi'nin bir komutu aynı tuşları kullanıyor olabilir: Ayarlar → Kısayollar bu tür tuşlar için “Bunu da kullanan” bilgisini gösterir. Biçimlendirme kısayolları kaynak modunda çalışmaz; çıkmak için <kbd>cmd-/</kbd> tuşlarına basın.

### F8 ve F9 klavyemde çalışmıyor. {#f8-and-f9-dont-work-on-my-keyboard}

Birçok dizüstü bilgisayarda F tuşları parlaklığı ve sesi denetler. Onlara basarken Fn tuşunu basılı tutun ya da Ayarlar → Kısayollar'da Daktilo Modu ve Odak Modu komutlarına başka tuşlar atayın. Daktilo modundan çıkmak için <kbd>escape</kbd> de işe yarar.

## Eşitleme ve Git {#sync-and-git}

### Aynı notları bilgisayarımda ve telefonumda nasıl kullanırım? {#how-do-i-use-the-same-notes-on-my-computer-and-my-phone}

Onları bir Git deposunda tutup [Git eşitlemesini](/docs/git/) kullanın ya da Apple cihazları arasında iCloud Drive'da tutun.

### “Git yüklü değil”. Ne yapmalıyım? {#git-isnt-installed-what-do-i-do}

Git'i kurun: Mac'te Terminal'de `xcode-select --install` komutunu çalıştırın, Windows'ta Git for Windows'u kurun, Linux'ta `git` paketini kurun.

### “Git uzak depoya giriş yapamadı”. Ne yapmalıyım? {#git-couldnt-sign-in-to-the-remote-what-do-i-do}

Bu bilgisayardaki Git'in depoya henüz erişimi yok. Bir kez terminalde oturum açın, örneğin `gh auth login` ve `gh auth setup-git` ile, ya da bir SSH anahtarı ayarlayın. Bkz. [Oturum açma](/docs/git/#signing-in).

### Pull çakışmalar yüzünden durdu. {#pull-stopped-with-conflicts}

`!` ile işaretli notları açın, `<<<<<<<` ve `>>>>>>>` satırları arasında istediğiniz metni tutun, işaret satırlarını silin, kaydedin ve **Devam Et**'e basın. **İptal Et** pull işlemini iptal eder.

### Telefonum “(conflict …)” adlı bir dosya oluşturdu. {#my-phone-made-a-file-called-conflict}

Not, cihazlar eşitlenmeden önce iki cihazda değişti. Sizin sürümünüz yerinde kaldı, diğeri yanına kaydedildi. İkisini karşılaştırın, istediğinizi tutun ve kopyayı silin.

## Dışa aktarma ve slaytlar {#export-and-slides}

### EPUB'a dışa aktarma bir şey indirmek istiyor. {#export-to-epub-asks-to-download-something}

EPUB, LaTeX, OpenDocument ve RTF için yaklaşık 40 MB'lık ücretsiz bir dönüştürücü olan Pandoc gerekir. Washi onu bir kez indirir ve saklar. PDF, Word ve HTML için gerekmez.

### Nasıl yazdırırım? {#how-do-i-print}

Dosya → Yazdır. Windows ve Linux'ta not, sistemin görüntüleyicisinde PDF olarak açılır ve oradan yazdırırsınız.

### Bir notu nasıl slayta dönüştürürüm? {#how-do-i-turn-a-note-into-slides}

Görüntü → Slayt gösterisini oynat (<kbd>cmd-alt-p</kbd>). `---` içeren satırlar slaytları ayırır; bunlar yoksa her `#` ve `##` başlığı yeni bir slayt başlatır. Bkz. [Slaytlar](/docs/slides/).

### Slayt gösterisi sırasında konuşmacı notlarımı nasıl görürüm? {#how-do-i-see-my-speaker-notes-during-a-slideshow}

<kbd>n</kbd> tuşuna basın. Konuşmacı notları bir slayttaki HTML yorumlarıdır: `<!-- like this -->`.

## Asistan {#assistant}

### Asistan, hiç asistan bulunamadığını söylüyor. {#the-assistant-says-no-assistant-was-found}

Claude Code, Codex, Gemini CLI veya Ollama'dan birini kurup oturum açın, ardından Washi'yi yeniden açın. Bkz. [Asistan](/docs/assistant/).

### Washi notlarımı bir yere gönderiyor mu? {#does-washi-send-my-notes-anywhere}

Yalnızca asistanı kullanırsanız ve o zaman da yalnızca seçtiğiniz yapay zekâ aracına, kendi hesabınızla. Ollama ile hiçbir şey bilgisayardan çıkmaz. Washi'nin kendisinin sunucusu, hesabı veya izlemesi yoktur.

### Asistanın Değiştir düğmesi çalışmıyor. {#the-assistants-replace-button-doesnt-work}

Asistan çalışırken metin değişti ya da not kaynak modunda. Kaynak modundan çıkmak için <kbd>cmd-/</kbd> tuşlarına basın ya da yanıtı kopyalayıp kendiniz yapıştırın.
