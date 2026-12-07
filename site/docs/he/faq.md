---
title: שאלות ותשובות על Washi: פתרונות מהירים והסברים
description: תשובות מהירות על Washi: יציאה ממצב מכונת כתיבה או מיקוד, החזרת סרגל הצד, Markdown גולמי, ביטול עיצוב, מציאת קבצים, סנכרון, ייצוא ועוד.
nav: שאלות ותשובות
h1: שאלות ותשובות
lead: תשובות קצרות לשאלות הנפוצות ביותר. קיצורי המקלדת מוצגים למערכת שלכם.
faq: true
---

## משהו נעלם {#something-disappeared}

### הכרטיסיות, סרגל הצד ושורת המצב נעלמו. איך מחזירים אותם? {#the-tabs-sidebar-and-status-bar-are-gone-how-do-i-get-them-back}

אתם במצב מכונת כתיבה. הקישו <kbd>escape</kbd> או <kbd>f9</kbd> כדי לצאת ממנו, או לחצו על הכפתור החיוור בפינה הימנית העליונה של החלון. ראו [מצב מכונת כתיבה](/docs/views/#typewriter-mode).

### הכול דהוי חוץ מפסקה אחת. איך מבטלים את זה? {#everything-except-one-paragraph-is-faded-how-do-i-undo-that}

זה מצב מיקוד. הקישו <kbd>f8</kbd>, או בחרו תצוגה ← מצב מיקוד.

### סרגל הצד נעלם. איך מציגים אותו שוב? {#the-sidebar-is-gone-how-do-i-show-it-again}

הקישו <kbd>cmd-\</kbd>, או בחרו תצוגה ← הצג או הסתר סרגל צד. אם גם הכרטיסיות נעלמו, הקישו קודם <kbd>escape</kbd>.

### אני רואה `#`, `**` ו-`|` במקום עיצוב. איך חוזרים? {#i-see-and-instead-of-formatting-how-do-i-go-back}

הפתק במצב קוד מקור. הקישו <kbd>cmd-/</kbd> כדי לראות אותו שוב מעוצב. קבצים שאינם Markdown, כמו `.txt`, `.json` או `.html`, תמיד נפתחים כקוד מקור.

### הטקסט פתאום נהיה גדול מאוד או קטן מאוד. {#the-text-suddenly-got-very-big-or-very-small}

הקישו <kbd>cmd-0</kbd> כדי לחזור לגודל האמיתי. כדי לשנות את הגודל לצמיתות, השתמשו ב-הגדרות ← גודל טקסט.

### חלונית העוזר מפריעה. {#the-assistant-panel-is-in-the-way}

הקישו <kbd>cmd-shift-a</kbd> כדי להסתיר אותה.

## כתיבה {#writing}

### הקלדתי `**` או `#` ואני רוצה שזה יישאר טקסט, לא עיצוב. {#i-typed-or-and-want-to-keep-it-as-text-not-formatting}

הקישו <kbd>cmd-z</kbd> מיד אחרי שזה הופך לעיצוב: ביטול אחד מחזיר בדיוק את מה שהקלדתם.

### איך יוצאים מבלוק קוד? {#how-do-i-get-out-of-a-code-block}

הקישו <kbd>enter</kbd> בשורה האחרונה הריקה של הבלוק, או את החץ למטה בסוף הפתק.

### איך יוצאים מטבלה? {#how-do-i-get-out-of-a-table}

הקישו <kbd>cmd-enter</kbd>. הסמן עובר לשורה שאחרי הטבלה.

### איך מסיימים רשימה? {#how-do-i-end-a-list}

הקישו <kbd>enter</kbd> על פריט ריק.

### איך יורדים שורה בלי פסקה חדשה? {#how-do-i-make-a-line-break-without-a-new-paragraph}

הקישו <kbd>shift-enter</kbd>.

### איך מחזירים כותרת לטקסט רגיל? {#how-do-i-turn-a-heading-back-into-normal-text}

הקישו <kbd>cmd-alt-0</kbd>, או בחרו עיצוב ← פסקה.

### מקפים ומירכאות משתנים תוך כדי הקלדה. איך מפסיקים את זה? {#dashes-and-quotes-change-as-i-type-how-do-i-stop-it}

כבו את הגדרות ← **פיסוק חכם**. כדי להשאיר אותו אבל לשנות את סוג המירכאות, השתמשו ב-הגדרות ← **מירכאות**. מיד אחרי שינוי, <kbd>cmd-z</kbd> מבטל אותו במקום הזה בלבד.

### סוגר שאני מקליד מוסיף סוגר שני. איך מפסיקים את זה? {#a-bracket-i-type-adds-a-second-one-how-do-i-stop-it}

כבו את הגדרות ← **סגירת סוגריים ומירכאות**.

### `H~2~O` מוצג כקו חוצה או כטקסט רגיל. איך מקבלים כתב תחתי? {#h2o-shows-as-strikethrough-or-as-plain-text-how-do-i-get-subscript}

הפעילו את הגדרות ← **כתב תחתי ~x~**. בהתחלה הוא כבוי כי GitHub קורא `~` בודד כקו חוצה.

### איך מדביקים בלי עיצוב? {#how-do-i-paste-without-formatting}

הקישו <kbd>cmd-shift-v</kbd>.

### מילים מסומנות באדום. איך מכבים את בדיקת האיות? {#words-are-underlined-in-red-how-do-i-turn-off-spell-checking}

כבו את הגדרות ← **בדיקת איות**. כדי לקבל מילה אחת, לחצו עליה לחיצה ימנית ובחרו **למד איות**.

### בדיקת האיות לא עובדת ב-Linux. {#spell-checking-doesnt-work-on-linux}

Washi משתמש במילוני Hunspell של המערכת. התקינו את המילונים לשפות שלכם, למשל `sudo apt install hunspell-en-us hunspell-ru`, והפעילו מחדש את Washi.

## קבצים {#files}

### איפה הפתקים שלי נשמרים? {#where-are-my-notes-saved}

איפה שאתם שומרים אותם: Washi עובד עם קובצי `.md` רגילים בתיקיות שלכם. פתק חדש שואל על מיקום בפעם הראשונה שמקישים <kbd>cmd-s</kbd>. פתקים אף פעם לא נשמרים במסד נתונים נסתר.

### יצאתי בלי לשמור. הטקסט שלי אבד? {#i-quit-without-saving-is-my-text-lost}

לא. כרטיסיות שלא נשמרו נשמרות וחוזרות בהפעלה הבאה של Washi, גם אחרי קריסה.

### פתק השתנה בדיסק בזמן שהוא היה פתוח אצלי. מה עכשיו? {#a-note-changed-on-disk-while-i-had-it-open-what-now}

אם אין לכם עריכות שלא נשמרו, Washi טוען את הגרסה החדשה בעצמו. אם יש, פס מבקש מכם לבחור: **טען מהדיסק** לוקח את הקובץ שבדיסק, **השאר את הגרסה שלי** שומר את העריכות שלכם.

### איך גורמים ל-Washi לפתוח קובצי Markdown בלחיצה כפולה? {#how-do-i-make-washi-open-markdown-files-on-double-click}

לחצו על **הגדרה כברירת מחדל** בפס שמציע את זה, או עברו להגדרות ← קבצים ← קובצי Markdown.

### לאן הולכות תמונות שגוררים לתוך פתק? {#where-do-pictures-go-when-i-drop-them-into-a-note}

לתיקייה `assets` ליד הפתק, עם קישור בפתק. הפתק והתמונות שלו נשארים יחד.

### איך מוצאים פתק כשלא זוכרים איפה הוא? {#how-do-i-find-a-note-when-i-dont-remember-where-it-is}

פתחו את התיקייה שלו בסרגל הצד, ואז הקישו <kbd>cmd-p</kbd> כדי למצוא אותו לפי שם, או <kbd>cmd-shift-f</kbd> כדי לחפש בטקסט של כל הפתקים.

### איפה נשמרים ההגדרות והקיצורים? {#where-are-the-settings-and-shortcuts-stored}

בתיקיית הנתונים: `~/Library/Application Support/dev.malikov.washi` ב-Mac, `%APPDATA%\dev.malikov.washi` ב-Windows ו-`~/.local/share/dev.malikov.washi` ב-Linux. ראו [תיקיית הנתונים](/docs/settings/#data-folder).

### איך מאפסים את כל ההגדרות? {#how-do-i-reset-all-settings}

צאו מ-Washi, מחקו את `settings.json` מתיקיית הנתונים והפעילו את Washi שוב. כדי לאפס רק קיצורים, השתמשו ב-**אפס הכל** בדף קיצורי מקלדת שבהגדרות.

## קיצורי מקלדת {#shortcuts}

### איך משנים קיצור? {#how-do-i-change-a-shortcut}

הגדרות ← קיצורי מקלדת, מוצאים את הפקודה, לוחצים על **שנה** ומקישים את המקשים החדשים. ראו [שינוי קיצור](/docs/shortcuts/#change-a-shortcut).

### קיצור לא עובד. {#a-shortcut-doesnt-work}

ייתכן שאפליקציה אחרת תופסת אותו קודם, או שפקודה של Washi משתמשת באותם מקשים: הגדרות ← קיצורי מקלדת מציג „בשימוש גם על ידי” למקשים כאלה. קיצורי העיצוב לא עובדים במצב קוד מקור; הקישו <kbd>cmd-/</kbd> כדי לצאת ממנו.

### F8 ו-F9 לא עובדים במקלדת שלי. {#f8-and-f9-dont-work-on-my-keyboard}

בהרבה מחשבים ניידים מקשי ה-F שולטים בבהירות ובעוצמת הקול. החזיקו את Fn בזמן ההקשה, או הגדירו לפקודות מקשים אחרים ב-הגדרות ← קיצורי מקלדת: מצב מכונת כתיבה ומצב מיקוד. כדי לצאת ממצב מכונת כתיבה, גם <kbd>escape</kbd> עובד.

## סנכרון ו-Git {#sync-and-git}

### איך משתמשים באותם פתקים במחשב ובטלפון? {#how-do-i-use-the-same-notes-on-my-computer-and-my-phone}

שמרו אותם במאגר Git והשתמשו ב[סנכרון Git](/docs/git/), או, בין מכשירי Apple, ב-iCloud Drive.

### „Git לא מותקן”. מה עושים? {#git-isnt-installed-what-do-i-do}

מתקינים Git: ב-Mac מריצים `xcode-select --install` במסוף, ב-Windows מתקינים את Git for Windows, ב-Linux מתקינים את החבילה `git`.

### „Git לא הצליח להתחבר למאגר המרוחק”. מה עושים? {#git-couldnt-sign-in-to-the-remote-what-do-i-do}

ל-Git במחשב הזה עדיין אין גישה למאגר. התחברו פעם אחת במסוף, למשל עם `gh auth login` ו-`gh auth setup-git`, או הגדירו מפתח SSH. ראו [התחברות](/docs/git/#signing-in).

### ה-Pull נעצר עם התנגשויות. {#pull-stopped-with-conflicts}

פתחו את הפתקים שמסומנים ב-`!`, השאירו את הטקסט שאתם רוצים בין השורות `<<<<<<<` ו-`>>>>>>>`, מחקו את שורות הסימון, שמרו ולחצו על **המשך**. **בטל** מבטל את ה-pull.

### הטלפון שלי יצר קובץ בשם „(conflict …)”. {#my-phone-made-a-file-called-conflict}

הפתק השתנה בשני מכשירים לפני שהם הסתנכרנו. הגרסה שלכם נשארה במקומה, והשנייה נשמרה לידה. השוו ביניהן, השאירו את מה שאתם רוצים ומחקו את העותק.

## ייצוא ומצגות {#export-and-slides}

### הייצוא ל-EPUB מבקש להוריד משהו. {#export-to-epub-asks-to-download-something}

EPUB, LaTeX, OpenDocument ו-RTF צריכים את Pandoc, ממיר חינמי של כ-40 MB. Washi מוריד אותו פעם אחת ושומר אותו. PDF, Word ו-HTML לא צריכים אותו.

### איך מדפיסים? {#how-do-i-print}

קובץ ← הדפס. ב-Windows וב-Linux הפתק נפתח כ-PDF במציג של המערכת, ומדפיסים משם.

### איך הופכים פתק למצגת? {#how-do-i-turn-a-note-into-slides}

תצוגה ← הפעלת מצגת (<kbd>cmd-alt-p</kbd>). שורות עם `---` מפרידות בין שקופיות; בלעדיהן, כל כותרת `#` ו-`##` מתחילה שקופית. ראו [מצגות](/docs/slides/).

### איך רואים את הערות הדובר במהלך מצגת? {#how-do-i-see-my-speaker-notes-during-a-slideshow}

הקישו <kbd>n</kbd>. הערות דובר הן הערות HTML בשקופית: `<!-- like this -->`.

## עוזר {#assistant}

### העוזר אומר שלא נמצא עוזר. {#the-assistant-says-no-assistant-was-found}

התקינו את Claude Code, Codex, Gemini CLI או Ollama והתחברו אליו, ואז פתחו מחדש את Washi. ראו [עוזר](/docs/assistant/).

### האם Washi שולח את הפתקים שלי לאנשהו? {#does-washi-send-my-notes-anywhere}

רק אם משתמשים בעוזר, וגם אז רק לכלי הבינה המלאכותית שבחרתם, תחת החשבון שלכם. עם Ollama, שום דבר לא יוצא מהמחשב. ל-Washi עצמו אין שרתים, חשבונות או מעקב.

### הכפתור החלף של העוזר לא עובד. {#the-assistants-replace-button-doesnt-work}

הטקסט השתנה בזמן שהעוזר עבד, או שהפתק במצב קוד מקור. הקישו <kbd>cmd-/</kbd> כדי לצאת ממצב קוד מקור, או העתיקו את התשובה והדביקו אותה בעצמכם.
