# Microsoft Store

Besides the MSI and the zip on GitHub, Washi for Windows ships through the
Microsoft Store as an MSIX package of the same `washi.exe`. The Store signs
the package itself, so people who install from the Store see neither
SmartScreen's "Windows protected your PC" nor a UAC prompt naming an
unknown publisher. The package installs for one user, without
administrator rights, and the Store keeps it up to date (Washi has no
updater of its own).

| | |
|---|---|
| Store name | Washi — Markdown Notes ("Washi" alone is taken) |
| Store ID | `9NPTHDZB5XG0` |
| Store page | https://apps.microsoft.com/detail/9NPTHDZB5XG0 |
| Package name | `AlexMalikov.WashiMarkdownNotes` |
| Publisher | `CN=2A7C8A0F-BF40-48FF-8E7C-E33491A59D34` (Alex Malikov) |
| Package family name | `AlexMalikov.WashiMarkdownNotes_q6tx44cxyzswt` |

The account is an individual developer account in Partner Center
(registered free at <https://storedeveloper.microsoft.com> with an ID and a
selfie).

## Files

| File | What it is |
|---|---|
| `packaging/windows/msix/AppxManifest.xml` | The manifest template |
| `packaging/windows/msix/identity.psd1` | Name, publisher and display names from Partner Center |
| `packaging/windows/msix/Assets/` | The logos, rendered from `assets/icon.svg` |
| `packaging/windows/build-msix.ps1` | Makes the `.msix` from a built `washi.exe` |
| `packaging/windows/test-msix.ps1` | Signs a copy with a throwaway certificate, installs, starts and removes it |
| `packaging/windows/sdk-tool.ps1` | Finds `makeappx.exe`, `makepri.exe` and `signtool.exe` in the Windows SDK |

The package:

- runs `washi.exe` as a full-trust desktop app (`runFullTrust`);
- requires Windows 10 version 2004 (build 19041) or later, x64;
- offers Washi under **Open with** for `.md` and `.markdown` files. It does
  not make itself the default app; Windows lets the user choose that. The
  app itself writes nothing to the registry;
- adds the alias `washi.exe`, so `washi notes.md` works in a terminal;
- lists the app's 34 UI languages, taken from `crates/l10n/locales`;
- takes its version from `[workspace.package] version` in `Cargo.toml`,
  with a fourth part of 0, which the Store requires (1.7.0 → `1.7.0.0`).

The logos are generated files; after changing `assets/icon.svg`, render
them again:

```sh
cargo run -p xtask -- msix-assets
```

## Builds

Every Windows build in CI (`.github/workflows/build.yml`, job **Windows
x64**) also makes the Store package:

1. **Store package:** `build-msix.ps1` writes the manifest, builds
   `resources.pri` with `makepri` (so Windows picks the right logo size),
   and packs `Washi-<version>-windows-x64.msix` with `makeappx`. The package
   is not signed: Partner Center takes it unsigned and signs it.
2. **Install and start the Store package:** `test-msix.ps1` signs a copy
   with a self-signed certificate whose subject is the manifest's publisher,
   trusts it on the runner, installs the copy with `Add-AppxPackage`, and
   starts it through its `washi.exe` alias. It checks that the app is
   still running after 20 seconds, that a second launch hands its file to
   the first one and exits, where the session folder ended up, and that
   uninstalling removes the package and its alias. The screenshot is in
   the `screenshot-windows-x64-msix` artifact.
3. The package is uploaded as the artifact
   `msstore-Washi-<version>-windows-x64`. Its name does not start with
   `Washi-`, so it never goes to the GitHub release: nobody could install
   an unsigned package from there.

To build only Windows (one Windows runner instead of a full run):

```sh
gh workflow run build.yml -R alexrett/washi -r <branch> -f windows_only=true
```

A release run (see [Releasing](releasing.md)) makes the package for the
release's version. Download it from the run:

```sh
gh run download <run-id> -R alexrett/washi -n msstore-Washi-<version>-windows-x64
```

To build it on a Windows machine with the Windows SDK:

```powershell
cargo build --release --locked --target x86_64-pc-windows-msvc -p washi
packaging/windows/build-msix.ps1 -Exe target/x86_64-pc-windows-msvc/release/washi.exe -Out Washi.msix
```

Run `test-msix.ps1` only on a machine you can throw away (a VM): it needs
an administrator, adds and removes a certificate in the machine's
Trusted People store, and runs in Windows PowerShell (`powershell.exe`),
whose Appx module installs packages.

### Versions

Each package sent to the Store must have a higher version than the one
before it, and the fourth part must stay 0. A fix for the Store alone is
therefore a new release (1.7.0 → 1.7.1), not a rebuild of the same version.

## How Washi behaves in the package

- **Data folder.** Washi keeps settings, the keymap, themes, the session
  (unsaved texts) and the Pandoc it downloads in
  `%APPDATA%\dev.malikov.washi`. Inside a package, Windows writes new files
  there into the package's own folder,
  `%LOCALAPPDATA%\Packages\AlexMalikov.WashiMarkdownNotes_q6tx44cxyzswt\LocalCache\Roaming\dev.malikov.washi`,
  and shows them to Washi at the usual path. Other programs don't see
  them, and uninstalling the app deletes them, unsaved texts included.
  Files that were already in the real `%APPDATA%\dev.malikov.washi` (left
  by the MSI version) stay visible to the Store copy, so moving from the
  MSI to the Store keeps settings and unsaved texts. Uninstall the MSI
  copy afterwards and don't run both: while the Store copy runs, a launch
  of the MSI copy cannot see it and starts a second app instead of handing
  its file over.
- **One running app.** A second launch (Explorer starts one per file)
  finds the running app through a port file in `%TEMP%`. Both launches of
  the Store copy see the same file, so the handover works as in the MSI
  (CI checks it).
- **Printing.** File → Print writes a PDF and opens it in the system's PDF
  viewer. A file the package writes to `%TEMP%` may be invisible to that
  viewer, so the Store copy writes it to the package's
  `TempState` folder instead (`crates/app/src/packaged.rs`).
- **Pandoc.** EPUB, LaTeX, OpenDocument and RTF export use Pandoc. As in
  the other builds, Washi offers to download the official Pandoc release
  from GitHub into its data folder. Store policies 10.2.2 and 10.2.3 are
  strict about downloading code and offering third-party software, so the
  listing says so at the top of the description and in the notes for
  certification. If certification refuses it, the fallback is to turn the
  download off in the Store build and only use a Pandoc installed by the
  user (on `PATH`, in `%LOCALAPPDATA%\Pandoc` or `%ProgramFiles%\Pandoc`).

## Submitting

Nothing is submitted automatically (see [Uploading from CI](#uploading-from-ci-later)). For each release:

1. Download the `.msix` (see [Builds](#builds)).
2. Partner Center → Apps and games → Washi — Markdown Notes → start a
   submission (or **Update** on the last one).
3. Fill in the sections below. After the first submission most of them
   carry over; usually only **Packages** and **What's new** change.
4. **Submit for certification.** Certification usually takes up to three
   business days.

### Pricing and availability

- Markets: all markets.
- Visibility: public, discoverable in the Store.
- Pricing: free; no free trial.
- Publish: as soon as it passes certification (or choose a manual release).

### Properties

- Category: **Productivity**.
- Personal data: **yes** (Washi reads the user's files and can sign in to
  GitHub), with the privacy policy URL
  `https://washi.malikov.tech/privacy/`. The Store requires one for every
  Win32 app (policy 10.5.1).
- Website: `https://washi.malikov.tech/`
- Support contact info: `https://github.com/alexrett/washi/issues`
- System requirements: keyboard and mouse recommended.
- Product declarations:
  - keep "install on alternate drives" and "OneDrive backups";
  - turn off "record and broadcast clips", which is for games only;
  - turn on "generative AI features", since the listing offers the AI
    assistant.

### Age ratings

Fill in the IARC questionnaire:

- Category: **All other app types** (not a game, not social networking
  or communication).
- Restricted content in the package: **no**.
- Users interact or share content with each other in the app: **no**.
  Notes stay on the computer or go to the user's own Git repository.
- Content from outside the package: **yes**, because the questionnaire
  names AI-generated content. The follow-ups (violence, sexual content,
  language, drugs) are all **no**.
- Age-restricted goods, location sharing, digital purchases, cash
  rewards, web browser or search engine, news or education: all **no**.
- Ratings from a board directly, or physical media: **no**.

Result of the first submission: IARC 3+, ESRB Everyone, PEGI 3, USK 0.
Saving the ratings needs a tick confirming that you accept the IARC terms
and are of age, which only the account owner may give.

### Packages

Upload `Washi-<version>-windows-x64.msix`. Partner Center warns that
`runFullTrust` needs approval; the reason goes in Submission options.
Device families: Windows 10/11 Desktop only.

### Store listing (English, United States)

The package declares the app's 34 UI languages, so Partner Center lists
all of them under Store listings and wants a listing for each. For now,
remove every language except English (United States) under **Add or
remove languages**: customers in other languages see the English listing,
and the app itself still runs in their language. Add other languages
later, with texts adapted from `store/content/<lang>/store.json`.

**Description** (the Pandoc note must stay near the top):

```text
Washi is a calm, fast Markdown editor for Windows. You write and see formatted text — headings, lists, tables, code and math — while every note stays a plain .md file you can open anywhere.

Note: export to EPUB, LaTeX, OpenDocument and RTF uses Pandoc, a free program by its own authors. If Pandoc is not installed, Washi asks before downloading the official build from Pandoc's GitHub releases into its own folder. Export to PDF, Word, HTML and slides needs nothing extra.

WRITE
• Formatted editing: no preview pane, no syntax clutter
• Tables you edit cell by cell, task lists, quotes and callouts
• Code blocks with highlighting for dozens of languages
• Math formulas and Mermaid diagrams
• Footnotes and links between notes ([[wiki links]])
• Spelling, word count, focus and typewriter modes, themes

ORGANIZE
• Open a folder of notes: file tree, outline, search across every note, find and replace
• Tabs, several windows, and two notes side by side
• Unsaved tabs survive closing the app, crashes and restarts

YOUR FILES, YOUR WAY
• Notes are ordinary files in ordinary folders: no database, no lock-in
• Any Git repository: sign in with GitHub or use HTTPS or SSH. Washi commits, pulls and pushes for you, and keeps both versions if an edit conflicts

SHARE AND PRESENT
• Export to PDF, Word, HTML and slides, or print
• Present a note as slides

ASSISTANT
• Improve, translate or summarize text with an AI command-line tool you already have: Claude Code, Codex, Gemini CLI or Ollama

Free and open source (Apache 2.0). No account, no tracking, no ads.
```

**Short description:**

```text
A Markdown editor that shows formatted text as you type. Every note stays a plain .md file.
```

**Product features** (one per line, no bullets):

```text
Formatted Markdown editing without a preview pane
Tables, task lists, code blocks, math and Mermaid diagrams
Folders, search across notes, find and replace, outline
Tabs, several windows and notes side by side
Unsaved tabs survive crashes and restarts
Git sync with GitHub or any HTTPS or SSH server
Export to PDF, Word, HTML and slides
34 languages, right-to-left scripts included
```

**Search terms** (at most seven; type each and press Enter. The field
rejects a bare "markdown", which is in the product name, so it takes
"markdown editor"):

```text
markdown editor, notes, editor, md, writing, git, latex
```

**Copyright and trademark info:** `© 2026 Alex Malikov`

**Additional license terms:** `Apache License 2.0: https://github.com/alexrett/washi/blob/main/LICENSE`

**What's new:** leave empty for the first submission; later, the release's
notes.

**Screenshots:** at least one, 1366×768 or larger, of the Windows app (not
the Mac one); four or more are better. CI takes them (there is no Windows
machine at hand): run the Windows build with `windows_shots`,

```sh
gh workflow run build.yml -R alexrett/washi -r <branch> -f windows_only=true -f windows_shots=true
```

and download the `store-shots-windows` artifact. `store/tools/shoot_windows.py`
opens the demo notes of `store/content/en` in the built `washi.exe`, as
`shoot_mac.py` does on a Mac (same scenes: writing, tables, formulas, dark
theme), sets the window to 1600×900 and captures it. Captions, from
`store/content/en/store.json`:

| Shot | Caption |
|---|---|
| `01-write.png` | Write Markdown, see it formatted |
| `02-tables.png` | Tables, tasks and code |
| `03-math.png` | Formulas and diagrams |
| `04-dark.png` | Easy on the eyes, day and night |

### Submission options

Publishing: as soon as it passes certification (the default).

**Restricted capabilities** (runFullTrust), the reason Partner Center asks
for. The field takes at most 500 characters:

```text
Washi is a Win32 desktop Markdown editor written in Rust; washi.exe is the whole app, so it is packaged as full trust. It needs this to open and save .md files and folders wherever the user keeps them (including files opened from File Explorer or the command line), sync notes with the user's own Git repository through their Git credentials and SSH agent, run tools the user installed (Pandoc, AI command-line tools) when asked, and print. No services, drivers, autostart or system changes.
```

**Notes for certification** go under Product management → Additional
testing info (Submission options only links there):

```text
Washi is a free, open-source Markdown editor (https://github.com/alexrett/washi, Apache 2.0). No account or sign-in is needed: use File > New, or File > Open on any .md file. Optional features need the tester's own setup: Git sync needs a Git repository; the AI assistant needs an AI command-line tool installed by the user. EPUB, LaTeX, OpenDocument and RTF export use Pandoc: if it is not installed, Washi asks before downloading the official Pandoc release from https://github.com/jgm/pandoc/releases into its own data folder (disclosed in the description). PDF, Word, HTML and slide export work without it.
```

## Uploading from CI (later)

CI only builds the package; a person uploads it. Uploads can be automated
once the app is live in the Store: the Store submission API (and the
`msstore` CLI on top of it) works only for an app whose first submission
was made and published in Partner Center. It then needs:

1. An app registration in Microsoft Entra ID, associated with the Partner
   Center account (Account settings → Tenants), added under Account
   settings → Users with the **Manager** role.
2. Repository secrets with its tenant ID, client ID and client secret, and
   the account's seller ID.
3. A job after the Windows build that runs
   `msstore publish Washi-<version>-windows-x64.msix -id 9NPTHDZB5XG0`
   (Microsoft's action is `microsoft/microsoft-store-apppublisher`). Without
   `--noCommit` it sends the submission to certification; with it, the
   submission stays a draft to check in Partner Center.

Microsoft's pages don't say whether an individual developer account (which
signs in with a personal Microsoft account) can associate an Entra ID
tenant; try it under Account settings → Tenants after the first release.

## Policies to keep in mind

- **10.2.2 / 10.2.3** (no code downloaded to change the app, no offers to
  install software by others): the Pandoc download, see above.
- **10.5.1** (privacy policy): the policy at
  `https://washi.malikov.tech/privacy/` (`site/privacy.html`) must list
  everything Washi connects to, Pandoc's download included.
- **10.1** (accurate listing): screenshots must show the Windows app.
