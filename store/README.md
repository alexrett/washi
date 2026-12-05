# Store materials

Everything the App Store and Google Play listings need, in the app's 34 languages: screenshots of the app itself, the same screenshots under a headline, Google Play's feature graphic, and the listing texts.

## Sources

- `content/<lang>/notes/` holds the demo notes the screenshots show, translated, file names included.
- `content/<lang>/store.json` holds:
  - which of those notes each scene opens (`files`) and the word the search scene looks for;
  - the headlines over the screenshots (`captions`) and the feature graphic's lines (`banner`);
  - the listing texts: `app_store` (name, subtitle, promotional text, keywords, description, what's new) and `play` (title, short and full description).
- `content/shared/` holds pictures every language's notes use. `azulejos.png` comes from `tools/azulejo.py`.

`tools/check.py [LANG…]` checks a language: the stores' length limits, that every caption is there, and that the notes the scenes name exist.

## Making them

1. **Build the app.** Run `scripts/ios-sim.sh` for the simulators and `scripts/android.sh --install` for the emulator.
2. **Shoot.** Run `tools/shoot.py DEVICE [LANG…]`, where DEVICE is one of `ios-phone`, `ios-tablet`, `android-phone`, `android-tablet`.
   - For each shot it writes the language's notes into the app's container as a Git clone. It also writes the settings (language, theme) and `.screenshot-scene.json`, which `Washi::play_scene` reads at launch to open the scene's note or page.
   - It then launches the app and saves the screen to `store/out/raw/DEVICE/LANG/`.
   - The status bar is set to 9:41 with a full battery.
   - Devices:
     - iPhone 17 Pro Max simulator: the App Store's 6.9" size. Set `WASHI_SIM_PHONE` to its UDID.
     - iPad Pro 13-inch simulator: `WASHI_SIM_TABLET`.
     - The phone or tablet emulator, whichever runs as `emulator-5554`.
   - `SCENES=write,math` limits a run to those scenes.
   - **Mac:** run `tools/shoot_mac.py [LANG…]`. It needs no build: it starts `/Applications/Washi.app` (or `WASHI_APP`) once per shot, with a data folder of its own, so the Washi you work in is not touched. Each window is 1440×900 and shows on screen for a few seconds. The window alone is saved at 2880×1800, with transparent corners, to `store/out/raw/mac/LANG/`. The scenes are write, tables and math in light, and math in dark.
3. **Frame.** Run `tools/frame.py [LANG…]`.
   - It puts each raw shot under its headline at the store's size, as JPEG:
     - App Store iPhone: 1320×2868;
     - App Store iPad: 2064×2752;
     - Google Play phone: 1080×1920;
     - Google Play tablet: 2560×1600.
   - It also makes Google Play's 1024×500 feature graphic and 512×512 icon.
   - It compiles `tools/compose.swift`, which draws the text with AppKit, so every script works, right-to-left ones included.
4. **Texts.** Run `tools/export_texts.py`. It writes one file per field and store locale to `store/out/final/texts/{app-store,play}/<locale>/`, in the layout fastlane's `deliver` and `supply` read.

Everything generated goes to `store/out/`. It is not in git, and it is outside `target/`, so `cargo clean` leaves it alone: the shots change only when you run these tools again. The site keeps its own scaled copies in `site/img/`, which are in git (`site/build.py --images` remakes them from `store/out/raw/`).

## Uploading

- **App Store:** `tools/app_store.py listing` sends the texts and the iPhone and iPad screenshots to App Store Connect; `version` and `details` set the rest (see `docs/ios-release.md`).

## Still needed in the stores

- Google Play's content rating questionnaire. (The 512×512 icon is `store/out/final/play-icon.png`, made by `frame.py`.)
