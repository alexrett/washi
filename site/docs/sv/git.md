---
title: Synka anteckningar med Git i Washi på dator och mobil
description: Ställ in Git i Washi: committa, pulla, pusha och synka från sidofältet på Mac, Windows och Linux, och synka via HTTPS eller SSH på iPhone, iPad och Android.
nav: Git och synk
h1: Git och synk
lead: Förvara dina anteckningar i ett Git-arkiv, så finns samma anteckningar på alla datorer och telefoner, med hela historiken sparad.
---

Washi har inget eget moln. Om du vill ha samma anteckningar överallt förvarar du dem i ett Git-arkiv, till exempel ett privat arkiv på GitHub, GitLab eller din egen server. På iPhone och iPad är iCloud Drive det andra alternativet.

## På datorn {#on-the-computer}

### Det här behöver du {#what-you-need}

Washi kör kommandot `git` som är installerat på datorn, så dina egna Git-inställningar, SSH-nycklar och sparade lösenord gäller.

| System | Installera Git |
|---|---|
| macOS | Kör `xcode-select --install` i Terminal, eller `brew install git` |
| Windows | Installera [Git for Windows](https://git-scm.com/download/win) |
| Linux | `sudo apt install git`, `sudo dnf install git` eller din distributions paket |

### Skapa ett arkiv {#set-up-a-repository}

Om dina anteckningar redan finns i ett arkiv kan du hoppa till steg 3.

1. Skapa ett tomt privat arkiv, till exempel på GitHub: **New repository**, döp det till `notes`, välj **Private**.
2. Klona det i en terminal:
  ```bash
  git clone https://github.com/you/notes.git ~/Notes
  ```
3. I Washi väljer du Arkiv → Öppna mapp (<kbd>cmd-shift-o</kbd>) och väljer mappen.

Längst ned på fliken **Filer** i sidofältet visas nu Git-panelen: grenen, antalet ändrade filer, en ruta för commit-meddelandet och fyra knappar.

Anteckningar som ännu inte ligger i ett arkiv kan göras om till ett med `git init` i mappen och sedan `git remote add origin <address>`.

### Git-panelen {#the-git-panel}

| Knapp | Vad den gör | Samma som |
|---|---|---|
| Committa | Sparar alla ändringar i mappen i historiken. | `git add -A` och `git commit` |
| Pull | Hämtar commits från servern och behåller dina ändringar som inte är committade. | `git pull --rebase --autostash` |
| Push | Skickar dina commits till servern. | `git push` |
| Synka | Committa, sedan Pull, sedan Push, och stoppar vid första problemet. | alla tre |

- **Commit-meddelandet** är valfritt. Utan meddelande skriver Washi ett utifrån filnamnen, till exempel ”Update notes: Plan.md and Ideas.md”.
- <kbd>enter</kbd> i meddelanderutan committar.
- **Utan fjärrförråd** committar Synka bara.
- **En gren som aldrig har pushats** skickas till `origin` (eller det enda fjärrförrådet) och ställs in att följa det, som `git push -u origin <branch>` skulle göra.

För det mesta är **Synka** den enda knappen du behöver: skriv, tryck på Synka, så får den andra datorn anteckningarna vid nästa synkning.

### Bokstäver vid filerna i sidofältet {#file-letters-in-the-sidebar}

| Bokstav | Betydelse |
|---|---|
| M | Ändrad sedan senaste commit |
| A | Tillagd i nästa commit |
| U | Ny, inte i Git än |
| R | Bytt namn |
| D | Raderad |
| ! | I konflikt |

En mapp som innehåller ändringar markeras också.

### Konflikter {#conflicts}

När samma rader har ändrats på två datorer stoppar Pull eller Synka och säger det, till exempel ”Rebase stoppades: konflikter i 1 filer. Lös dem och välj sedan Fortsätt.” Filerna i konflikt markeras med `!`.

1. Öppna varje markerad anteckning. Git har lagt in båda versionerna i den, mellan markeringsrader:
  ```text
  <<<<<<< HEAD
  Texten från servern
  =======
  Din text
  >>>>>>> Din commit
  ```
2. Redigera anteckningen så att du behåller det du vill ha, radera markeringsraderna och spara.
3. Tryck på **Fortsätt**.

**Avbryt** ger i stället upp och återställer allt som det var före Pull.

### Logga in {#signing-in}

Om Washi säger ”Git kunde inte logga in på fjärrförrådet.” har Git på den här datorn ännu ingen åtkomst till arkivet. Ställ in det en gång i en terminal; därefter använder Washi samma inloggning. Vilket som helst av följande fungerar:

- **GitHub CLI:** `gh auth login`, sedan `gh auth setup-git`.
- **SSH:** skapa en nyckel med `ssh-keygen -t ed25519`, lägg till den publika nyckeln i ditt konto (på GitHub: Settings → SSH and GPG keys) och klona med adressen `git@github.com:you/notes.git`.
- **En lösenordshanterare:** Git for Windows och Macens nyckelring kommer ihåg lösenordet eller token efter första `git pull` i en terminal.

## På iPhone, iPad och Android {#on-iphone-ipad-and-android}

Mobilapparna behöver inte Git installerat: synkningen är inbyggd.

### Logga in med GitHub {#sign-in-with-github}

1. Öppna Inställningar → **Förvara anteckningar** → **Git-arkiv**.
2. Tryck på **Logga in med GitHub** och sedan **Kopiera koden och öppna GitHub**.
3. Klistra in koden på GitHub-sidan och tillåt åtkomst. Washi väntar och fortsätter av sig självt.
4. Välj ett arkiv för anteckningar, eller tryck på **Nytt arkiv** för att skapa ett; det kan vara privat.

Washi klonar arkivet till en mapp på enheten och förvarar dina anteckningar där.

### Andra Git-servrar {#any-other-git-server}

Välj **Annan server** eller **Ställ in manuellt** och fyll i:

- **Adress**: `https://…/notes.git` eller `git@…:you/notes.git`.
- **Gren**: lämna tomt för arkivets standardgren.
- För en HTTPS-adress, **Användarnamn** och en **Åtkomsttoken**: en personlig åtkomsttoken med läs- och skrivbehörighet till arkivet. Token sparas i Nyckelringen på iPhone och iPad och krypterad på Android.
- För en SSH-adress, en **SSH-nyckel**: tryck på **Skapa nyckel**, sedan **Kopiera publik nyckel**, och lägg till den på servern. På GitHub är det Settings → SSH and GPG keys, eller arkivets deploy keys med skrivbehörighet. Du kan också trycka på **Klistra in privat nyckel** för att använda en nyckel du redan har, med dess lösenfras om den har någon.
- **Författarnamn** och **Författarens e-post** för dina commits.

Tryck sedan på **Klona och använd**.

### Så fungerar synkning på mobilen {#how-mobile-sync-works}

- När **Synkronisera automatiskt** är på synkar Washi när appen öppnas och när du lämnar en anteckning.
- Knappen **Synka** i Inställningar synkar när som helst.
- Synkningen committar dina ändringar, hämtar serverns och skickar dina.
- Den stoppar aldrig vid en konflikt. När en anteckning har ändrats på båda håll behålls din version och serverns sparas bredvid som `Plan (conflict 3f2a9c1).md`. Jämför de två, behåll det du vill ha och radera kopian.
- Om en servers SSH-nyckel inte är densamma som förut vägrar Washi ansluta och säger det, för att skydda dig mot en falsk server.

## Utan Git {#without-git}

- **iCloud Drive** (iPhone, iPad och Mac): på iOS väljer du Inställningar → Förvara anteckningar → **iCloud Drive**. På Mac öppnar du iCloud Drive-mappen i Washi med Arkiv → Öppna mapp.
- **Valfri synkad mapp**: mappar i Dropbox, OneDrive, Google Drive eller Syncthing fungerar som alla andra mappar på datorn. Öppna dem med Arkiv → Öppna mapp.
