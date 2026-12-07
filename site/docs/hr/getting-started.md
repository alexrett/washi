---
title: Prvi koraci u Washiju: instalacija, otvaranje, pisanje
description: Instalirajte Washi na Mac, Windows ili Linux, otvorite mapu s Markdown bilješkama, napišite prvu bilješku i upoznajte spremanje, kartice i Brzo otvaranje.
nav: Prvi koraci
h1: Prvi koraci
lead: Instalirajte Washi, otvorite mapu s bilješkama i napišite prvu bilješku za nekoliko minuta.
---

## Instalacija {#install}

| Sustav | Kako |
|---|---|
| macOS 13 ili noviji | Preuzmite DMG ili pokrenite `brew install --cask alexrett/tap/washi`. Pogledajte [Washi za Mac](/mac/). |
| Windows 10 ili noviji, 64-bitni | Instalirajte ga iz trgovine [Microsoft Store](https://apps.microsoft.com/detail/9NPTHDZB5XG0), pokrenite instalacijski program ili prijenosni `washi.exe`. Pogledajte [Washi za Windows](/windows/). |
| Linux (Ubuntu 22.04, Debian 12, Fedora 36 ili noviji) | Instalirajte paket `.deb` ili `.rpm` ili raspakirajte arhivu. Pogledajte [Washi za Linux](/linux/). |
| iPhone i iPad, iOS 17 ili noviji | [App Store](https://apps.apple.com/app/id6842877409). |
| Android 12 ili noviji | [Google Play](https://play.google.com/store/apps/details?id=dev.malikov.washi). |

Washi je besplatan na svim platformama. Nema računa, oglasa ni praćenja.

## Otvorite bilješke {#open-your-notes}

Washi radi s datotekama koje su već na vašem disku. Nema biblioteke u koju treba nešto uvoziti.

- **Mapa.** Datoteka → Otvori mapu (<kbd>cmd-shift-o</kbd>) prikazuje mapu u rubnom stupcu. Kliknite bilješku da je otvorite.
- **Jedna datoteka.** Datoteka → Otvori (<kbd>cmd-o</kbd>) ili povucite datoteku na prozor.
- **Nedavna datoteka ili mapa.** Datoteka → Otvori nedavno.
- **Iz terminala na Macu.** `open -a Washi notes.md folder/` otvara datoteke kao kartice, a mapu u rubnom stupcu.

Da bi Washi otvarao `.md` datoteke dvostrukim klikom, kliknite **Postavi kao zadano** na traci s pitanjem „Otvarati Markdown datoteke u Washiju prema zadanim postavkama?“ ili upotrijebite Postavke → Datoteke → Markdown datoteke. **Ne sada** trajno skriva traku; gumb u Postavkama ostaje.

## Pisanje {#write}

Pritisnite <kbd>cmd-n</kbd> za novu karticu i počnite tipkati. Markdown se pretvara u oblikovanje dok pišete:

```markdown
# Popis za kupnju

- [ ] Kruh
- [x] **Svježe** mlijeko
```

Ovdje `# ` postaje naslov, `- [ ] ` potvrdni okvir, a `**Svježe**` podebljani tekst. Datoteka zadržava Markdown, pa je može pročitati bilo koji drugi uređivač. Sve što možete upisati opisano je u [Pisanju u Markdownu](/docs/writing/).

## Spremanje {#save}

- <kbd>cmd-s</kbd> sprema. Prvi put Washi traži naziv i mapu.
- <kbd>cmd-shift-s</kbd> sprema kopiju pod drugim nazivom.
- Traka stanja prikazuje **izmijenjeno** dok bilješka ima nespremljene promjene i **spremljeno** kad je na disku.

Zatvaranjem aplikacije ne možete izgubiti nespremljeni tekst. Nespremljene kartice čuvaju se i vraćaju pri sljedećem pokretanju, čak i nakon rušenja.

Pri spremanju Washi zapisuje samo dijelove koje ste promijenili. Blokovi koje niste uređivali ostaju potpuno isti, do bajta, pa datoteka napisana u drugom uređivaču zadržava svoj stil.

Ako se bilješka promijeni na disku dok u Washiju ima nespremljene izmjene, traka pita koju verziju zadržati: **Učitaj s diska** ili **Zadrži moju verziju**.

## Pronalaženje bilješke {#find-a-note}

- **Brzo otvaranje** (<kbd>cmd-p</kbd>): upišite dio naziva bilješke i pritisnite <kbd>enter</kbd>.
- **Traži u mapi** (<kbd>cmd-shift-f</kbd>): pronalazi tekst u svim bilješkama mape u rubnom stupcu.
- **Traženje u bilješci** (<kbd>cmd-f</kbd>): ističe svako podudaranje dok tipkate.

## Kartice {#tabs}

- Svaka se bilješka otvara u vlastitoj kartici. <kbd>cmd-w</kbd> je zatvara.
- <kbd>ctrl-tab</kbd> i <kbd>ctrl-shift-tab</kbd> ili <kbd>cmd-shift-]</kbd> i <kbd>cmd-shift-[</kbd> prebacuju između kartica.
- Desnim klikom na karticu ili putem izbornika Prozor zatvorite ostale kartice, kartice desno ili lijevo ili sve kartice.

## Dalje {#next}

- [Tipkovnički prečaci](/docs/shortcuts/)
- [Postavke](/docs/settings/)
- [Pitanja i odgovori](/docs/faq/)
