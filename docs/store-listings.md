# Store listings

`store/` makes everything the App Store and Google Play listings need, in
the app's 34 languages: screenshots, the same screenshots under a headline,
Google Play's feature graphic and icon, and the listing texts. The
generated files go to `store/out/`, which is not in git.

## Sources

- `store/content/<lang>/notes/`: the demo notes the screenshots show,
  translated, file names included.
- `store/content/<lang>/store.json`:
  - `files`: which note each scene opens, and the word the search scene
    looks for;
  - `captions`: the headlines over the screenshots; `banner`: the feature
    graphic's lines;
  - `app_store`: name, subtitle, promotional text, keywords, description,
    what's new;
  - `play`: title, short and full description.
- `store/content/shared/`: pictures the notes of every language use.

Check a language against the stores' length limits and for missing
captions or notes:

```sh
store/tools/check.py [LANG…]
```

## Screenshots

1. **Build the apps:** `scripts/ios-sim.sh` for the simulators,
   `scripts/android.sh --install` for the emulator.
2. **Shoot:**

   ```sh
   store/tools/shoot.py DEVICE [LANG…]   # ios-phone, ios-tablet, ios-duo-outer, ios-duo-inner,
                                         # android-phone, android-tablet
   store/tools/shoot_mac.py [LANG…]      # the installed Mac app
   ```

   For each shot, the script puts the language's notes and settings into
   the app's container and opens the scene's note. Raw shots go to
   `store/out/raw/<device>/<lang>/`. `SCENES=write,math` limits a run to some
   scenes.

   Devices: the iPhone 17 Pro Max simulator (`WASHI_SIM_PHONE`, its UDID),
   the iPad Pro 13-inch simulator (`WASHI_SIM_TABLET`), the iPhone Duo
   simulator (`WASHI_SIM_DUO`), and an Android emulator running as
   `emulator-5554` (with a phone plugged in too, set
   `ANDROID_SERIAL=emulator-5554`). simctl can't fold the iPhone Duo: close it (Simulator ›
   Device › Posture) before `ios-duo-outer`, and open it flat before
   `ios-duo-inner`. The Mac shots use
   `/Applications/Washi.app` (or `WASHI_APP`) with a data folder of their
   own, so the Washi you use is not touched.

3. **Frame:** `store/tools/frame.py [LANG…]` puts each shot under its
   headline at the store's size and makes the Google Play feature graphic
   (1024×500) and icon (512×512). Text is drawn with AppKit
   (`compose.swift`), so every script works, right-to-left ones included.

   | Set | Size |
   |---|---|
   | App Store iPhone | 1320×2868 |
   | App Store iPad | 2064×2752 |
   | iPhone Duo, closed (outer screen) | 1398×2034 |
   | iPhone Duo, open (inner screen) | 2853×2007 |
   | Google Play phone | 1080×1920 |
   | Google Play tablet | 2560×1600 |

4. **Texts:** `store/tools/export_texts.py` writes one file per field and
   store language to `store/out/final/texts/`, in the layout fastlane uses.

The website keeps scaled copies of some shots in `site/img/`;
`site/build.py --images` regenerates them from `store/out/raw/`.

## Uploading

### App Store

`store/tools/app_store.py` uses an App Store Connect API key with the App
Manager role: `ASC_KEY_ID`, `ASC_ISSUER_ID`, and the `.p8` file in
`ASC_KEY_PATH`.

```sh
store/tools/app_store.py version   # version number and newest build
store/tools/app_store.py listing   # texts and screenshots
store/tools/app_store.py details   # categories, age rating, App Review notes
store/tools/app_store.py show      # what App Store Connect has now
store/tools/app_store.py submit    # send the version to App Review
```

`listing` fills three screenshot sets: iPhone, iPad and iPhone Duo. The Duo
set (`APP_IPHONE_DUO`) takes both of its screens, the open cards first, then
the closed ones, up to 10.

App Privacy ("Data Not Collected") has no API and is set in App Store
Connect.

### Google Play

`store/tools/play.py` uses the service account key in
`PLAY_SERVICE_ACCOUNT` (a path) or `PLAY_SERVICE_ACCOUNT_JSON` (the key
itself).

```sh
store/tools/play.py listing         # texts, screenshots, feature graphic, icon
store/tools/play.py details         # contact e-mail, website, default language
store/tools/play.py rollout internal
store/tools/play.py show
```

Read the warning about managed publishing in
[Releasing](releasing.md#after-the-run) before running these.

## Privacy

Washi collects no data: no accounts, analytics or ads. Notes stay on the
device, in the user's iCloud Drive, or in the Git server the user chooses.
The privacy policy is `site/privacy.html`, published at
<https://washi.malikov.tech/privacy/>.
