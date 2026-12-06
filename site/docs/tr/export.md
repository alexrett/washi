---
title: Washi'de Markdown'ı PDF, Word, HTML ve EPUB'a aktarın
description: Washi notunu PDF, Word, HTML, slayt, EPUB, LaTeX, OpenDocument veya RTF olarak dışa aktarma, yazdırma, paylaşma ve biçimli metni diğer uygulamalara kopyalama.
nav: Dışa aktar, yazdır, paylaş
h1: Dışa aktarma, yazdırma ve paylaşma
lead: Bir notu resimleri, formülleri ve diyagramlarıyla birlikte PDF'e, Word belgesine, web sayfasına veya e-kitaba dönüştürün.
---

## Dışa aktarma {#export}

Dosya → Dışa Aktar, ardından bir biçim seçin. Washi dosyanın nereye kaydedileceğini sorar.

| Biçim | Menü öğesi | Notlar |
|---|---|---|
| PDF | PDF… (<kbd>cmd-shift-e</kbd>) | Not gibi dizilir, sayfa sonlarıyla. |
| Word | Word (.docx)… | Word, Pages, Google Docs ve LibreOffice'te açılır. |
| HTML | HTML… | Herhangi bir tarayıcıda açabileceğiniz veya bir siteye koyabileceğiniz tek bir web sayfası. |
| Slaytlar | Slaytlar (PDF)… | Sayfa başına bir slayt olacak şekilde slayt gösterisi olarak not. Bkz. [Slaytlar](/docs/slides/). |
| EPUB | EPUB (Pandoc)… | Apple Books, Kobo ve diğer okuyucular için bir e-kitap. |
| LaTeX | LaTeX (Pandoc)… | LaTeX için bir `.tex` dosyası. |
| OpenDocument | OpenDocument (Pandoc)… | LibreOffice için bir `.odt` dosyası. |
| RTF | RTF (Pandoc)… | Eski kelime işlemciler için zengin metin. |

Her dışa aktarım resimleri, formülleri, Mermaid diyagramlarını, tabloları, dipnotları ve `[TOC]` içindekiler tablosunu içerir. Wiki bağlantıları sıradan bağlantılara dönüşür.

## Pandoc {#pandoc}

EPUB, LaTeX, OpenDocument ve RTF dosyalarını ücretsiz bir dönüştürücü olan [Pandoc](https://pandoc.org) oluşturur. Bunlardan birini ilk kez seçtiğinizde Washi yaklaşık 40 MB olan Pandoc'u indirmeyi önerir ve daha sonra kullanmak üzere saklar. Onu önceden Ayarlar → Dosyalar → Pandoc'tan da edinebilirsiniz.

PDF, Word, HTML ve slaytlar Pandoc gerektirmez.

## Yazdırma {#print}

Dosya → Yazdır, notu PDF dışa aktarımıyla aynı şekilde dizer.

- **macOS** her zamanki yazdırma penceresini gösterir; buradan PDF olarak da kaydedebilirsiniz.
- **Windows ve Linux** PDF'i sistemin PDF görüntüleyicisinde açar; oradan yazdırın.

## Paylaşma {#share}

Mac'te Dosya → Paylaş notu sistemin paylaşım menüsüyle gönderir: Mail, Mesajlar, AirDrop, Notlar ve diğer uygulamalar.

## Kopyalama ve yapıştırma {#copy-and-paste}

- Washi'den metin kopyalamak diğer uygulamalara biçimli metin verir: kalın metin Mail, Word veya Google Docs'ta kalın kalır.
- Word, Google Docs, Pages veya bir web sayfasından yapıştırmak, sayfanın fontları ve renkleri olmadan temiz Markdown verir.
- <kbd>cmd-shift-v</kbd> düz metin olarak yapıştırır.

## Telefonda ve tablette {#on-the-phone-and-tablet}

Bir nottaki paylaş düğmesi **Markdown Dosyasını Paylaş**, **PDF Olarak Dışa Aktar**, **Word Olarak Dışa Aktar** ve **HTML Olarak Dışa Aktar** seçeneklerini sunar.
