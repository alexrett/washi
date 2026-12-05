# Washi for Mac and the Mac App Store

**Decision (2026-12-05): not now.** The Mac app ships outside the store (Developer ID, notarized DMG, Homebrew), with every feature. This page keeps what a Mac App Store build would take, for when it comes up again.

## Why it is not a small step

Every Mac App Store app must run in the App Sandbox; the Developer ID build does not need it. In the sandbox the app's home is its container, and child processes inherit the sandbox. That breaks:

- **AI assistants** (`crates/ai`): they find `claude`, `codex`, `gemini` and `ollama` through the login shell's PATH and folders under `~`, and the CLIs read their own sign-ins from `~/.claude` and the like. None of that is reachable.
- **The git panel** (`crates/git`): it runs the `git` CLI so that the user's `~/.gitconfig`, `~/.ssh`, ssh-agent and credential helper work. None of them is visible. `crates/gitsync` (libgit2, its own keys and tokens, GitHub sign-in), which the phone apps use, would have to replace it.
- **Installing Pandoc** (`pandoc_setup.rs`): downloading and running code is against App Review rule 2.5.2. A bundled Pandoc would have to be built and signed with the app, and its GPL license checked against the store.
- **Reopening folders, tabs and Open Recent at launch**: they are stored as plain paths. They would need security-scoped bookmarks.
- **Saving a single file opened on its own**: `fsio::write_atomic` writes a temp file next to it, and the sandbox grants only the file itself. The same goes for creating `assets/` next to it.
- Smaller things: `open` for folders and binary files (use NSWorkspace), the one-time migration from `app.notewriter`, and fonts in `~/Library/Fonts` for PDF export.

These work as they are: open and save panels, drag and drop, opening from Finder, the data folder (it moves into the container), file watching, web pictures, printing, sharing, the clipboard, spelling and the single-instance socket.

## If it is done later

- A `mas` cargo feature for `crates/app` that leaves out the assistants and the Pandoc install, moves git to `crates/gitsync`, adds bookmarks and writes files in place.
- Entitlements: `app-sandbox`, `files.user-selected.read-write`, `files.bookmarks.app-scope`, `network.client`, `print`.
- Signing: the existing Apple Distribution certificate, a new Mac Installer Distribution certificate, and a Mac App Store provisioning profile. A `.pkg` built with `productbuild`, uploaded like the iOS build.
- The store listing: add macOS to the existing app record (universal purchase, one product page). The store build then uses the iOS bundle id `dev.malikov.washi.mobile`, which is registered for every platform. The DMG keeps `dev.malikov.washi`.

## Meanwhile

The iPad build is marked as able to run on Apple Silicon Macs, so the iPad app can show up in the Mac App Store. Turn it off in App Store Connect → Pricing and Availability → "iPhone and iPad Apps on Apple Silicon Macs" if it should not.
