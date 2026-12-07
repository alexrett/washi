---
title: Washin käytön aloitus: asenna, avaa, kirjoita, tallenna
description: Asenna Washi Macille, Windowsille tai Linuxille, avaa Markdown-muistiinpanojen kansio, kirjoita ensimmäinen muistiinpano ja opi tallennus ja välilehdet.
nav: Aloittaminen
h1: Aloittaminen
lead: Asenna Washi, avaa muistiinpanokansio ja kirjoita ensimmäinen muistiinpanosi muutamassa minuutissa.
---

## Asennus {#install}

| Järjestelmä | Näin |
|---|---|
| macOS 13 tai uudempi | Lataa DMG tai suorita `brew install --cask alexrett/tap/washi`. Katso [Washi Macille](/mac/). |
| Windows 10 tai uudempi, 64-bittinen | Asenna se [Microsoft Store](https://apps.microsoft.com/detail/9NPTHDZB5XG0)sta, suorita asennusohjelma tai kannettava `washi.exe`. Katso [Washi Windowsille](/windows/). |
| Linux (Ubuntu 22.04, Debian 12, Fedora 36 tai uudempi) | Asenna `.deb`- tai `.rpm`-paketti tai pura arkisto. Katso [Washi Linuxille](/linux/). |
| iPhone ja iPad, iOS 17 tai uudempi | [App Store](https://apps.apple.com/app/id6842877409). |
| Android 12 tai uudempi | [Google Play](https://play.google.com/store/apps/details?id=dev.malikov.washi). |

Washi on ilmainen kaikilla alustoilla. Ei tiliä, ei mainoksia eikä seurantaa.

## Avaa muistiinpanosi {#open-your-notes}

Washi käsittelee tiedostoja, jotka ovat jo levylläsi. Mitään kirjastoa, johon pitäisi tuoda, ei ole.

- **Kansio.** Arkisto → Avaa kansio (<kbd>cmd-shift-o</kbd>) näyttää kansion sivupalkissa. Avaa muistiinpano osoittamalla sitä.
- **Yksittäinen tiedosto.** Arkisto → Avaa (<kbd>cmd-o</kbd>), tai vedä tiedosto ikkunaan.
- **Viimeaikainen tiedosto tai kansio.** Arkisto → Avaa viimeaikainen.
- **Päätteestä Macilla.** `open -a Washi notes.md folder/` avaa tiedostot välilehtiin ja kansion sivupalkkiin.

Jos haluat, että Washi avaa `.md`-tiedostot kaksoisosoituksella, valitse **Aseta oletukseksi** palkissa, joka kysyy ”Avataanko Markdown-tiedostot oletuksena Washilla?”, tai käytä kohtaa Asetukset → Tiedostot → Markdown-tiedostot. **Ei nyt** piilottaa palkin pysyvästi; Asetusten painike jää paikalleen.

## Kirjoita {#write}

Avaa uusi välilehti painamalla <kbd>cmd-n</kbd> ja ala kirjoittaa. Markdown muuttuu muotoiluksi kirjoittaessasi:

```markdown
# Ostoslista

- [ ] Leipä
- [x] **Tuoretta** maitoa
```

Tässä `# ` tekee otsikon, `- [ ] ` valintaruudun ja `**Tuoretta**` lihavoidun tekstin. Tiedostoon jää Markdown, joten mikä tahansa muu editori pystyy lukemaan sen. Kaikki, mitä voit kirjoittaa, on kohdassa [Markdownin kirjoittaminen](/docs/writing/).

## Tallenna {#save}

- <kbd>cmd-s</kbd> tallentaa. Ensimmäisellä kerralla Washi kysyy nimeä ja kansiota.
- <kbd>cmd-shift-s</kbd> tallentaa kopion toisella nimellä.
- Tilarivillä lukee **muokattu**, kun muistiinpanossa on tallentamattomia muutoksia, ja **tallennettu**, kun se on levyllä.

Tallentamatonta tekstiä ei voi menettää sulkemalla sovelluksen. Tallentamattomat välilehdet säilyvät ja palaavat seuraavalla käynnistyskerralla, jopa kaatumisen jälkeen.

Tallentaessaan Washi kirjoittaa takaisin vain muuttamasi osat. Lohkot, joita et muokannut, pysyvät tavu tavulta ennallaan, joten toisessa editorissa kirjoitettu tiedosto säilyttää tyylinsä.

Jos muistiinpano muuttuu levyllä, kun sinulla on siinä tallentamattomia muutoksia Washissa, palkki kysyy, kumpi versio säilytetään: **Lataa levyltä** vai **Säilytä oma versio**.

## Etsi muistiinpano {#find-a-note}

- **Pika-avaus** (<kbd>cmd-p</kbd>): kirjoita osa muistiinpanon nimestä ja paina <kbd>enter</kbd>.
- **Etsi kansiosta** (<kbd>cmd-shift-f</kbd>): etsii tekstiä sivupalkin kansion kaikista muistiinpanoista.
- **Etsi muistiinpanosta** (<kbd>cmd-f</kbd>): korostaa kaikki osumat kirjoittaessasi.

## Välilehdet {#tabs}

- Jokainen muistiinpano avautuu omaan välilehteensä. <kbd>cmd-w</kbd> sulkee sen.
- <kbd>ctrl-tab</kbd> ja <kbd>ctrl-shift-tab</kbd> tai <kbd>cmd-shift-]</kbd> ja <kbd>cmd-shift-[</kbd> siirtävät välilehdeltä toiselle.
- Napsauta välilehteä hiiren oikealla painikkeella tai käytä Ikkuna-valikkoa, kun haluat sulkea muut välilehdet, oikean- tai vasemmanpuoleiset välilehdet tai kaikki välilehdet.

## Seuraavaksi {#next}

- [Pikanäppäimet](/docs/shortcuts/)
- [Asetukset](/docs/settings/)
- [Kysymyksiä ja vastauksia](/docs/faq/)
