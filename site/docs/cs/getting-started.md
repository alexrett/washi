---
title: Začínáme s Washi: instalace, otevření, psaní, ukládání
description: Nainstalujte Washi na Mac, Windows nebo Linux, otevřete složku s poznámkami v Markdownu, napište první poznámku a zjistěte, jak funguje ukládání a karty.
nav: Začínáme
h1: Začínáme
lead: Nainstalujte Washi, otevřete složku s poznámkami a za pár minut napište tu první.
---

## Instalace {#install}

| Systém | Jak na to |
|---|---|
| macOS 13 nebo novější | Stáhněte DMG, nebo spusťte `brew install --cask alexrett/tap/washi`. Viz [Washi pro Mac](/mac/). |
| Windows 10 nebo novější, 64bitové | Nainstalujte si ho z obchodu [Microsoft Store](https://apps.microsoft.com/detail/9NPTHDZB5XG0), spusťte instalátor, nebo přenosný `washi.exe`. Viz [Washi pro Windows](/windows/). |
| Linux (Ubuntu 22.04, Debian 12, Fedora 36 nebo novější) | Nainstalujte balíček `.deb` nebo `.rpm`, nebo rozbalte archiv. Viz [Washi pro Linux](/linux/). |
| iPhone a iPad, iOS 17 nebo novější | [App Store](https://apps.apple.com/app/id6842877409). |
| Android 12 nebo novější | [Google Play](https://play.google.com/store/apps/details?id=dev.malikov.washi). |

Washi je zdarma na všech platformách. Nemá účet, reklamy ani sledování.

## Otevření poznámek {#open-your-notes}

Washi pracuje se soubory, které už máte na disku. Nic se nikam neimportuje.

- **Složka.** Soubor → Otevřít složku (<kbd>cmd-shift-o</kbd>) zobrazí složku v bočním panelu. Poznámku otevřete kliknutím.
- **Jeden soubor.** Soubor → Otevřít (<kbd>cmd-o</kbd>), nebo soubor přetáhněte do okna.
- **Nedávný soubor nebo složka.** Soubor → Otevřít nedávné.
- **Z terminálu na Macu.** `open -a Washi notes.md folder/` otevře soubory jako karty a složku v bočním panelu.

Aby Washi otevíral soubory `.md` dvojitým kliknutím, klikněte na **Nastavit jako výchozí** v pruhu s dotazem „Otevírat soubory Markdown ve Washi jako výchozí?“, nebo použijte Nastavení → Soubory → Soubory Markdown. **Teď ne** pruh skryje natrvalo; tlačítko v Nastavení zůstane.

## Psaní {#write}

Stiskněte <kbd>cmd-n</kbd> pro novou kartu a začněte psát. Markdown se při psaní mění ve formátování:

```markdown
# Nákupní seznam

- [ ] Chleba
- [x] **Čerstvé** mléko
```

Z `# ` se stane nadpis, z `- [ ] ` zaškrtávací políčko a z `**Čerstvé**` tučný text. Soubor si Markdown ponechá, takže ho přečte i jakýkoli jiný editor. Vše, co můžete psát, najdete v části [Psaní v Markdownu](/docs/writing/).

## Ukládání {#save}

- <kbd>cmd-s</kbd> uloží poznámku. Poprvé se Washi zeptá na název a složku.
- <kbd>cmd-shift-s</kbd> uloží kopii pod jiným názvem.
- Stavový řádek ukazuje **upraveno**, dokud má poznámka neuložené změny, a **uloženo**, když je na disku.

Ukončením aplikace o neuložený text nepřijdete. Neuložené karty se uchovají a při dalším spuštění se vrátí, i po pádu aplikace.

Při ukládání Washi zapisuje zpět jen části, které jste změnili. Bloky, na které jste nesáhli, zůstanou bajt po bajtu stejné, takže soubor napsaný v jiném editoru si zachová svůj styl.

Pokud se poznámka na disku změní, zatímco v ní máte ve Washi neuložené úpravy, pruh se zeptá, kterou verzi ponechat: **Načíst z disku**, nebo **Ponechat moji verzi**.

## Hledání poznámky {#find-a-note}

- **Rychlé otevření** (<kbd>cmd-p</kbd>): napište část názvu poznámky a stiskněte <kbd>enter</kbd>.
- **Hledat ve složce** (<kbd>cmd-shift-f</kbd>): najde text ve všech poznámkách složky v bočním panelu.
- **Hledání v poznámce** (<kbd>cmd-f</kbd>): už při psaní zvýrazní všechny shody.

## Karty {#tabs}

- Každá poznámka se otevře ve vlastní kartě. <kbd>cmd-w</kbd> ji zavře.
- Mezi kartami přepínáte klávesami <kbd>ctrl-tab</kbd> a <kbd>ctrl-shift-tab</kbd>, nebo <kbd>cmd-shift-]</kbd> a <kbd>cmd-shift-[</kbd>.
- Kliknutím pravým tlačítkem na kartu, nebo v nabídce Okno, zavřete ostatní karty, karty vpravo či vlevo, nebo všechny karty.

## Co dál {#next}

- [Klávesové zkratky](/docs/shortcuts/)
- [Nastavení](/docs/settings/)
- [Otázky a odpovědi](/docs/faq/)
