---
title: Sincroniza notas con Git en Washi, en ordenador y móvil
description: Configura Git en Washi: commit, pull, push y sincronización desde la barra lateral en Mac, Windows y Linux, y por HTTPS o SSH en iPhone, iPad y Android.
nav: Git y sincronización
h1: Git y sincronización
lead: Guarda tus notas en un repositorio Git y tendrás las mismas notas en todos tus ordenadores y móviles, con todo el historial.
---

Washi no tiene nube propia. Para tener las mismas notas en todas partes, guárdalas en un repositorio Git, por ejemplo uno privado en GitHub, GitLab o tu propio servidor. En iPhone y iPad, la otra opción es iCloud Drive.

## En el ordenador {#on-the-computer}

### Qué necesitas {#what-you-need}

Washi ejecuta el comando `git` instalado en el ordenador, así que se aplican tu configuración de Git, tus claves SSH y tus contraseñas guardadas.

| Sistema | Instalar Git |
|---|---|
| macOS | Ejecuta `xcode-select --install` en Terminal, o `brew install git` |
| Windows | Instala [Git for Windows](https://git-scm.com/download/win) |
| Linux | `sudo apt install git`, `sudo dnf install git` o el paquete de tu distribución |

### Configurar un repositorio {#set-up-a-repository}

Si tus notas ya están en un repositorio, ve directamente al paso 3.

1. Crea un repositorio privado vacío, por ejemplo en GitHub: **New repository**, llámalo `notes` y elige **Private**.
2. Clónalo en un terminal:
  ```bash
  git clone https://github.com/you/notes.git ~/Notes
  ```
3. En Washi, Archivo → Abrir carpeta (<kbd>cmd-shift-o</kbd>) y elige la carpeta.

En la parte inferior de la pestaña **Archivos** de la barra lateral aparece ahora el panel de Git: la rama, el número de archivos con cambios, un cuadro para el mensaje del commit y cuatro botones.

Si tus notas aún no están en un repositorio, puedes convertir su carpeta en uno con `git init` y luego `git remote add origin <address>`.

### El panel de Git {#the-git-panel}

| Botón | Qué hace | Equivale a |
|---|---|---|
| Commit | Guarda en el historial todos los cambios de la carpeta. | `git add -A` y `git commit` |
| Pull | Trae los commits del servidor y conserva tus cambios sin commit. | `git pull --rebase --autostash` |
| Push | Envía tus commits al servidor. | `git push` |
| Sincronizar | Commit, luego Pull y luego Push; se detiene en el primer problema. | los tres |

- **El mensaje del commit** es opcional. Si no escribes ninguno, Washi lo crea a partir de los nombres de los archivos, por ejemplo «Update notes: Plan.md and Ideas.md».
- <kbd>enter</kbd> en el cuadro del mensaje hace el commit.
- **Sin un remoto**, Sincronizar solo hace el commit.
- **Una rama que nunca se ha subido** va a `origin` (o al único remoto) y queda configurada para seguirlo, como haría `git push -u origin <branch>`.

Casi siempre basta con el botón **Sincronizar**: escribe, pulsa Sincronizar y el otro ordenador recibirá las notas en su siguiente sincronización.

### Letras de los archivos en la barra lateral {#file-letters-in-the-sidebar}

| Letra | Significado |
|---|---|
| M | Modificado desde el último commit |
| A | Añadido al próximo commit |
| U | Nuevo, todavía no está en Git |
| R | Renombrado |
| D | Eliminado |
| ! | En conflicto |

Las carpetas que contienen cambios también se marcan.

### Conflictos {#conflicts}

Cuando las mismas líneas han cambiado en dos ordenadores, Pull o Sincronizar se detiene y lo indica, por ejemplo: «Rebase detenido: conflictos en 1 archivos. Resuélvelos y pulsa Continuar.» Los archivos en conflicto se marcan con `!`.

1. Abre cada nota marcada. Git ha puesto en ella las dos versiones, entre líneas de marca:
  ```text
  <<<<<<< HEAD
  El texto del servidor
  =======
  Tu texto
  >>>>>>> Tu commit
  ```
2. Edita la nota para quedarte con lo que quieras, borra las líneas de marca y guarda.
3. Pulsa **Continuar**.

**Abortar**, en cambio, renuncia y lo deja todo como estaba antes del Pull.

### Iniciar sesión {#signing-in}

Si Washi dice «Git no ha podido iniciar sesión en el remoto», es que Git todavía no tiene acceso al repositorio en este ordenador. Configúralo una vez en un terminal; después Washi usará ese mismo inicio de sesión. Sirve cualquiera de estas opciones:

- **GitHub CLI:** `gh auth login` y después `gh auth setup-git`.
- **SSH:** crea una clave con `ssh-keygen -t ed25519`, añade la clave pública a tu cuenta (en GitHub: Settings → SSH and GPG keys) y clona con la dirección `git@github.com:you/notes.git`.
- **Un gestor de credenciales:** Git for Windows y el llavero del Mac recuerdan la contraseña o el token tras el primer `git pull` en un terminal.

## En iPhone, iPad y Android {#on-iphone-ipad-and-android}

Las apps móviles no necesitan tener Git instalado: la sincronización viene integrada.

### Iniciar sesión con GitHub {#sign-in-with-github}

1. Abre Ajustes → **Dónde guardar las notas** → **Repositorio Git**.
2. Toca **Iniciar sesión con GitHub** y luego **Copiar código y abrir GitHub**.
3. Pega el código en la página de GitHub y permite el acceso. Washi espera y continúa solo.
4. Elige un repositorio para las notas, o toca **Nuevo repositorio** para crear uno; puede ser privado.

Washi clona el repositorio en una carpeta del dispositivo y guarda allí tus notas.

### Cualquier otro servidor Git {#any-other-git-server}

Elige **Otro servidor** o **Configurar manualmente** y rellena:

- **Dirección**: `https://…/notes.git` o `git@…:you/notes.git`.
- **Rama**: déjala vacía para usar la predeterminada del repositorio.
- Para una dirección HTTPS, el **Nombre de usuario** y un **Token de acceso**: un token de acceso personal con permiso de lectura y escritura en el repositorio. El token se guarda en el llavero en iPhone y iPad, y cifrado en Android.
- Para una dirección SSH, una **Clave SSH**: toca **Crear clave**, luego **Copiar clave pública**, y añádela al servidor. En GitHub está en Settings → SSH and GPG keys, o en las deploy keys del repositorio con acceso de escritura. También puedes tocar **Pegar clave privada** para usar una clave que ya tengas, con su frase de contraseña si la tiene.
- El **Nombre del autor** y el **Correo del autor** para tus commits.

Después toca **Clonar y usar**.

### Cómo funciona la sincronización en el móvil {#how-mobile-sync-works}

- Con **Sincronizar automáticamente** activado, Washi sincroniza al abrirse y cada vez que sales de una nota.
- El botón **Sincronizar** de Ajustes sincroniza en cualquier momento.
- La sincronización hace commit de tus cambios, trae los del servidor y envía los tuyos.
- Nunca se detiene por un conflicto. Si una nota ha cambiado en los dos lados, tu versión se queda y la del servidor se guarda al lado como `Plan (conflict 3f2a9c1).md`. Compáralas, quédate con lo que quieras y borra la copia.
- Si la clave SSH de un servidor no es la que tenía antes, Washi se niega a conectarse y lo indica, para protegerte de un servidor falso.

## Sin Git {#without-git}

- **iCloud Drive** (iPhone, iPad y Mac): en iOS, elige Ajustes → Dónde guardar las notas → **iCloud Drive**. En el Mac, abre la carpeta de iCloud Drive en Washi con Archivo → Abrir carpeta.
- **Cualquier carpeta sincronizada**: las carpetas de Dropbox, OneDrive, Google Drive o Syncthing funcionan como cualquier otra carpeta del ordenador. Ábrelas con Archivo → Abrir carpeta.
