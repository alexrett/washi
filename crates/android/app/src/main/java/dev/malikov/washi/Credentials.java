package dev.malikov.washi;

import android.content.Context;
import android.content.SharedPreferences;
import android.security.keystore.KeyGenParameterSpec;
import android.security.keystore.KeyProperties;
import android.util.Base64;

import java.nio.ByteBuffer;
import java.nio.charset.StandardCharsets;
import java.security.KeyStore;

import javax.crypto.Cipher;
import javax.crypto.KeyGenerator;
import javax.crypto.SecretKey;
import javax.crypto.spec.GCMParameterSpec;

/**
 * Secrets (git tokens, the SSH key) kept like the iOS Keychain: each entry is
 * encrypted with an AES-256-GCM key that never leaves the Android Keystore,
 * with the entry's name as associated data, and the ciphertext sits in
 * app-private preferences. gpui's credential API reads an entry as
 * {@code [u32 username length, big endian][username][secret]}.
 */
final class Credentials {
    private static final String KEY_ALIAS = "washi-credentials";
    private static final String PREFS = "credentials";
    private static final int IV_LENGTH = 12;

    private final SharedPreferences prefs;

    Credentials(Context context) {
        prefs = context.getSharedPreferences(PREFS, Context.MODE_PRIVATE);
    }

    synchronized boolean write(String name, String username, byte[] secret) {
        try {
            byte[] user = username.getBytes(StandardCharsets.UTF_8);
            byte[] plain = ByteBuffer.allocate(4 + user.length + secret.length)
                    .putInt(user.length).put(user).put(secret).array();
            Cipher cipher = Cipher.getInstance("AES/GCM/NoPadding");
            cipher.init(Cipher.ENCRYPT_MODE, key());
            cipher.updateAAD(name.getBytes(StandardCharsets.UTF_8));
            byte[] sealed = cipher.doFinal(plain);
            byte[] stored = ByteBuffer.allocate(IV_LENGTH + sealed.length)
                    .put(cipher.getIV()).put(sealed).array();
            return prefs.edit().putString(name, Base64.encodeToString(stored, Base64.NO_WRAP)).commit();
        } catch (Exception e) {
            android.util.Log.w("washi", "credentials: write failed", e);
            return false;
        }
    }

    synchronized byte[] read(String name) {
        String stored = prefs.getString(name, null);
        if (stored == null) return null;
        try {
            byte[] bytes = Base64.decode(stored, Base64.NO_WRAP);
            Cipher cipher = Cipher.getInstance("AES/GCM/NoPadding");
            cipher.init(Cipher.DECRYPT_MODE, key(), new GCMParameterSpec(128, bytes, 0, IV_LENGTH));
            cipher.updateAAD(name.getBytes(StandardCharsets.UTF_8));
            return cipher.doFinal(bytes, IV_LENGTH, bytes.length - IV_LENGTH);
        } catch (Exception e) {
            android.util.Log.w("washi", "credentials: read failed", e);
            return null;
        }
    }

    synchronized boolean delete(String name) {
        return prefs.edit().remove(name).commit();
    }

    private static SecretKey key() throws Exception {
        KeyStore store = KeyStore.getInstance("AndroidKeyStore");
        store.load(null);
        if (store.getKey(KEY_ALIAS, null) instanceof SecretKey existing) return existing;
        KeyGenerator generator = KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, "AndroidKeyStore");
        generator.init(new KeyGenParameterSpec.Builder(KEY_ALIAS,
                KeyProperties.PURPOSE_ENCRYPT | KeyProperties.PURPOSE_DECRYPT)
                .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
                .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
                .setKeySize(256)
                .build());
        return generator.generateKey();
    }
}
