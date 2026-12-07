---
title: Washi'de Markdown yazmak: örneklerle sözdizimi
description: Washi'de başlıklar, listeler, görevler, tablolar, kod, formüller, diyagramlar, bağlantılar, wiki bağlantıları, resimler, dipnotlar ve uyarılar için ne yazılır.
nav: Markdown ile yazmak
h1: Markdown ile yazmak
lead: Markdown yazın, Washi siz yazdıkça biçimlendirsin. Dosya Markdown'ı korur, böylece diğer tüm uygulamalar onu okuyabilir.
---

## Nasıl çalışır {#how-it-works}

Washi'nin ayrı bir önizlemesi yoktur. Bir satırın başına `## ` yazdığınızda satır hemen başlığa dönüşür. `**bold**` ifadesini kapattığınızda yıldızlar kaybolur ve sözcük kalınlaşır. Yıldızları gerçekten istiyorsanız tek bir <kbd>cmd-z</kbd> yazdığınız metni olduğu gibi geri getirir.

Hiç Markdown yazmadan kısayollarla ve Biçim menüsüyle de biçimlendirebilirsiniz. Ham Markdown'ı görmek ve düzenlemek için <kbd>cmd-/</kbd> ile [kaynak moduna](/docs/views/#source-mode) geçin.

## Metin {#text}

| Yazdığınız | Elde ettiğiniz | Ya da basın |
|---|---|---|
| `**bold**` | **kalın** | <kbd>cmd-b</kbd> |
| `*italic*` | *italik* | <kbd>cmd-i</kbd> |
| `~~struck~~` | üstü çizili | <kbd>cmd-shift-x</kbd> |
| iki yanda birer ters tırnak | `code` | <kbd>cmd-e</kbd> |
| `<mark>marked</mark>` | vurgulanmış | <kbd>cmd-shift-h</kbd> |
| `x^2^` | x² (üst simge) | |
| `H~2~O` | H₂O (alt simge, Ayarlar'da açıksa) | |
| `[Washi](https://washi.malikov.tech)` | bir bağlantı | <kbd>cmd-k</kbd> |

Metin seçiliyken `*`, `` ` `` veya `~` yazmak seçimi o işaretle sarar. Parantezler ve tırnaklar da seçimi sarar.

<kbd>shift-enter</kbd> aynı paragraf içinde yeni bir satır başlatır.

## Başlıklar {#headings}

Satırın başına bir ile altı arası `#` ve bir boşluk yazın:

```markdown
# Başlık 1
## Başlık 2
### Başlık 3
```

Ya da <kbd>cmd-1</kbd> ile <kbd>cmd-6</kbd> arasındaki tuşlara basın. <kbd>cmd-alt-0</kbd> başlığı yeniden normal metne çevirir. Başlıklar kenar çubuğundaki Ana Hat'ta (<kbd>cmd-shift-2</kbd>) görünür; oraya atlamak için birine tıklayın.

## Listeler ve görevler {#lists-and-tasks}

| Satır başına yazdığınız | Elde ettiğiniz |
|---|---|
| `- ` veya `* ` veya `+ ` | madde işaretli liste |
| `1. ` | numaralı liste |
| `[ ] ` veya `- [ ] ` | işaretlenmemiş görev |
| `[x] ` | işaretlenmiş görev |
| `> ` | alıntı |
| `---` ve <kbd>enter</kbd> | yatay çizgi |

- <kbd>tab</kbd> liste öğesini içeri alır, <kbd>shift-tab</kbd> geri dışarı çıkarır.
- Boş bir öğede <kbd>enter</kbd> listeyi bitirir.
- İşaretlemek için onay kutusuna tıklayın.
- Biçim menüsü kısayolları: madde işaretli liste <kbd>cmd-alt-u</kbd>, numaralı liste <kbd>cmd-alt-o</kbd>, görev listesi <kbd>cmd-alt-x</kbd>, alıntı <kbd>cmd-alt-q</kbd>.

## Uyarılar {#alerts}

GitHub tarzı uyarılar, ilk satırında etiket olan alıntılardır:

```markdown
> [!TIP]
> Daktilo modundan çıkmak için Esc'ye basın.
```

Etiketler `[!NOTE]`, `[!TIP]`, `[!IMPORTANT]`, `[!WARNING]` ve `[!CAUTION]`'dır. Her biri kendi renginde çizilir.

## Tablolar {#tables}

Bir başlık satırı yazın ve <kbd>enter</kbd> tuşuna basın:

```markdown
| Ad | Fiyat |
```

Washi bu başlıkla ve bir boş satırla bir tablo oluşturur. Ya da <kbd>cmd-alt-t</kbd> ile bir tablo ekleyin. Ardından:

- <kbd>tab</kbd> ve <kbd>shift-tab</kbd> hücreler arasında gezinir. Son hücrede <kbd>tab</kbd> bir satır ekler.
- <kbd>cmd-alt-up</kbd> ve <kbd>cmd-alt-down</kbd> üste veya alta satır ekler.
- <kbd>cmd-alt-left</kbd> ve <kbd>cmd-alt-right</kbd> sola veya sağa sütun ekler.
- <kbd>cmd-alt-backspace</kbd> satırı veya sütunu siler.
- Bir satırın yanındaki veya bir sütunun üstündeki tutamaç bir menü açar: ekleme, silme ve sütun hizalaması.
- <kbd>cmd-enter</kbd> tablodan çıkıp sonraki satıra geçer.

Excel, Numbers veya Google Sheets'ten kopyalanan hücreler tablo olarak yapıştırılır.

## Kod {#code}

Üç ters tırnak ve dilin adını yazın, ardından <kbd>enter</kbd> tuşuna basın:

````markdown
```python
print("hello")
```
````

Ya da <kbd>cmd-alt-c</kbd> tuşlarına basın. Kod, diline göre renklendirilir. İmleç bir kod bloğundayken köşesinde bir dil düğmesi belirir. Satır numaraları [Ayarlar](/docs/settings/#typing)'da açılabilir.

Kod bloğundan çıkmak için bloğun boş son satırında <kbd>enter</kbd> tuşuna ya da notun sonunda aşağı ok tuşuna basın.

## Formüller {#math}

Formüller LaTeX sözdizimini kullanır ve KaTeX ile çizilir:

```markdown
Satır içi: $E = mc^2$

$$
\int_0^1 x^2 \, dx = \frac{1}{3}
$$
```

<kbd>cmd-alt-b</kbd> bir matematik bloğu ekler. Kimya formülleri `\ce{…}` ile yazılır, örneğin `$\ce{H2O}$`.

## Diyagramlar {#diagrams}

Mermaid kod blokları diyagram olarak çizilir:

````markdown
```mermaid
graph LR
  Fikir --> Taslak --> Bitti
```
````

Akış şemaları, sıralama diyagramları, Gantt şemaları, pasta grafikleri ve diğer Mermaid türleri çalışır.

## Bağlantılar {#links}

- Bağlantı eklemek için metni seçip <kbd>cmd-k</kbd> tuşlarına basın. İmleç bir bağlantıdayken küçük bir panel adresini gösterir; <kbd>cmd-k</kbd> onu düzenlemek için açar.
- Bağlantıyı izlemek için ona <kbd>cmd|ctrl</kbd> ile tıklayın ya da imleci içine koyup <kbd>cmd-enter</kbd> tuşlarına basın.
- Diğer notlara bağlantılar nota göre görelidir: `[Plan](notes/plan.md)`. `[Plan](notes/plan.md#step-2)` notu o başlıkta açar. `[Ideas](ideas)` `ideas.md` dosyasını bulur.
- `[Up](#top)` aynı nottaki bir başlığa atlar.
- Diğer dosyalara bağlantılar onları kendi uygulamalarında açar.

### Wiki bağlantıları {#wiki-links}

Klasörün herhangi bir yerinden bir nota bağlanmak için notun adını çift köşeli paranteze yazın:

```markdown
Bkz. [[Plan]], [[Plan#Step 2]] veya [[Plan|plan]].
```

`[[` yazmak klasördeki notları listeler. O adda bir not yoksa, bağlantıyı izlemek notu oluşturur. Dışa aktarımlar wiki bağlantılarını sıradan bağlantılara çevirir.

## Resimler {#pictures}

```markdown
![Klavyenin üstünde bir kedi](assets/cat.jpg)
```

- Bir resmi notun üzerine bırakın: resim notun yanındaki `assets` klasörüne kopyalanır ve bağlanır.
- Ya da Biçim → Resim… komutuyla bir resim seçin: imlecin olduğu yere eklenir ve aynı şekilde `assets` klasörüne kopyalanır.
- Boyutunu (Orijinal ya da sütunun %25'i ile %100'ü arası) ve açıklamasını ayarlamak için resme tıklayın.
- Web'den gelen bir resim **assets klasörüne kaydet** ile `assets` klasörüne kaydedilebilir, böylece not çevrimdışı da çalışır.

## Dipnotlar ve içindekiler {#footnotes-and-contents}

```markdown
Washi sade dosyalar kaydeder.[^1]

[^1]: Tam olarak Markdown.
```

`[TOC]` içeren bir satır, başlıklardan oluşturulan bir içindekiler tablosu gösterir.

## HTML {#html}

README dosyalarının kullandığı HTML, GitHub'daki gibi çizilir: `<p align="center">`, `<img width="200">`, `<details>` ve `<summary>`, `<kbd>`, `<b>`, `<br>`, bağlantılar ve tablolar. `<video>`, `<audio>` ve `<iframe>` tıklayınca açılan kartlar olarak görünür. Kaynağını düzenlemek için bir HTML bloğuna tıklayın.

## Yazma yardımı {#typing-help}

Bunların her biri [Ayarlar](/docs/settings/#typing)'da kapatılabilir.

| Özellik | Örnek |
|---|---|
| Parantezleri ve tırnakları kapat | `(` yazınca `)` eklenir; `"` yazınca kapanış tırnağı eklenir |
| Akıllı noktalama | `--` —, `...` … olur, `"text"` “text” olur |
| Emoji kısa kodları | `:smile:` 😄 olur; `:sm` yazınca bir liste açılır |
| Yazım | yanlış yazılan sözcüklerde kırmızı noktalar olur; öneriler için sağ tıklayın |

Akıllı noktalama kodun içindeki metni asla değiştirmez.

## Sağ tıklama menüsü {#right-click-menu}

Yazarken gereken komutlar için sayfanın herhangi bir yerine sağ tıklayın:

- yanlış yazılmış bir sözcükte önce yazım önerileri, ardından **Yazımı Öğren** ve **Yazımı Yok Say**;
- Kes, Kopyala, Yapıştır ve Düz Metin Olarak Yapıştır;
- **Biçim**: kalın, italik, üstü çizili, vurgu, satır içi kod ve bağlantı;
- **Paragraf Stili**: normal metin, 1'den 6'ya kadar başlıklar, alıntı ve listeler;
- **Ekle**: tablo, resim, kod bloğu, matematik bloğu ve yatay çizgi;
- **Tablo**, bir tablonun içinde: satır ve sütun ekleme ya da imlecin olduğu satırı veya sütunu silme.

Sağ tıklama imleci taşımaz: komut seçime uygulanır ya da imlecin olduğu yere ekleme yapar.

## Yapıştırma {#pasting}

- Word, Google Docs, Pages veya bir web sayfasından kopyalanan metin temiz Markdown olarak yapıştırılır.
- <kbd>cmd-shift-v</kbd> biçimlendirme olmadan, düz metin olarak yapıştırır.
- Washi'den kopyalamak diğer uygulamalara biçimlendirilmiş metin verir.
