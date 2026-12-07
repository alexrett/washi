---
title: Začíname s Washi: inštalácia, otvorenie, písanie, uloženie
description: Inštalácia Washi na Mac, Windows či Linux, otvorenie priečinka s poznámkami v Markdowne, prvá poznámka, ukladanie, karty a Rýchle otvorenie.
nav: Začíname
h1: Začíname
lead: Nainštalujte Washi, otvorte priečinok s poznámkami a za pár minút napíšte prvú z nich.
---

## Inštalácia {#install}

| Systém | Ako |
|---|---|
| macOS 13 alebo novší | Stiahnite DMG alebo spustite `brew install --cask alexrett/tap/washi`. Pozrite [Washi pre Mac](/mac/). |
| Windows 10 alebo novší, 64-bitový | Nainštalujte si ho z obchodu [Microsoft Store](https://apps.microsoft.com/detail/9NPTHDZB5XG0), spustite inštalátor alebo prenosný `washi.exe`. Pozrite [Washi pre Windows](/windows/). |
| Linux (Ubuntu 22.04, Debian 12, Fedora 36 alebo novší) | Nainštalujte balík `.deb` alebo `.rpm`, alebo rozbaľte archív. Pozrite [Washi pre Linux](/linux/). |
| iPhone a iPad, iOS 17 alebo novší | [App Store](https://apps.apple.com/app/id6842877409). |
| Android 12 alebo novší | [Google Play](https://play.google.com/store/apps/details?id=dev.malikov.washi). |

Washi je zadarmo na každej platforme. Nemá účet, reklamy ani sledovanie.

## Otvorenie poznámok {#open-your-notes}

Washi pracuje so súbormi, ktoré už máte na disku. Nie je tu žiadna knižnica, do ktorej by ste ich museli importovať.

- **Priečinok.** Súbor → Otvoriť priečinok (<kbd>cmd-shift-o</kbd>) zobrazí priečinok v bočnom paneli. Poznámku otvoríte kliknutím.
- **Jeden súbor.** Súbor → Otvoriť (<kbd>cmd-o</kbd>) alebo súbor presuňte do okna.
- **Nedávny súbor alebo priečinok.** Súbor → Otvoriť nedávne.
- **Z terminálu na Macu.** `open -a Washi notes.md folder/` otvorí súbory ako karty a priečinok v bočnom paneli.

Ak chcete, aby Washi otváral súbory `.md` dvojklikom, kliknite na **Nastaviť ako predvolenú** na lište s otázkou „Otvárať súbory Markdown vo Washi ako predvolené?“, alebo použite Nastavenia → Súbory → Súbory Markdown. **Teraz nie** lištu skryje natrvalo; tlačidlo v Nastaveniach zostane.

## Písanie {#write}

Stlačte <kbd>cmd-n</kbd> pre novú kartu a začnite písať. Markdown sa pri písaní mení na formátovanie:

```markdown
# Nákupný zoznam

- [ ] Chlieb
- [x] **Čerstvé** mlieko
```

Z `# ` sa stane nadpis, z `- [ ] ` začiarkavacie políčko a z `**Čerstvé**` tučný text. Súbor si Markdown ponechá, takže ho prečíta aj ktorýkoľvek iný editor. Všetko, čo môžete písať, nájdete v časti [Písanie v Markdowne](/docs/writing/).

## Uloženie {#save}

- <kbd>cmd-s</kbd> uloží. Pri prvom uložení sa Washi opýta na názov a priečinok.
- <kbd>cmd-shift-s</kbd> uloží kópiu pod iným názvom.
- Stavový riadok ukazuje **upravené**, kým má poznámka neuložené zmeny, a **uložené**, keď je na disku.

Ukončením aplikácie neuložený text nestratíte. Neuložené karty sa uchovajú a vrátia sa pri ďalšom spustení, aj po páde.

Pri ukladaní Washi zapíše späť len časti, ktoré ste zmenili. Bloky, ktoré ste neupravovali, zostanú presne také, aké boli, bajt po bajte, takže súbor napísaný v inom editore si zachová svoj štýl.

Ak sa poznámka zmení na disku, kým má vo Washi neuložené úpravy, lišta sa opýta, ktorú verziu ponechať: **Načítať z disku** alebo **Ponechať moju verziu**.

## Hľadanie poznámky {#find-a-note}

- **Rýchle otvorenie** (<kbd>cmd-p</kbd>): napíšte časť názvu poznámky a stlačte <kbd>enter</kbd>.
- **Hľadať v priečinku** (<kbd>cmd-shift-f</kbd>): nájde text vo všetkých poznámkach priečinka v bočnom paneli.
- **Hľadanie v poznámke** (<kbd>cmd-f</kbd>): už pri písaní zvýrazní každú zhodu.

## Karty {#tabs}

- Každá poznámka sa otvorí na vlastnej karte. <kbd>cmd-w</kbd> ju zavrie.
- <kbd>ctrl-tab</kbd> a <kbd>ctrl-shift-tab</kbd>, alebo <kbd>cmd-shift-]</kbd> a <kbd>cmd-shift-[</kbd>, prepínajú medzi kartami.
- Kliknite na kartu pravým tlačidlom alebo použite ponuku Okno a zavrite ostatné karty, karty vpravo či vľavo, alebo všetky karty.

## Ďalej {#next}

- [Klávesové skratky](/docs/shortcuts/)
- [Nastavenia](/docs/settings/)
- [Otázky a odpovede](/docs/faq/)
