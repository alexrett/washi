---
title: Menulis Markdown dalam Washi: sintaks dengan contoh
description: Apa yang perlu ditaip dalam Washi untuk tajuk, senarai, tugasan, jadual, kod, formula, rajah, pautan, pautan wiki, gambar, nota kaki dan amaran, dengan contoh.
nav: Menulis dalam Markdown
h1: Menulis dalam Markdown
lead: Taip Markdown dan Washi memformatnya serta-merta. Fail itu mengekalkan Markdown, jadi setiap app lain boleh membacanya.
---

## Cara ia berfungsi {#how-it-works}

Washi tidak mempunyai pratonton berasingan. Apabila anda menaip `## ` di awal baris, baris itu terus menjadi tajuk. Apabila anda menutup `**bold**`, asterisk hilang dan perkataan itu menjadi tebal. Satu <kbd>cmd-z</kbd> mengembalikan teks asal jika anda memang mahukan asterisk itu.

Anda juga boleh memformat dengan pintasan dan menu Format, tanpa menaip sebarang Markdown. Untuk melihat dan menyunting Markdown mentah, tekan <kbd>cmd-/</kbd> untuk [mod sumber](/docs/views/#source-mode).

## Teks {#text}

| Anda taip | Hasilnya | Atau tekan |
|---|---|---|
| `**bold**` | **tebal** | <kbd>cmd-b</kbd> |
| `*italic*` | *condong* | <kbd>cmd-i</kbd> |
| `~~struck~~` | garis lorek | <kbd>cmd-shift-x</kbd> |
| backtick di setiap sisi | `code` | <kbd>cmd-e</kbd> |
| `<mark>marked</mark>` | diserlahkan | <kbd>cmd-shift-h</kbd> |
| `x^2^` | x² (superskrip) | |
| `H~2~O` | H₂O (subskrip, apabila dihidupkan dalam Seting) | |
| `[Washi](https://washi.malikov.tech)` | pautan | <kbd>cmd-k</kbd> |

Apabila teks dipilih, menaip `*`, `` ` `` atau `~` membalut pilihan itu dengan tanda tersebut. Kurungan dan tanda petik juga membalut pilihan.

<kbd>shift-enter</kbd> memulakan baris baharu dalam perenggan yang sama.

## Tajuk {#headings}

Taip satu hingga enam `#` dan satu ruang di awal baris:

```markdown
# Tajuk 1
## Tajuk 2
### Tajuk 3
```

Atau tekan <kbd>cmd-1</kbd> hingga <kbd>cmd-6</kbd>. <kbd>cmd-alt-0</kbd> menukar tajuk kembali menjadi teks biasa. Tajuk muncul dalam Rangka di bar sisi (<kbd>cmd-shift-2</kbd>); klik salah satu untuk melompat ke situ.

## Senarai dan tugasan {#lists-and-tasks}

| Anda taip di awal baris | Hasilnya |
|---|---|
| `- ` atau `* ` atau `+ ` | senarai berbutir |
| `1. ` | senarai bernombor |
| `[ ] ` atau `- [ ] ` | tugasan yang belum ditanda |
| `[x] ` | tugasan yang sudah ditanda |
| `> ` | petikan |
| `---` dan <kbd>enter</kbd> | garis mendatar |

- <kbd>tab</kbd> mengengsotkan item senarai ke dalam, <kbd>shift-tab</kbd> mengembalikannya ke luar.
- <kbd>enter</kbd> pada item kosong menamatkan senarai.
- Klik kotak semak untuk menandanya.
- Pintasan menu Format: senarai berbutir <kbd>cmd-alt-u</kbd>, senarai bernombor <kbd>cmd-alt-o</kbd>, senarai tugasan <kbd>cmd-alt-x</kbd>, petikan <kbd>cmd-alt-q</kbd>.

## Amaran {#alerts}

Amaran gaya GitHub ialah petikan dengan label pada baris pertamanya:

```markdown
> [!TIP]
> Tekan Esc untuk keluar dari mod mesin taip.
```

Labelnya ialah `[!NOTE]`, `[!TIP]`, `[!IMPORTANT]`, `[!WARNING]` dan `[!CAUTION]`. Setiap satu dilukis dengan warnanya sendiri.

## Jadual {#tables}

Taip baris pengepala dan tekan <kbd>enter</kbd>:

```markdown
| Nama | Harga |
```

Washi membuat jadual dengan pengepala itu dan satu baris kosong. Atau sisipkan jadual dengan <kbd>cmd-alt-t</kbd>. Kemudian:

- <kbd>tab</kbd> dan <kbd>shift-tab</kbd> beralih antara sel. <kbd>tab</kbd> dalam sel terakhir menambah baris.
- <kbd>cmd-alt-up</kbd> dan <kbd>cmd-alt-down</kbd> menyisipkan baris di atas atau di bawah.
- <kbd>cmd-alt-left</kbd> dan <kbd>cmd-alt-right</kbd> menyisipkan lajur di kiri atau di kanan.
- <kbd>cmd-alt-backspace</kbd> memadam baris atau lajur.
- Pemegang di sebelah baris atau di atas lajur membuka menu: sisip, padam dan penjajaran lajur.
- <kbd>cmd-enter</kbd> keluar dari jadual ke baris selepasnya.

Sel yang disalin daripada Excel, Numbers atau Google Sheets ditampal sebagai jadual.

## Kod {#code}

Taip tiga backtick dan nama bahasa, kemudian <kbd>enter</kbd>:

````markdown
```python
print("hello")
```
````

Atau tekan <kbd>cmd-alt-c</kbd>. Kod diwarnakan mengikut bahasanya. Apabila kursor berada dalam blok kod, butang bahasa muncul di penjurunya. Nombor baris boleh dihidupkan dalam [Seting](/docs/settings/#typing).

Untuk keluar dari blok kod, tekan <kbd>enter</kbd> pada baris terakhirnya yang kosong, atau anak panah bawah di hujung nota.

## Formula {#math}

Formula menggunakan sintaks LaTeX dan dilukis dengan KaTeX:

```markdown
Sebaris: $E = mc^2$

$$
\int_0^1 x^2 \, dx = \frac{1}{3}
$$
```

<kbd>cmd-alt-b</kbd> menyisipkan blok matematik. Kimia boleh ditulis dengan `\ce{…}`, contohnya `$\ce{H2O}$`.

## Rajah {#diagrams}

Blok kod Mermaid dilukis sebagai rajah:

````markdown
```mermaid
graph LR
  Idea --> Draf --> Siap
```
````

Carta alir, rajah jujukan, carta Gantt, carta pai dan jenis Mermaid lain boleh digunakan.

## Pautan {#links}

- Pilih teks dan tekan <kbd>cmd-k</kbd> untuk menambah pautan. Apabila kursor berada dalam pautan, panel kecil memaparkan alamatnya; <kbd>cmd-k</kbd> membukanya untuk disunting.
- <kbd>cmd|ctrl</kbd>-klik pautan, atau letakkan kursor di dalamnya dan tekan <kbd>cmd-enter</kbd>, untuk mengikutinya.
- Pautan ke nota lain adalah relatif kepada nota itu: `[Plan](notes/plan.md)`. `[Plan](notes/plan.md#step-2)` membuka nota itu pada tajuk tersebut. `[Ideas](ideas)` menemui `ideas.md`.
- `[Up](#top)` melompat ke tajuk dalam nota yang sama.
- Pautan ke fail lain membukanya dalam app masing-masing.

### Pautan wiki {#wiki-links}

Tulis nama nota dalam kurungan siku berganda untuk memautnya dari mana-mana dalam folder:

```markdown
Lihat [[Plan]], [[Plan#Step 2]] atau [[Plan|pelan itu]].
```

Menaip `[[` menyenaraikan nota dalam folder. Jika tiada nota dengan nama itu, mengikuti pautan akan menciptanya. Eksport menukar pautan wiki menjadi pautan biasa.

## Gambar {#pictures}

```markdown
![Kucing di atas papan kekunci](assets/cat.jpg)
```

- Lepaskan gambar ke dalam nota: ia disalin ke folder `assets` di sebelah nota dan dipautkan.
- Atau pilih Format → Gambar… untuk memilih gambar: ia disisipkan di kursor dan disalin ke dalam `assets` dengan cara yang sama.
- Klik gambar untuk menetapkan saiznya (Asal, atau 25 hingga 100% lebar lajur) dan penerangannya.
- Gambar dari web boleh disimpan ke dalam `assets` dengan **Simpan ke assets**, supaya nota berfungsi di luar talian.

## Nota kaki dan kandungan {#footnotes-and-contents}

```markdown
Washi menyimpan fail biasa.[^1]

[^1]: Markdown, tepatnya.
```

Baris dengan `[TOC]` memaparkan jadual kandungan yang dibina daripada tajuk.

## HTML {#html}

HTML yang digunakan oleh fail README dilukis seperti di GitHub: `<p align="center">`, `<img width="200">`, `<details>` dan `<summary>`, `<kbd>`, `<b>`, `<br>`, pautan dan jadual. `<video>`, `<audio>` dan `<iframe>` dipaparkan sebagai kad yang dibuka apabila diklik. Klik blok HTML untuk menyunting sumbernya.

## Bantuan menaip {#typing-help}

Setiap satu boleh dimatikan dalam [Seting](/docs/settings/#typing).

| Ciri | Contoh |
|---|---|
| Tutup kurungan dan tanda petik | `(` menambah `)`; `"` menambah tanda petik penutup |
| Tanda baca pintar | `--` menjadi —, `...` menjadi …, `"text"` menjadi “text” |
| Kod pendek emoji | `:smile:` menjadi 😄; menaip `:sm` memaparkan senarai |
| Ejaan | perkataan salah eja diberi titik merah; klik kanan untuk cadangan |

Tanda baca pintar tidak pernah mengubah teks di dalam kod.

## Menu klik kanan {#right-click-menu}

Klik kanan di mana-mana pada halaman untuk arahan yang anda perlukan semasa menulis:

- pada perkataan salah eja, cadangan ejaan dahulu, kemudian **Pelajari Ejaan** dan **Abaikan Ejaan**;
- Potong, Salin, Tampal dan Tampal sebagai Teks Biasa;
- **Format**: tebal, condong, garis lorek, serlah, kod sebaris dan pautan;
- **Gaya Perenggan**: teks biasa, tajuk 1 hingga 6, petikan dan senarai;
- **Sisip**: jadual, gambar, blok kod, blok matematik dan garis mendatar;
- **Jadual**, di dalam jadual: tambah baris dan lajur, atau padam baris atau lajur di kursor.

Klik kanan tidak mengalihkan kursor: arahan bertindak pada pilihan, atau menyisipkan di kursor.

## Menampal {#pasting}

- Teks yang disalin daripada Word, Google Docs, Pages atau halaman web ditampal sebagai Markdown yang bersih.
- <kbd>cmd-shift-v</kbd> menampal sebagai teks biasa, tanpa format.
- Menyalin daripada Washi memberikan teks berformat kepada app lain.
