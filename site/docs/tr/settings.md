---
title: Washi ayarları: her seçenek örneklerle açıklandı
description: Tüm Washi ayarları, varsayılanları ve etkileri: tema, fontlar, metin boyutu, sütun genişliği, yazma yardımı, tırnaklar, slaytlar, asistan ve dosyalar.
nav: Ayarlar
h1: Ayarlar
lead: Washi ayarlarındaki her seçenek, başlangıçtaki değeri ve neyi değiştirdiği.
---

Ayarlar'ı <kbd>cmd-,</kbd> ile ya da Mac'te Washi menüsünden, Windows ve Linux'ta ☰ menüsünden açın. Değişiklikler hemen uygulanır; Kaydet düğmesi yoktur. Ayarlar'ın iki sayfası vardır: burada anlatılan **Genel** ve [Klavye kısayolları](/docs/shortcuts/#change-a-shortcut) sayfasında anlatılan **Kestirmeler**.

## Görünüm {#appearance}

| Ayar | Varsayılan | Ne yapar |
|---|---|---|
| Tema | Sistem | **Sistem**, bilgisayarınızın açık veya koyu modunu izler. **Açık** ve **Koyu** birini sabitler. themes klasöründeki özel temalar da burada görünür. |
| Dil | Sistem | Menülerin ve iletilerin dili. Washi 34 dil konuşur. |

<kbd>cmd-shift-l</kbd> istediğiniz zaman açık ve koyu arasında geçiş yapar. Kendi temanızı yapmak için [Özel temalar](/docs/views/#custom-themes) sayfasına bakın.

## Metin {#text}

| Ayar | Varsayılan | Ne yapar |
|---|---|---|
| Metin Fontu | Sistem | Notun metninin fontu. Bilgisayarda yüklü herhangi bir font. |
| Kod Fontu | Sistem Eş Aralıklı | Kod blokları, satır içi kod ve kaynak modunun fontu. |
| Metin Boyutu | 16 | %100 yakınlaştırmada punto cinsinden metin boyutu, 10 ile 32 arası. |
| Sütun Genişliği | 48 | Metin sütununun em cinsinden genişliği, 30 ile 120 arası. Bir em yaklaşık iki karakter alır, yani 48 bir satıra yaklaşık 96 karakter sığdırır. |

Örnek: Metin Boyutu 18 ve Sütun Genişliği 40 ile metin daha büyük, satırlar daha kısa olur; bu da büyük ekranda okumayı kolaylaştırır. Yakınlaştırma (<kbd>cmd-=</kbd>, <kbd>cmd--</kbd>, <kbd>cmd-0</kbd>) bu ayarları değiştirmeden notun boyutunu geçici olarak değiştirir.

## Yazma {#typing}

| Ayar | Varsayılan | Ne yapar | Örnek |
|---|---|---|---|
| Kod bloklarında satır numaraları | Kapalı | Her kod bloğunun satırlarını numaralandırır. | |
| Üst simge ^x^ | Açık | İki şapka işareti arasındaki metin yukarıda çizilir. Dışa aktarımlar onu `<sup>` olarak yazar. | `x^2^` → x² |
| Alt simge ~x~ | Kapalı | Tek tildeler arasındaki metin aşağıda çizilir. GitHub tek bir `~` işaretini üstü çizili olarak okuduğu için başta kapalıdır. | `H~2~O` → H₂O |
| Parantezleri ve tırnakları kapat | Açık | Açılış parantezi veya tırnağı yazınca kapanışı eklenir. Metin seçiliyse onu sarar; `*`, `` ` `` ve `~` ise biçimlendirir. | `(` → `()` |
| Akıllı noktalama | Açık | Daktilo işaretlerini tipografik işaretlere çevirir. Kodun içinde asla. | `--` → —, `...` → …, `it's` → it’s |
| Tırnak işaretleri | Dile göre | Akıllı noktalamanın yazdığı tırnaklar. | aşağıya bakın |
| Emoji kısa kodları | Açık | İki nokta üst üste arasındaki kodu emojiye çevirir ve siz yazarken bir liste sunar. | `:tada:` → 🎉 |
| Yazımı denetle | Açık | Yanlış yazılan sözcüklerin altını kırmızı noktalarla çizer. Öneriler, **Yazımı Öğren** veya **Yazımı Yok Say** için sözcüğe sağ tıklayın. | |

### Tırnak işaretleri {#quotes}

| Seçim | `"quote"` yazınca çıkan |
|---|---|
| Dile göre | aşağıdaki listeye göre Washi'nin dilinin işaretleri |
| “ ” | “quote” |
| « » | «quote» |
| „ “ | „quote“ |
| Düz | "quote", değişmeden |

**Dile göre**, notun dilini değil, Washi menülerinin dilini (Ayarlar → Dil) izler. Rusça, Ukraynaca, Fransızca, İspanyolca, İtalyanca, Portekizce, Katalanca, Yunanca, Norveççe, Arapça, Farsça ve Vietnamca « » alır. Almanca, Çekçe, Slovakça, Lehçe, Rumence, Hırvatça, Macarca, Danca, Bulgarca ve Litvanca „ “ alır. Diğer tüm diller “ ” alır.

### Yazım sözlükleri {#spelling-dictionaries}

- **macOS** Mac'in kendi sözlüklerini kullanır. Öğrettiğiniz sözcükler diğer Mac uygulamalarıyla paylaşılır.
- **Windows**, Windows Ayarları'nda eklenen diller için Windows'un kendi yazım denetleyicilerini kullanır.
- **Linux**, `/usr/share/hunspell` ve benzeri klasörlerdeki Hunspell sözlüklerini kullanır. Dilleriniz için olanları kurun, örneğin `sudo apt install hunspell-de-de` veya `sudo dnf install hunspell-de`.

Her yazı sistemi kendi dilinde denetlenir, yani tek bir notta Rusça ve İngilizce birlikte denetlenir.

## Slaytlar {#slides}

Her slayt gösterisi için varsayılanlar. Sununun ön bilgisindeki (front matter) kendi ayarları önceliklidir. Bkz. [Slaytlar](/docs/slides/).

| Ayar | Varsayılan | Ne yapar |
|---|---|---|
| Tema | Klasik | **Klasik**, **Sıcak (Gaia)** veya **Ortalı (Uncover)**: Marp'ın üç teması. |
| Koyu slaytlar | Kapalı | Koyu slaytlarda açık renkli metin. `invert` sınıfına sahip bir slayt bu durumda açık olur. |
| Boyut | 16:9 | 16:9 veya 4:3. |
| Slayt yazı tipi | Metinle aynı | Yalnızca slaytlar için bir font. |
| Slayt numaraları | Açık | Her slaytın köşesinde numara. |
| Üst bilgi | boş | Her slaytın üstündeki metin. `{title}` notun adıyla değiştirilir. |
| Alt bilgi | boş | Her slaytın altındaki metin; `{title}` üst bilgideki gibi çalışır. |

Örnek: `Q4 review.md` adlı bir notta `{title} · ACME` alt bilgisi her slaytta “Q4 review · ACME” gösterir.

## Asistan {#assistant}

| Ayar | Varsayılan | Ne yapar |
|---|---|---|
| Asistan | Otomatik | Kullanılacak yapay zekâ aracı: Claude Code, Codex, Gemini CLI veya Ollama. **Otomatik**, bilgisayarda bulunan ilkini alır. |
| … Modeli | boş | O araç için bir model adı. Boşsa aracın kendi varsayılanı kullanılır. |

Metniniz yalnızca seçtiğiniz araca gider. Bkz. [Asistan](/docs/assistant/).

## Dosyalar {#files}

| Ayar | Ne yapar |
|---|---|
| Markdown dosyaları | Washi'nin `.md` dosyalarını çift tıklayınca açıp açmadığını gösterir ve onu varsayılan uygulama yapan bir düğme sunar. Washi'nin bunu denetleyebildiği sistemlerde gösterilir. |
| Pandoc | Pandoc'un yüklü olup olmadığını gösterir ve indirmek için bir düğme sunar. Pandoc yalnızca EPUB, LaTeX, OpenDocument ve RTF'ye dışa aktarmak için gerekir. |

## Veri klasörü {#data-folder}

Ayarlar, kısayollar, özel temalar ve kaydedilmemiş sekmeler tek bir klasörde tutulur:

| Sistem | Klasör |
|---|---|
| macOS | `~/Library/Application Support/dev.malikov.washi` |
| Windows | `%APPDATA%\dev.malikov.washi` |
| Linux | `~/.local/share/dev.malikov.washi` |

İçinde:

- `settings.json`: bu sayfadaki ayarlar.
- `keymap.json`: kendi kısayollarınız. Bkz. [keymap.json](/docs/shortcuts/#keymapjson).
- `themes/`: özel temalar.

Varsayılan ayarlarla baştan başlamak için Washi'den çıkın ve `settings.json` dosyasını silin. Dosya okunamazsa Washi varsayılanlarla başlar ve bozuk dosyayı `settings.json.bad` olarak saklar.

### settings.json {#settingsjson}

Dosya, Washi kapalıyken elle düzenlenebilir. Her anahtar isteğe bağlıdır:

```json
{
  "theme": "dark",
  "font_family": "Georgia",
  "mono_font_family": "JetBrains Mono",
  "font_size": 18,
  "content_width": 40,
  "language": "en",
  "auto_pair": true,
  "smart_punctuation": true,
  "quotes": "curly",
  "emoji_shortcodes": true,
  "spell_check": true,
  "code_line_numbers": false,
  "superscript": true,
  "subscript": false,
  "ai_provider": null,
  "ai_models": { "claude": "sonnet" },
  "offer_default_app": true,
  "slides": {
    "theme": "gaia",
    "dark": false,
    "size": "16:9",
    "paginate": true,
    "header": "",
    "footer": "{title}",
    "font_family": null
  }
}
```

- `theme`: `"system"`, `"light"`, `"dark"` ya da bir özel temanın adı.
- `quotes`: `"auto"`, `"curly"`, `"guillemets"`, `"low"` veya `"straight"`.
- `font_family`, `mono_font_family`, `language`, `ai_provider`: `null`, sistemin seçimi veya Otomatik anlamına gelir.
- `offer_default_app`: `false`, Markdown dosyalarını Washi ile açmayı öneren şeridi gizler.

### Test için ayrı ayarlar {#separate-settings-for-testing}

Washi'yi kendi ayarları ve kaydedilmemiş sekmeleriyle ayrı çalıştırmak için `WASHI_SESSION_DIR` ortam değişkenini başka bir klasöre ayarlayın; örneğin kendi ayarlarınıza dokunmadan yeni bir sürümü denemek için:

```bash
WASHI_SESSION_DIR=/tmp/washi-test /Applications/Washi.app/Contents/MacOS/washi
```
