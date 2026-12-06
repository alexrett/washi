---
title: ייצוא Markdown ל-PDF, Word, HTML ו-EPUB ב-Washi
description: איך מייצאים פתק Washi ל-PDF, Word, HTML, שקופיות, EPUB, LaTeX, OpenDocument או RTF, מדפיסים, משתפים ומעתיקים טקסט מעוצב לאפליקציות אחרות.
nav: ייצוא, הדפסה, שיתוף
h1: ייצוא, הדפסה ושיתוף
lead: הופכים פתק ל-PDF, למסמך Word, לדף אינטרנט או לספר אלקטרוני, עם התמונות, הנוסחאות והתרשימים שלו.
---

## ייצוא {#export}

קובץ ← ייצא, ואז בוחרים פורמט. Washi שואל איפה לשמור את הקובץ.

| פורמט | פריט בתפריט | הערות |
|---|---|---|
| PDF | PDF… (<kbd>cmd-shift-e</kbd>) | מעומד כמו הפתק, עם מעברי עמוד. |
| Word | Word (.docx)… | נפתח ב-Word, ב-Pages, ב-Google Docs וב-LibreOffice. |
| HTML | HTML… | דף אינטרנט אחד שאפשר לפתוח בכל דפדפן או להעלות לאתר. |
| שקופיות | שקופיות (PDF)… | הפתק כמצגת, שקופית אחת בכל עמוד. ראו [מצגות](/docs/slides/). |
| EPUB | EPUB (Pandoc)… | ספר אלקטרוני ל-Apple Books, ל-Kobo ולקוראים אחרים. |
| LaTeX | LaTeX (Pandoc)… | קובץ `.tex` ל-LaTeX. |
| OpenDocument | OpenDocument (Pandoc)… | קובץ `.odt` ל-LibreOffice. |
| RTF | RTF (Pandoc)… | טקסט עשיר למעבדי תמלילים ישנים. |

כל ייצוא כולל תמונות, נוסחאות, תרשימי Mermaid, טבלאות, הערות שוליים ואת תוכן העניינים `[TOC]`. קישורי ויקי הופכים לקישורים רגילים.

## Pandoc {#pandoc}

את EPUB, LaTeX, OpenDocument ו-RTF יוצר [Pandoc](https://pandoc.org), ממיר חינמי. בפעם הראשונה שבוחרים אחד מהם, Washi מציע להוריד את Pandoc, כ-40 MB, ושומר אותו להמשך. אפשר גם להוריד אותו מראש ב-הגדרות ← קבצים ← Pandoc.

PDF, Word, HTML ושקופיות לא צריכים את Pandoc.

## הדפסה {#print}

קובץ ← הדפס מעמד את הפתק כמו בייצוא ל-PDF.

- **macOS** מציגה את חלון ההדפסה הרגיל, שבו אפשר גם לשמור כ-PDF.
- **Windows ו-Linux** פותחות את ה-PDF במציג ה-PDF של המערכת; מדפיסים משם.

## שיתוף {#share}

ב-Mac, קובץ ← שתף שולח את הפתק דרך תפריט השיתוף של המערכת: Mail, Messages, AirDrop, Notes ואפליקציות אחרות.

## העתקה והדבקה {#copy-and-paste}

- העתקת טקסט מ-Washi נותנת לאפליקציות אחרות טקסט מעוצב: מודגש נשאר מודגש ב-Mail, ב-Word או ב-Google Docs.
- הדבקה מ-Word, מ-Google Docs, מ-Pages או מדף אינטרנט נותנת Markdown נקי, בלי הגופנים והצבעים של הדף.
- <kbd>cmd-shift-v</kbd> מדביק כטקסט פשוט.

## בטלפון ובטאבלט {#on-the-phone-and-tablet}

כפתור השיתוף בפתק מציע **שתף קובץ Markdown**, **ייצוא כ־PDF**, **ייצוא כ־Word** ו-**ייצוא כ־HTML**.
