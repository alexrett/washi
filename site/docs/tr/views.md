---
title: Washi görünümleri: kaynak, odak ve daktilo modları, temalar
description: Washi'de kaynak modu, odak modu, daktilo modu, kenar çubuğu, yakınlaştırma ve durum çubuğu nasıl çalışır ve özel bir renk teması nasıl yapılır.
nav: Görünümler ve temalar
h1: Görünümler ve temalar
lead: Bir nota bakmanın yolları: biçimlendirilmiş ya da ham, çevresindeki her şeyle ya da hiçbir şey olmadan, açık ya da koyu.
---

## Pencere {#the-window}

- Üstte **sekmeler**: açık her not için bir tane.
- Solda üç sekmeli **kenar çubuğu**: **Dosyalar** (<kbd>cmd-shift-1</kbd>), **Ana Hat** (<kbd>cmd-shift-2</kbd>) ve **Ara** (<kbd>cmd-shift-f</kbd>). <kbd>cmd-\</kbd> onu gösterir veya gizler. Genişliğini değiştirmek için kenarını sürükleyin.
- Ortada, [Sütun Genişliği](/docs/settings/#text) ayarı kadar geniş bir sütunda **not**.
- Altta **durum çubuğu**: notun kaydedilip kaydedilmediği, sözcük, karakter ve cümle sayısı ile okuma süresi; ayrıca kaynak modu, daktilo modu, tema ve asistan düğmeleri.
- Açıkken sağda **asistan** (<kbd>cmd-shift-a</kbd>).

## Kaynak modu {#source-mode}

<kbd>cmd-/</kbd> notu ham Markdown olarak, her `#`, `*` ve `|` görünür şekilde gösterir. Biçimlendirilmiş görünüme dönmek için tekrar basın. Bu mod açıkken durum çubuğunda **kaynak** yazar.

Kaynak modu sekmeye özeldir: diğer notlar biçimlendirilmiş kalır. Biçimlendirme kısayolları ve Biçim menüsü yalnızca biçimlendirilmiş görünümde çalışır.

HTML, JSON veya kaynak kodu gibi Markdown olmayan dosyalar her zaman kaynak modunda açılır. Washi onları asla Markdown olarak yeniden yazmaz.

## Daktilo modu {#typewriter-mode}

<kbd>f9</kbd> daktilo modunu açar ve kapatır. Görüntü → Daktilo Modu'nda ve durum çubuğundaki bir düğmede de bulunur.

Daktilo modunda:

- yazdığınız satır, daktilodaki gibi pencerenin ortasında kalır;
- sekmeler, kenar çubuğu, durum çubuğu ve asistan gizlenir, yalnızca metin kalır.

> **Her şeyi geri getirmek için Esc'ye basın** (ya da tekrar F9'a). Pencerenin sağ üst köşesindeki soluk düğmeye de tıklayabilir ya da sayfaya sağ tıklayıp **Daktilo Modundan Çık** komutunu seçebilirsiniz.

## Odak modu {#focus-mode}

<kbd>f8</kbd> yazdığınız paragraf dışındaki tüm paragrafları soluklaştırır. Geri kalanını geri getirmek için tekrar basın. Görüntü → Odak Modu'nda da bulunur.

Odak modu ve daktilo modu birlikte çalışır: ortada tek bir parlak paragraf olan ve başka hiçbir şey olmayan bir sayfa için ikisini birden açın.

## Yakınlaştırma {#zoom}

| İşlem | Kısayol |
|---|---|
| Büyüt | <kbd>cmd-=</kbd> |
| Küçült | <kbd>cmd--</kbd> |
| Gerçek Boyut | <kbd>cmd-0</kbd> |

Yakınlaştırma yalnızca notu değiştirir: sekmeler ve kenar çubuğu boyutlarını korur. Kalıcı bir değişiklik için [Metin Boyutu](/docs/settings/#text) ayarını değiştirin.

## Açık ve koyu {#light-and-dark}

<kbd>cmd-shift-l</kbd> ya da durum çubuğundaki güneş ve ay düğmesi açık ve koyu tema arasında geçiş yapar. Sistemi izlemek ya da hep birini kullanmak için Ayarlar → Tema'dan seçin.

## Özel temalar {#custom-themes}

Tema, [veri klasörünün](/docs/settings/#data-folder) `themes` klasöründeki bir JSON dosyasıdır. Washi bu klasörü çalışırken okur: oraya bir dosya kaydedin, temaları Ayarlar → Tema'da görünsün.

Kaynak kodundaki örnekten başlayın: [`assets/themes/washi.json`](https://github.com/alexrett/washi/blob/main/assets/themes/washi.json). Bir dosya bir tema kümesi içerir:

```json
{
  "name": "Paper",
  "author": "You",
  "themes": [
    {
      "name": "Paper Light",
      "mode": "light",
      "colors": {
        "background": "#FBF8F1",
        "foreground": "#2B2A27",
        "caret": "#C2410C",
        "selection.background": "#C2410C33",
        "link.foreground": "#C2410C",
        "border": "#E7E1D4",
        "sidebar.background": "#F3EEE3"
      }
    }
  ]
}
```

- `mode`, `light` veya `dark` olur.
- `colors` onaltılık renkler alır; `#C2410C33` gibi sekiz haneli bir renk yarı saydamdır.
- Belirtmediğiniz renkler o modun varsayılan renklerini alır.
- Örnek dosya, `title_bar.background`'dan `primary.background`'a kadar tüm renk adlarını listeler.

## Yazım {#spelling}

Yanlış yazılan sözcüklerde kırmızı noktalar olur. Öneriler, **Yazımı Öğren** veya **Yazımı Yok Say** için sözcüğe sağ tıklayın. Kapatmak için Ayarlar → [Yazımı denetle](/docs/settings/#typing) seçeneğini kapatın.
