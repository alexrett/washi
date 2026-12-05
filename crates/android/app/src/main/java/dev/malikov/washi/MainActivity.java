package dev.malikov.washi;

import android.content.ClipData;
import android.content.ClipDescription;
import android.content.ClipboardManager;
import android.content.Intent;
import android.net.Uri;
import android.os.Bundle;
import android.os.LocaleList;
import android.system.Os;
import android.view.KeyEvent;
import android.view.KeyCharacterMap;
import android.view.ViewConfiguration;
import android.view.ViewGroup;
import android.view.WindowInsets;
import android.view.WindowInsetsController;
import android.view.WindowManager;
import android.widget.FrameLayout;

import androidx.activity.OnBackPressedCallback;
import androidx.core.content.FileProvider;

import com.google.androidgamesdk.GameActivity;

import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.InputStream;
import java.util.ArrayList;

/**
 * Hosts Washi's GPUI window. The Rust side (libwashi.so, gpui-android) draws
 * into GameActivity's surface and calls the methods below through JNI.
 */
public class MainActivity extends GameActivity {
    static {
        System.loadLibrary("washi");
    }

    private TextInputView textInput;
    private Credentials credentials;
    private Spelling spelling;
    private OnBackPressedCallback back;

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        setEnvironment();
        credentials = new Credentials(this);
        spelling = new Spelling(this);
        super.onCreate(savedInstanceState);

        // Back goes to Rust while Washi has somewhere to go back to (a sheet,
        // a note, a folder); at the list Android closes the app as usual.
        back = new OnBackPressedCallback(false) {
            @Override
            public void handleOnBackPressed() {
                NativeBridge.nativeOnBack();
            }
        };
        getOnBackPressedDispatcher().addCallback(this, back);
        // Draw under the system bars and the keyboard: the Rust side lays the
        // page out inside the insets reported below.
        getWindow().setDecorFitsSystemWindows(false);
        getWindow().setSoftInputMode(WindowManager.LayoutParams.SOFT_INPUT_ADJUST_NOTHING);

        textInput = new TextInputView(this);
        ViewGroup content = findViewById(android.R.id.content);
        content.addView(textInput, new FrameLayout.LayoutParams(1, 1));

        getWindow().getDecorView().setOnApplyWindowInsetsListener((view, insets) -> {
            android.graphics.Insets bars = insets.getInsets(
                    WindowInsets.Type.systemBars() | WindowInsets.Type.displayCutout());
            android.graphics.Insets ime = insets.getInsets(WindowInsets.Type.ime());
            NativeBridge.nativeOnWindowInsetsChanged(NativeBridge.MAIN_WINDOW, bars.left, bars.top,
                    bars.right, bars.bottom, ime.bottom, isInMultiWindowMode());
            NativeBridge.nativeSetSoftKeyboardVisible(insets.isVisible(WindowInsets.Type.ime()));
            return view.onApplyWindowInsets(insets);
        });
    }

    /**
     * What the Rust side reads from the environment, set before it starts:
     * the user's languages (LANGUAGE, as on Linux), a writable temp folder,
     * and Android's CA certificates for libgit2's OpenSSL.
     */
    private void setEnvironment() {
        try {
            LocaleList locales = LocaleList.getDefault();
            StringBuilder languages = new StringBuilder();
            for (int i = 0; i < locales.size(); i++) {
                if (i > 0) languages.append(':');
                languages.append(locales.get(i).toLanguageTag());
            }
            Os.setenv("LANGUAGE", languages.toString(), true);
            Os.setenv("LANG", locales.get(0).toLanguageTag().replace('-', '_') + ".UTF-8", true);
            Os.setenv("TMPDIR", getCacheDir().getAbsolutePath(), true);
            File bundle = certificateBundle();
            if (bundle != null) Os.setenv("SSL_CERT_FILE", bundle.getAbsolutePath(), true);
        } catch (Exception e) {
            android.util.Log.w("washi", "environment", e);
        }
    }

    /**
     * Android's CA certificates as one PEM file for libgit2's OpenSSL: the
     * system folder names them by the old subject hash, which OpenSSL's
     * folder lookup doesn't use. Remade when the system's set changes.
     */
    private File certificateBundle() {
        File dir = new File("/system/etc/security/cacerts");
        File[] certs = dir.listFiles();
        if (certs == null || certs.length == 0) return null;
        File bundle = new File(getCacheDir(), "cacerts.pem");
        if (bundle.exists() && bundle.lastModified() >= dir.lastModified() && bundle.length() > 0) {
            return bundle;
        }
        File partial = new File(getCacheDir(), "cacerts.pem.part");
        try (java.io.FileOutputStream out = new java.io.FileOutputStream(partial)) {
            byte[] buffer = new byte[16 * 1024];
            for (File cert : certs) {
                try (java.io.FileInputStream in = new java.io.FileInputStream(cert)) {
                    for (int n; (n = in.read(buffer)) > 0; ) out.write(buffer, 0, n);
                    out.write('\n');
                }
            }
        } catch (java.io.IOException e) {
            android.util.Log.w("washi", "certificates", e);
            return null;
        }
        return partial.renameTo(bundle) ? bundle : null;
    }

    /**
     * Hardware Back (and adb's) is a key GameActivity would keep for itself
     * before Android 13; from 13 on, the system hands it to the dispatcher's
     * callback itself, and handling it here as well would go back twice.
     */
    private static boolean backIsKey() {
        return android.os.Build.VERSION.SDK_INT < android.os.Build.VERSION_CODES.TIRAMISU;
    }

    @Override
    public boolean onKeyDown(int keyCode, KeyEvent event) {
        if (keyCode == KeyEvent.KEYCODE_BACK && backIsKey()) {
            getOnBackPressedDispatcher().onBackPressed();
            return true;
        }
        return super.onKeyDown(keyCode, event);
    }

    @Override
    public boolean onKeyUp(int keyCode, KeyEvent event) {
        if (keyCode == KeyEvent.KEYCODE_BACK && backIsKey()) return true;
        return super.onKeyUp(keyCode, event);
    }

    // --- Called from Rust -------------------------------------------------

    /** Whether Back is Washi's (true) or Android's (closes the app). */
    public void setBackEnabled(boolean enabled) {
        runOnUiThread(() -> back.setEnabled(enabled));
    }

    public void setKeepScreenOn(boolean on) {
        runOnUiThread(() -> {
            if (on) {
                getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
            } else {
                getWindow().clearFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
            }
        });
    }

    public void setSoftKeyboardEnabled(boolean enabled) {}

    public void requestIme(boolean show) {
        runOnUiThread(() -> {
            if (show) {
                textInput.show();
            } else {
                textInput.hide();
            }
        });
    }

    public void restartImeForTarget(int kind) {
        runOnUiThread(() -> textInput.restart(kind));
    }

    public void updateImeTextState(String text, int textStart, int selStart, int selEnd, int compStart,
            int compEnd) {
        runOnUiThread(() -> textInput.update(text, textStart, selStart, selEnd, compStart, compEnd));
    }

    /** Touch slop and fling speed in dp, double tap and long press in ms. */
    public float[] gestureConfiguration() {
        ViewConfiguration config = ViewConfiguration.get(this);
        float density = getResources().getDisplayMetrics().density;
        return new float[] {
            config.getScaledTouchSlop() / density,
            config.getScaledMinimumFlingVelocity() / density,
            ViewConfiguration.getDoubleTapTimeout(),
            ViewConfiguration.getLongPressTimeout(),
        };
    }

    /** Dark bar icons on a light page. */
    public void setLightSystemBars(boolean light) {
        runOnUiThread(() -> {
            WindowInsetsController controller = getWindow().getInsetsController();
            if (controller == null) return;
            int mask = WindowInsetsController.APPEARANCE_LIGHT_STATUS_BARS
                    | WindowInsetsController.APPEARANCE_LIGHT_NAVIGATION_BARS;
            controller.setSystemBarsAppearance(light ? mask : 0, mask);
        });
    }

    /** gpui-android's row of terminal keys: Washi has none. */
    public void setProgrammingExtrasRowEnabled(boolean enabled) {}

    /** The character a hardware key types, 0 for none (KeyCharacterMap.get). */
    public int keyCharacter(int deviceId, int keyCode, int metaState) {
        try {
            return KeyCharacterMap.load(deviceId).get(keyCode, metaState);
        } catch (KeyCharacterMap.UnavailableException e) {
            return KeyCharacterMap.load(KeyCharacterMap.VIRTUAL_KEYBOARD).get(keyCode, metaState);
        }
    }

    /** A dead key's accent combined with the next character, 0 for none. */
    public int deadKeyCharacter(int accent, int c) {
        return KeyCharacterMap.getDeadChar(accent, c);
    }

    public void setCursorStyle(int style) {}

    public void setWindowTitle(String title) {}

    public void onFirstFrameDrawn() {}

    public void openUrl(String url) {
        runOnUiThread(() -> {
            try {
                startActivity(new Intent(Intent.ACTION_VIEW, Uri.parse(url)));
            } catch (Exception ignored) {
            }
        });
    }

    public String readClipboardText() {
        ClipboardManager clipboard = getSystemService(ClipboardManager.class);
        ClipData clip = clipboard.getPrimaryClip();
        if (clip == null || clip.getItemCount() == 0) {
            return null;
        }
        CharSequence text = clip.getItemAt(0).coerceToText(this);
        return text == null ? null : text.toString();
    }

    public void writeClipboardText(String text) {
        writeClipboard(text, null);
    }

    /** Text, with HTML for apps that take formatting. */
    public void writeClipboard(String text, String html) {
        ClipboardManager clipboard = getSystemService(ClipboardManager.class);
        clipboard.setPrimaryClip(html == null
                ? ClipData.newPlainText("Washi", text)
                : ClipData.newHtmlText("Washi", text, html));
    }

    public String readClipboardHtml() {
        ClipboardManager clipboard = getSystemService(ClipboardManager.class);
        ClipData clip = clipboard.getPrimaryClip();
        if (clip == null || clip.getItemCount() == 0) return null;
        return clip.getItemAt(0).getHtmlText();
    }

    /** When the clip with a picture was made; 0 when the clip has none. */
    public long clipboardImageTimestamp() {
        ClipboardManager clipboard = getSystemService(ClipboardManager.class);
        ClipDescription description = clipboard.getPrimaryClipDescription();
        if (description == null || !description.hasMimeType("image/*")) return 0;
        return Math.max(1, description.getTimestamp());
    }

    public ClipboardImage readClipboardImage() {
        ClipboardManager clipboard = getSystemService(ClipboardManager.class);
        ClipData clip = clipboard.getPrimaryClip();
        if (clip == null) return null;
        for (int i = 0; i < clip.getItemCount(); i++) {
            Uri uri = clip.getItemAt(i).getUri();
            if (uri == null) continue;
            String type = getContentResolver().getType(uri);
            if (type == null || !type.startsWith("image/")) continue;
            try (InputStream in = getContentResolver().openInputStream(uri)) {
                if (in == null) continue;
                ByteArrayOutputStream out = new ByteArrayOutputStream();
                byte[] buffer = new byte[64 * 1024];
                for (int n; (n = in.read(buffer)) > 0; ) out.write(buffer, 0, n);
                return new ClipboardImage(type, out.toByteArray());
            } catch (Exception e) {
                android.util.Log.w("washi", "clipboard picture", e);
            }
        }
        return null;
    }

    // --- Share ----------------------------------------------------------------

    /** The share sheet for files in the app's folders. */
    public void shareFiles(String[] paths) {
        runOnUiThread(() -> {
            ArrayList<Uri> uris = new ArrayList<>();
            String type = null;
            for (String path : paths) {
                try {
                    uris.add(FileProvider.getUriForFile(this, getPackageName() + ".files", new File(path)));
                } catch (Exception e) {
                    android.util.Log.w("washi", "share " + path, e);
                    continue;
                }
                String one = mimeType(path);
                type = type == null || type.equals(one) ? one : "*/*";
            }
            if (uris.isEmpty()) return;
            Intent send;
            if (uris.size() == 1) {
                send = new Intent(Intent.ACTION_SEND).putExtra(Intent.EXTRA_STREAM, uris.get(0));
            } else {
                send = new Intent(Intent.ACTION_SEND_MULTIPLE).putParcelableArrayListExtra(Intent.EXTRA_STREAM, uris);
            }
            send.setType(type);
            send.setClipData(ClipData.newRawUri(null, uris.get(0)));
            send.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION);
            startActivity(Intent.createChooser(send, null));
        });
    }

    private static String mimeType(String path) {
        String lower = path.toLowerCase(java.util.Locale.ROOT);
        if (lower.endsWith(".md") || lower.endsWith(".markdown")) return "text/markdown";
        String ext = android.webkit.MimeTypeMap.getFileExtensionFromUrl(Uri.fromFile(new File(path)).toString());
        String type = ext == null ? null : android.webkit.MimeTypeMap.getSingleton().getMimeTypeFromExtension(ext);
        return type == null ? "application/octet-stream" : type;
    }

    // --- Secrets (gpui's credential API) ----------------------------------------

    public boolean writeCredential(String name, String username, byte[] secret) {
        return credentials.write(name, username, secret);
    }

    public byte[] readCredential(String name) {
        return credentials.read(name);
    }

    public boolean deleteCredential(String name) {
        return credentials.delete(name);
    }

    // --- Spelling ---------------------------------------------------------------

    public int[] misspelledWords(String text, String language) {
        return spelling.misspelled(text, language);
    }

    public String[] spellingGuesses(String word, String language) {
        return spelling.guesses(word, language);
    }

    public boolean spellCheckerEnabled() {
        android.view.textservice.TextServicesManager manager =
                getSystemService(android.view.textservice.TextServicesManager.class);
        return manager != null && manager.isSpellCheckerEnabled();
    }
}
