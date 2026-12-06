---
title: Jegyzetek szinkronizálása Gittel a Washiban
description: Git a Washiban: commit, pull, push és szinkronizálás az oldalsávról Macen, Windowson és Linuxon, HTTPS-sel vagy SSH-val iPhone-on, iPaden és Androidon.
nav: Git és szinkronizálás
h1: Git és szinkronizálás
lead: Tárolja jegyzeteit Git-tárhelyen, és ugyanazok a jegyzetek jelennek meg minden számítógépén és telefonján, a teljes előzménnyel együtt.
---

A Washinak nincs saját felhője. Ha mindenhol ugyanazokat a jegyzeteket szeretné látni, tárolja őket Git-tárhelyen, például egy privát tárhelyen a GitHubon, a GitLabon vagy a saját szerverén. iPhone-on és iPaden az iCloud Drive a másik lehetőség.

## Számítógépen {#on-the-computer}

### Amire szükség van {#what-you-need}

A Washi a számítógépen telepített `git` parancsot futtatja, így a saját Git-beállításai, SSH-kulcsai és mentett jelszavai érvényesek.

| Rendszer | A Git telepítése |
|---|---|
| macOS | Futtassa a Terminálban: `xcode-select --install`, vagy `brew install git` |
| Windows | Telepítse a [Git for Windows](https://git-scm.com/download/win) programot |
| Linux | `sudo apt install git`, `sudo dnf install git` vagy a disztribúció saját csomagja |

### Tárhely beállítása {#set-up-a-repository}

Ha a jegyzetei már egy tárhelyen vannak, ugorjon a 3. lépésre.

1. Hozzon létre egy üres, privát tárhelyet, például a GitHubon: **New repository**, adja neki a `notes` nevet, és válassza a **Private** lehetőséget.
2. Klónozza egy terminálban:
  ```bash
  git clone https://github.com/you/notes.git ~/Notes
  ```
3. A Washiban válassza a Fájl → Mappa megnyitása (<kbd>cmd-shift-o</kbd>) menüpontot, és jelölje ki a mappát.

Az oldalsáv **Fájlok** lapjának alján megjelenik a Git-panel: az ág, a módosított fájlok száma, egy mező a commitüzenethez és négy gomb.

A még tárhelyen kívüli jegyzetek mappájából a `git init` paranccsal készíthet tárhelyet, majd ezt követően: `git remote add origin <address>`.

### A Git-panel {#the-git-panel}

| Gomb | Mire szolgál | Megfelelője |
|---|---|---|
| Commit | A mappa összes módosítását elmenti az előzményekbe. | `git add -A` és `git commit` |
| Pull | Letölti a szerverről a commitokat, a commitolatlan módosításait megtartva. | `git pull --rebase --autostash` |
| Push | Elküldi a commitjait a szerverre. | `git push` |
| Szinkronizálás | Commit, majd Pull, majd Push; az első problémánál megáll. | mindhárom |

- **A commitüzenet** nem kötelező. Ha nincs, a Washi a fájlnevekből ír egyet, például: „Update notes: Plan.md and Ideas.md”.
- Az üzenetmezőben az <kbd>enter</kbd> commitol.
- **Távoli tároló nélkül** a Szinkronizálás csak commitol.
- **Egy még soha nem pusholt ág** az `origin` (vagy az egyetlen távoli) tárolóba kerül, és követni kezdi azt, ahogy a `git push -u origin <branch>` tenné.

Legtöbbször csak a **Szinkronizálás** gombra van szükség: írjon, nyomja meg a Szinkronizálás gombot, és a másik számítógép a következő szinkronizáláskor megkapja a jegyzeteket.

### Betűjelek az oldalsávon {#file-letters-in-the-sidebar}

| Betű | Jelentés |
|---|---|
| M | Az utolsó commit óta módosítva |
| A | Hozzáadva a következő commithoz |
| U | Új, még nincs a Gitben |
| R | Átnevezve |
| D | Törölve |
| ! | Ütközésben |

A módosításokat tartalmazó mappák is jelölést kapnak.

### Ütközések {#conflicts}

Ha ugyanazok a sorok két számítógépen is megváltoztak, a Pull vagy a Szinkronizálás leáll, és jelzi ezt, például: „A(z) Rebase leállt: ütközések 1 fájlban. Javítsa őket, majd kattintson a Folytatás gombra.” Az ütköző fájlok `!` jelölést kapnak.

1. Nyissa meg az összes megjelölt jegyzetet. A Git mindkét változatot beleírta, jelölősorok közé:
  ```text
  <<<<<<< HEAD
  A szöveg a szerverről
  =======
  Az Ön szövege
  >>>>>>> Az Ön commitja
  ```
2. Szerkessze a jegyzetet úgy, hogy az maradjon benne, amit szeretne, törölje a jelölősorokat, és mentse.
3. Nyomja meg a **Folytatás** gombot.

A **Megszakítás** inkább feladja a műveletet, és mindent visszaállít a Pull előtti állapotba.

### Bejelentkezés {#signing-in}

Ha a Washi azt írja, hogy „A Git nem tudott bejelentkezni a távoli tárolóba”, akkor a számítógépen futó Git még nem fér hozzá a tárhelyhez. Állítsa be egyszer egy terminálban; a Washi ezután ugyanezt a bejelentkezést használja. Bármelyik módszer megfelel:

- **GitHub CLI:** `gh auth login`, majd `gh auth setup-git`.
- **SSH:** hozzon létre egy kulcsot az `ssh-keygen -t ed25519` paranccsal, adja hozzá a nyilvános kulcsot a fiókjához (a GitHubon: Settings → SSH and GPG keys), és klónozzon a `git@github.com:you/notes.git` címmel.
- **Hitelesítőadat-kezelő:** a Git for Windows és a Mac Kulcskarikája megjegyzi a jelszót vagy a tokent az első, terminálban futtatott `git pull` után.

## iPhone-on, iPaden és Androidon {#on-iphone-ipad-and-android}

A mobilappokhoz nem kell telepített Git: a szinkronizálás beépített.

### Bejelentkezés GitHubbal {#sign-in-with-github}

1. Nyissa meg a Beállítások → **Jegyzetek helye** → **Git-tárhely** lehetőséget.
2. Koppintson a **Bejelentkezés GitHubbal**, majd a **Kód másolása és a GitHub megnyitása** gombra.
3. Illessze be a kódot a GitHub oldalán, és engedélyezze a hozzáférést. A Washi vár, és magától folytatja.
4. Válasszon tárhelyet a jegyzeteknek, vagy koppintson az **Új tárhely** gombra egy új létrehozásához; ez lehet privát is.

A Washi a tárhelyet egy mappába klónozza az eszközön, és ott tárolja a jegyzeteit.

### Bármilyen más Git-szerver {#any-other-git-server}

Válassza a **Másik szerver** vagy a **Kézi beállítás** lehetőséget, és töltse ki:

- **Cím**: `https://…/notes.git` vagy `git@…:you/notes.git`.
- **Ág**: hagyja üresen a tárhely alapértelmezett ágához.
- HTTPS-címhez **Felhasználónév** és **Hozzáférési token**: egy személyes hozzáférési token, amely olvasási és írási jogot ad a tárhelyhez. A token iPhone-on és iPaden a Kulcskarikán, Androidon titkosítva tárolódik.
- SSH-címhez **SSH-kulcs**: koppintson a **Kulcs létrehozása**, majd a **Nyilvános kulcs másolása** gombra, és adja hozzá a kulcsot a szerverhez. A GitHubon ez a Settings → SSH and GPG keys, vagy a tárhely írási jogú deploy keys része. A **Privát kulcs beillesztése** gombbal egy meglévő kulcsot is használhat, a jelmondatával együtt, ha van neki.
- **Szerző neve** és **Szerző e-mail-címe** a commitokhoz.

Ezután koppintson a **Klónozás és használat** gombra.

### Hogyan működik a mobilos szinkronizálás {#how-mobile-sync-works}

- Ha az **Automatikus szinkronizálás** be van kapcsolva, a Washi megnyitáskor és egy jegyzetből való kilépés után szinkronizál.
- A Beállítások **Szinkronizálás** gombja bármikor szinkronizál.
- A szinkronizálás commitolja a módosításait, letölti a szerverét, és elküldi a sajátjait.
- Ütközésnél sosem áll le. Ha egy jegyzet mindkét oldalon megváltozott, az Ön változata a helyén marad, a szerveré pedig mellé kerül `Plan (conflict 3f2a9c1).md` néven. Hasonlítsa össze a kettőt, tartsa meg, amit szeretne, és törölje a másolatot.
- Ha egy szerver SSH-kulcsa nem egyezik a korábbival, a Washi nem csatlakozik, és ezt jelzi is, hogy megvédje egy hamis szervertől.

## Git nélkül {#without-git}

- **iCloud Drive** (iPhone, iPad és Mac): iOS-en válassza a Beállítások → Jegyzetek helye → **iCloud Drive** lehetőséget. Macen nyissa meg az iCloud Drive mappát a Washiban a Fájl → Mappa megnyitása menüponttal.
- **Bármilyen szinkronizált mappa**: a Dropbox, OneDrive, Google Drive vagy Syncthing mappák ugyanúgy működnek, mint bármely más mappa a számítógépen. Nyissa meg őket a Fájl → Mappa megnyitása menüponttal.
