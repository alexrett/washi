package dev.malikov.washi;

import android.content.Context;
import android.os.Handler;
import android.os.HandlerThread;
import android.view.textservice.SentenceSuggestionsInfo;
import android.view.textservice.SpellCheckerSession;
import android.view.textservice.SuggestionsInfo;
import android.view.textservice.TextInfo;
import android.view.textservice.TextServicesManager;

import java.util.HashMap;
import java.util.Locale;
import java.util.Map;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.TimeUnit;

/**
 * The system spell checker (Gboard's, usually), asked synchronously as iOS's
 * UITextChecker is. A session answers on the Looper that made it, so the
 * sessions live on their own thread and the caller (the Rust UI thread, not
 * Android's) waits a moment for the answer.
 */
final class Spelling implements SpellCheckerSession.SpellCheckerSessionListener {
    private static final long TIMEOUT_MS = 700;
    private static final long REST_MS = 60_000;
    private long restingUntil;

    private final TextServicesManager manager;
    private final Handler handler;
    private final Map<String, SpellCheckerSession> sessions = new HashMap<>();
    private volatile CountDownLatch pending;
    private volatile SentenceSuggestionsInfo[] sentences;
    private volatile SuggestionsInfo[] words;

    Spelling(Context context) {
        manager = context.getSystemService(TextServicesManager.class);
        HandlerThread thread = new HandlerThread("washi-spelling");
        thread.start();
        handler = new Handler(thread.getLooper());
    }

    /**
     * Misspelled words of {@code text} as [start, length, …] in UTF-16 units;
     * null when the spell checker didn't answer (ask again later).
     */
    synchronized int[] misspelled(String text, String language) {
        SpellCheckerSession session = session(language);
        if (session == null) return resting() ? null : new int[0];
        sentences = null;
        if (!await(() -> session.getSentenceSuggestions(new TextInfo[] {new TextInfo(text)}, 0))
                || sentences == null) {
            failed(language);
            return null;
        }
        int count = 0;
        for (SentenceSuggestionsInfo sentence : sentences) {
            if (sentence != null) count += sentence.getSuggestionsCount();
        }
        int[] out = new int[count * 2];
        int n = 0;
        for (SentenceSuggestionsInfo sentence : sentences) {
            if (sentence == null) continue;
            for (int i = 0; i < sentence.getSuggestionsCount(); i++) {
                SuggestionsInfo info = sentence.getSuggestionsInfoAt(i);
                if ((info.getSuggestionsAttributes() & SuggestionsInfo.RESULT_ATTR_LOOKS_LIKE_TYPO) == 0) {
                    continue;
                }
                out[n++] = sentence.getOffsetAt(i);
                out[n++] = sentence.getLengthAt(i);
            }
        }
        return java.util.Arrays.copyOf(out, n);
    }

    /** What the spell checker suggests for {@code word}. */
    synchronized String[] guesses(String word, String language) {
        SpellCheckerSession session = session(language);
        if (session == null) return new String[0];
        words = null;
        if (!await(() -> session.getSuggestions(new TextInfo[] {new TextInfo(word)}, 5, false))
                || words == null) {
            failed(language);
            return new String[0];
        }
        if (words.length == 0) return new String[0];
        SuggestionsInfo info = words[0];
        int count = Math.max(0, info.getSuggestionsCount());
        String[] out = new String[count];
        for (int i = 0; i < count; i++) out[i] = info.getSuggestionAt(i);
        return out;
    }

    /**
     * A spell checker that didn't answer (it may have crashed: Gboard's dies
     * on some emulators) is left alone for a while, so the editor, which asks
     * for every paragraph, doesn't wait on it each time.
     */
    private void failed(String language) {
        android.util.Log.w("washi", "spelling: no answer from the spell checker for " + language);
        SpellCheckerSession session = sessions.remove(language);
        if (session != null) session.close();
        restingUntil = android.os.SystemClock.uptimeMillis() + REST_MS;
    }

    private boolean resting() {
        return android.os.SystemClock.uptimeMillis() < restingUntil;
    }

    private SpellCheckerSession session(String language) {
        if (manager == null || !manager.isSpellCheckerEnabled() || resting()) return null;
        if (sessions.containsKey(language)) return sessions.get(language);
        SpellCheckerSession[] made = new SpellCheckerSession[1];
        await(() -> {
            made[0] = manager.newSpellCheckerSession(null, Locale.forLanguageTag(language), this, false);
            pending.countDown();
        });
        sessions.put(language, made[0]);
        return made[0];
    }

    /** Runs {@code request} on the spelling thread and waits for an answer. */
    private boolean await(Runnable request) {
        CountDownLatch latch = new CountDownLatch(1);
        pending = latch;
        handler.post(request);
        try {
            return latch.await(TIMEOUT_MS, TimeUnit.MILLISECONDS);
        } catch (InterruptedException e) {
            return false;
        }
    }

    @Override
    public void onGetSuggestions(SuggestionsInfo[] results) {
        words = results;
        if (pending != null) pending.countDown();
    }

    @Override
    public void onGetSentenceSuggestions(SentenceSuggestionsInfo[] results) {
        sentences = results;
        if (pending != null) pending.countDown();
    }
}
