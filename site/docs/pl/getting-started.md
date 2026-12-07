---
title: Pierwsze kroki z Washi: instalacja, otwieranie, zapis
description: Zainstaluj Washi na Macu, Windowsie lub Linuksie, otwórz folder z notatkami Markdown, napisz pierwszą notatkę i poznaj zapis, karty i szybkie otwieranie.
nav: Pierwsze kroki
h1: Pierwsze kroki
lead: Zainstaluj Washi, otwórz folder z notatkami i w kilka minut napisz pierwszą z nich.
---

## Instalacja {#install}

| System | Jak |
|---|---|
| macOS 13 lub nowszy | Pobierz plik DMG albo uruchom `brew install --cask alexrett/tap/washi`. Zobacz [Washi dla Maca](/mac/). |
| Windows 10 lub nowszy, 64-bitowy | Zainstaluj go ze sklepu [Microsoft Store](https://apps.microsoft.com/detail/9NPTHDZB5XG0), uruchom instalator albo przenośny `washi.exe`. Zobacz [Washi dla Windowsa](/windows/). |
| Linux (Ubuntu 22.04, Debian 12, Fedora 36 lub nowsze) | Zainstaluj pakiet `.deb` lub `.rpm` albo rozpakuj archiwum. Zobacz [Washi dla Linuksa](/linux/). |
| iPhone i iPad, iOS 17 lub nowszy | [App Store](https://apps.apple.com/app/id6842877409). |
| Android 12 lub nowszy | [Google Play](https://play.google.com/store/apps/details?id=dev.malikov.washi). |

Washi jest darmowy na każdej platformie. Nie ma kont, reklam ani śledzenia.

## Otwieranie notatek {#open-your-notes}

Washi pracuje na plikach, które już są na dysku. Nie ma żadnej biblioteki, do której trzeba je importować.

- **Folder.** Plik → Otwórz folder… (<kbd>cmd-shift-o</kbd>) pokazuje folder na pasku bocznym. Kliknij notatkę, aby ją otworzyć.
- **Pojedynczy plik.** Plik → Otwórz… (<kbd>cmd-o</kbd>) albo przeciągnij plik do okna.
- **Ostatnio używany plik lub folder.** Plik → Otwórz ostatnie.
- **Z terminala na Macu.** `open -a Washi notes.md folder/` otwiera pliki jako karty, a folder na pasku bocznym.

Aby pliki `.md` otwierały się w Washi po dwukrotnym kliknięciu, kliknij **Ustaw jako domyślną** na pasku z pytaniem „Otwierać pliki Markdown domyślnie w Washi?” albo użyj Ustawienia → Pliki → Pliki Markdown. **Nie teraz** ukrywa pasek na stałe; przycisk w ustawieniach pozostaje.

## Pisanie {#write}

Naciśnij <kbd>cmd-n</kbd>, aby otworzyć nową kartę, i zacznij pisać. Markdown zamienia się w formatowanie na bieżąco:

```markdown
# Lista zakupów

- [ ] Chleb
- [x] **Świeże** mleko
```

Tutaj `# ` staje się nagłówkiem, `- [ ] ` polem wyboru, a `**Świeże**` pogrubionym tekstem. Plik zachowuje Markdown, więc odczyta go każdy inny edytor. Wszystko, co możesz wpisać, opisuje strona [Pisanie w Markdown](/docs/writing/).

## Zapisywanie {#save}

- <kbd>cmd-s</kbd> zapisuje. Za pierwszym razem Washi pyta o nazwę i folder.
- <kbd>cmd-shift-s</kbd> zapisuje kopię pod inną nazwą.
- Pasek stanu pokazuje **zmieniono**, gdy notatka ma niezachowane zmiany, i **zachowano**, gdy jest już na dysku.

Zamknięcie aplikacji nie powoduje utraty niezachowanego tekstu. Niezachowane karty są przechowywane i wracają przy następnym uruchomieniu, nawet po awarii.

Przy zapisie Washi zapisuje tylko zmienione fragmenty. Bloki, których nie edytowano, pozostają dokładnie takie same, bajt po bajcie, więc plik napisany w innym edytorze zachowuje swój styl.

Jeśli notatka zmieni się na dysku, a w Washi ma niezachowane zmiany, pasek zapyta, którą wersję zachować: **Wczytaj z dysku** czy **Zachowaj moją wersję**.

## Szukanie notatki {#find-a-note}

- **Szybkie otwieranie** (<kbd>cmd-p</kbd>): wpisz część nazwy notatki i naciśnij <kbd>enter</kbd>.
- **Szukaj w folderze** (<kbd>cmd-shift-f</kbd>): znajduje tekst we wszystkich notatkach folderu z paska bocznego.
- **Znajdź w notatce** (<kbd>cmd-f</kbd>): podświetla wszystkie dopasowania już podczas wpisywania.

## Karty {#tabs}

- Każda notatka otwiera się we własnej karcie. <kbd>cmd-w</kbd> ją zamyka.
- <kbd>ctrl-tab</kbd> i <kbd>ctrl-shift-tab</kbd> albo <kbd>cmd-shift-]</kbd> i <kbd>cmd-shift-[</kbd> przełączają między kartami.
- Kliknij kartę prawym przyciskiem albo użyj menu Okno, aby zamknąć inne karty, karty po prawej lub po lewej albo wszystkie karty.

## Dalej {#next}

- [Skróty klawiszowe](/docs/shortcuts/)
- [Ustawienia](/docs/settings/)
- [Pytania i odpowiedzi](/docs/faq/)
