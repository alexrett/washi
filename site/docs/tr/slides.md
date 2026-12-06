---
title: Washi'de Markdown'dan slayt hazırlayın
description: Herhangi bir Washi notunu slayt gösterisi olarak oynatın: Marp sözdizimiyle slayt sonları, düzenler, temalar, resimler, sütunlar, konuşmacı notları ve PDF.
nav: Slaytlar
h1: Slaytlar
lead: Her not bir slayt gösterisi olarak oynatılabilir. Markdown ile yazın, bir tuşa basın ve sunun.
---

## Bir notu slayt olarak oynatın {#play-a-note-as-slides}

Görüntü → Slayt gösterisini oynat (<kbd>cmd-alt-p</kbd>). Gösteri sırasında:

| Tuşlar | İşlem |
|---|---|
| <kbd>right</kbd> veya <kbd>space</kbd> | Sonraki slayt |
| <kbd>left</kbd> | Önceki slayt |
| <kbd>n</kbd> | Konuşmacı notlarını göster veya gizle |
| <kbd>escape</kbd> | Gösteriyi bitir |

Dosya → Dışa Aktar → Slaytlar (PDF)… sunuyu sayfa başına bir slayt olacak şekilde PDF olarak kaydeder.

## Slaytlar nerede başlar {#where-slides-start}

- Kendi satırındaki `---` yeni bir slayt başlatır.
- Hiç `---` içermeyen bir not, her `#` ve `##` başlığı için bir slayt alır; böylece sıradan bir not olduğu gibi slayt olarak oynatılır.
- Slayta sığmayan metin küçültülür.

```markdown
# 4. çeyrek değerlendirmesi

Satışlar ve planlar

---

## İyi gidenler

- İki yeni pazar
- Kayıp oranı %2'ye düştü
```

## Bir şablondan başlayın {#start-from-a-template}

- Dosya → **Yeni sunu** tüm düzenleri gösteren bir sunu açar. Metni değiştirin ve ihtiyacınız olanı tutun.
- Biçim → **Slayt** imlecin olduğu yere bir düzen ekler: Başlık slaytı, Madde işaretleri, İki sütun, Solda resim, Sağda resim, Bölüm veya Konuşmacı notu.
- [Asistanın](/docs/assistant/) **Slayta dönüştür** işlemi bir notu veya seçimi sunuya dönüştürür.

## Yönergeler {#directives}

Slaytlar [Marp](https://marp.app) sözdizimini kullanır. Tüm sunu için ayarlar notun başındaki ön bilgiye (front matter) yazılır:

```markdown
---
theme: gaia
paginate: true
footer: 4. çeyrek değerlendirmesi
---
```

| Yönerge | Değerler | Ne yapar |
|---|---|---|
| `theme` | `default`, `gaia`, `uncover` | Sununun görünümü |
| `paginate` | `true`, `false` | Slayt numaraları |
| `size` | `16:9`, `4:3` | Slaytların biçimi |
| `header`, `footer` | herhangi bir metin | Her slayttaki metin |
| `headingDivider` | `1` ile `6` arası | Bu düzeydeki veya daha üst her başlıkta yeni slayt başlatır |
| `backgroundColor`, `color` | bir CSS rengi | Slaytların ve metnin renkleri |
| `class` | `lead`, `invert`, `columns` | Slaytlar için bir düzen |

## Düzenler {#layouts}

Bir sınıf tek bir slaytın düzenini değiştirir. Onu slayttaki bir HTML yorumuna yazın:

```markdown
<!-- _class: lead -->
# Teşekkürler!
```

- `lead` slaytı ortalar: başlıklar ve bölüm geçişleri için uygundur.
- `invert` açık ve koyuyu yer değiştirir.
- `columns` her alt başlığı veya bloğu kendi sütununa koyar.

Alt çizgili `<!-- _class: … -->` yalnızca bu slayta uygulanır. Alt çizgisiz `<!-- class: … -->` bu slayta ve sonraki tüm slaytlara uygulanır.

## Resimler {#pictures}

| Yazdığınız | Elde ettiğiniz |
|---|---|
| `![bg](photo.jpg)` | Resim, metnin arkasında slaytı doldurur |
| `![bg contain](photo.jpg)` | Resmin tamamı slayta sığar |
| `![bg left:40%](photo.jpg)` | Resim soldaki %40'ı doldurur, metin sağda durur |
| `![bg right](photo.jpg)` | Resim sağ yarıda |
| `![bg vertical](a.jpg)` | Birden çok arka plan yan yana değil, yukarıdan aşağıya dizilir |
| `![w:300](chart.png)` | 300 piksel genişliğinde resim |

## Konuşmacı notları {#speaker-notes}

Diğer tüm HTML yorumları konuşmacı notudur. Slaytta gösterilmezler; okumak için gösteri sırasında <kbd>n</kbd> tuşuna basın.

```markdown
## Fiyatlandırma

- Her platformda ücretsiz

<!-- Açık kaynak olduğunu hatırlat. -->
```

## Her sunu için varsayılanlar {#defaults-for-every-deck}

Ayarlar → Slaytlar, kendi ayarlarını belirtmeyen sunular için temayı, koyu slaytları, boyutu, fontu, slayt numaralarını, üst bilgiyi ve alt bilgiyi belirler. Üst veya alt bilgideki `{title}` notun adıyla değiştirilir. Bkz. [Ayarlar](/docs/settings/#slides).
