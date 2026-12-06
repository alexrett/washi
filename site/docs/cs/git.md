---
title: Synchronizace poznámek přes Git ve Washi
description: Nastavte Git ve Washi: commit, pull, push a synchronizace z bočního panelu na Macu, ve Windows a v Linuxu, a přes HTTPS nebo SSH na iPhonu, iPadu a Androidu.
nav: Git a synchronizace
h1: Git a synchronizace
lead: Mějte poznámky v repozitáři Git a tytéž poznámky se objeví na každém počítači i telefonu, včetně celé historie.
---

Washi nemá vlastní cloud. Chcete-li mít všude stejné poznámky, ukládejte je do repozitáře Git, například do soukromého na GitHubu, GitLabu nebo na vlastním serveru. Na iPhonu a iPadu je druhou možností iCloud Drive.

## Na počítači {#on-the-computer}

### Co potřebujete {#what-you-need}

Washi spouští příkaz `git` nainstalovaný v počítači, takže platí vaše vlastní nastavení Gitu, klíče SSH i uložená hesla.

| Systém | Instalace Gitu |
|---|---|
| macOS | Spusťte v Terminálu `xcode-select --install`, nebo `brew install git` |
| Windows | Nainstalujte [Git for Windows](https://git-scm.com/download/win) |
| Linux | `sudo apt install git`, `sudo dnf install git` nebo balíček vaší distribuce |

### Nastavení repozitáře {#set-up-a-repository}

Pokud už poznámky v repozitáři máte, přejděte rovnou ke kroku 3.

1. Vytvořte prázdný soukromý repozitář, například na GitHubu: **New repository**, pojmenujte ho `notes` a zvolte **Private**.
2. Naklonujte ho v terminálu:
  ```bash
  git clone https://github.com/you/notes.git ~/Notes
  ```
3. Ve Washi zvolte Soubor → Otevřít složku (<kbd>cmd-shift-o</kbd>) a vyberte tuto složku.

Ve spodní části záložky **Soubory** v bočním panelu se teď zobrazí panel Git: větev, počet změněných souborů, pole pro zprávu commitu a čtyři tlačítka.

Poznámky, které ještě nejsou v repozitáři, z něj uděláte příkazem `git init` v jejich složce a potom `git remote add origin <address>`.

### Panel Git {#the-git-panel}

| Tlačítko | Co dělá | Odpovídá |
|---|---|---|
| Commit | Uloží všechny změny ve složce do historie. | `git add -A` a `git commit` |
| Stáhnout změny (pull) | Stáhne commity ze serveru a zachová vaše necommitnuté změny. | `git pull --rebase --autostash` |
| Odeslat změny (push) | Odešle vaše commity na server. | `git push` |
| Synchronizovat | Commit, pak pull, pak push; zastaví se u prvního problému. | všem třem |

- **Zpráva commitu** je nepovinná. Bez ní ji Washi sestaví z názvů souborů, například „Update notes: Plan.md and Ideas.md“.
- <kbd>enter</kbd> v poli zprávy vytvoří commit.
- **Bez vzdáleného repozitáře** Synchronizovat jen vytvoří commit.
- **Větev, která ještě nikdy nebyla odeslána,** se odešle do `origin` (nebo do jediného vzdáleného repozitáře) a nastaví se, aby ho sledovala, stejně jako by to udělal `git push -u origin <branch>`.

Většinou vám stačí jediné tlačítko, **Synchronizovat**: napíšete, stisknete Synchronizovat a druhý počítač dostane poznámky při své příští synchronizaci.

### Písmena u souborů v bočním panelu {#file-letters-in-the-sidebar}

| Písmeno | Význam |
|---|---|
| M | Změněno od posledního commitu |
| A | Přidáno do příštího commitu |
| U | Nový, zatím není v Gitu |
| R | Přejmenováno |
| D | Smazáno |
| ! | V konfliktu |

Označena je i složka, ve které jsou změny.

### Konflikty {#conflicts}

Když se tytéž řádky změnily na dvou počítačích, pull nebo synchronizace se zastaví a oznámí to, například „Operace Rebase se zastavila: konflikty v souborech (1). Vyřešte je a pak klikněte na Pokračovat.“ Soubory v konfliktu jsou označené `!`.

1. Otevřete každou označenou poznámku. Git do ní vložil obě verze mezi značkovací řádky:
  ```text
  <<<<<<< HEAD
  Text ze serveru
  =======
  Váš text
  >>>>>>> Váš commit
  ```
2. Upravte poznámku tak, aby obsahovala, co chcete, smažte značkovací řádky a uložte.
3. Klikněte na **Pokračovat**.

**Přerušit** místo toho to vzdá a vrátí vše do stavu před stažením změn.

### Přihlášení {#signing-in}

Pokud Washi hlásí „Git se nemohl přihlásit ke vzdálenému repozitáři“, Git v tomto počítači zatím k repozitáři nemá přístup. Nastavte ho jednou v terminálu; Washi pak použije stejné přihlášení. Funguje kterákoli z těchto možností:

- **GitHub CLI:** `gh auth login`, potom `gh auth setup-git`.
- **SSH:** vytvořte klíč příkazem `ssh-keygen -t ed25519`, přidejte veřejný klíč ke svému účtu (na GitHubu: Settings → SSH and GPG keys) a klonujte pomocí adresy `git@github.com:you/notes.git`.
- **Správce přihlašovacích údajů:** Git for Windows a Klíčenka na Macu si heslo nebo token zapamatují po prvním `git pull` v terminálu.

## Na iPhonu, iPadu a Androidu {#on-iphone-ipad-and-android}

Mobilní aplikace nepotřebují nainstalovaný Git: synchronizace je vestavěná.

### Přihlášení přes GitHub {#sign-in-with-github}

1. Otevřete Nastavení → **Kam ukládat poznámky** → **Repozitář Git**.
2. Klepněte na **Přihlásit se přes GitHub** a pak na **Zkopírovat kód a otevřít GitHub**.
3. Vložte kód na stránce GitHubu a povolte přístup. Washi počká a pokračuje sám.
4. Vyberte repozitář pro poznámky, nebo klepnutím na **Nový repozitář** vytvořte nový; může být soukromý.

Washi repozitář naklonuje do složky v zařízení a poznámky ukládá tam.

### Jakýkoli jiný server Git {#any-other-git-server}

Zvolte **Jiný server** nebo **Nastavit ručně** a vyplňte:

- **Adresa**: `https://…/notes.git` nebo `git@…:you/notes.git`.
- **Větev**: nechte prázdné pro výchozí větev repozitáře.
- U adresy HTTPS **Uživatelské jméno** a **Přístupový token**: osobní přístupový token s právem čtení a zápisu do repozitáře. Na iPhonu a iPadu se token ukládá do Klíčenky, na Androidu zašifrovaný.
- U adresy SSH **Klíč SSH**: klepněte na **Vytvořit klíč**, pak na **Kopírovat veřejný klíč** a přidejte ho na server. Na GitHubu je to Settings → SSH and GPG keys, nebo deploy klíče repozitáře s právem zápisu. Nebo klepněte na **Vložit soukromý klíč** a použijte klíč, který už máte, i s heslem, pokud nějaké má.
- **Jméno autora** a **E-mail autora** pro vaše commity.

Pak klepněte na **Klonovat a používat**.

### Jak funguje synchronizace v mobilu {#how-mobile-sync-works}

- Se zapnutou volbou **Synchronizovat automaticky** se Washi synchronizuje při otevření a po opuštění poznámky.
- Tlačítko **Synchronizovat** v Nastavení synchronizuje kdykoli.
- Synchronizace vytvoří commit z vašich změn, stáhne změny ze serveru a odešle ty vaše.
- Na konfliktu se nikdy nezastaví. Když se poznámka změnila na obou stranách, vaše verze zůstane a verze ze serveru se uloží vedle ní jako `Plan (conflict 3f2a9c1).md`. Porovnejte je, ponechte, co chcete, a kopii smažte.
- Pokud klíč SSH serveru není ten, který měl dříve, Washi se odmítne připojit a oznámí to, aby vás ochránil před podvrženým serverem.

## Bez Gitu {#without-git}

- **iCloud Drive** (iPhone, iPad a Mac): v iOS zvolte Nastavení → Kam ukládat poznámky → **iCloud Drive**. Na Macu otevřete složku iCloud Drive ve Washi přes Soubor → Otevřít složku.
- **Jakákoli synchronizovaná složka**: složky Dropbox, OneDrive, Google Drive nebo Syncthing fungují jako kterákoli jiná složka v počítači. Otevřete je přes Soubor → Otevřít složku.
