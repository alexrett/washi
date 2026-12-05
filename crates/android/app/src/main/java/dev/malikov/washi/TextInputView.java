package dev.malikov.washi;

import android.content.Context;
import android.text.InputType;
import android.view.KeyEvent;
import android.view.View;
import android.view.inputmethod.BaseInputConnection;
import android.view.inputmethod.EditorInfo;
import android.view.inputmethod.ExtractedText;
import android.view.inputmethod.ExtractedTextRequest;
import android.view.inputmethod.InputConnection;
import android.view.inputmethod.InputMethodManager;

/**
 * An invisible view that holds the keyboard's focus. The keyboard talks to
 * its InputConnection, which forwards every edit to the Rust side; the Rust
 * side sends back the text around the caret so the keyboard can predict and
 * correct.
 */
final class TextInputView extends View {
    /** The text around the caret, as the Rust side last reported it. */
    private String text = "";
    /** Where `text` starts in the document, in UTF-16 units. */
    private int textStart = 0;
    private int selectionStart = 0;
    private int selectionEnd = 0;
    private int composingStart = -1;
    private int composingEnd = -1;
    /** 0: a terminal-like target, keys only; 1: a text editor. */
    private int kind = 1;

    TextInputView(Context context) {
        super(context);
        setFocusable(true);
        setFocusableInTouchMode(true);
    }

    private InputMethodManager imm() {
        return getContext().getSystemService(InputMethodManager.class);
    }

    void show() {
        requestFocus();
        imm().showSoftInput(this, 0);
    }

    void hide() {
        imm().hideSoftInputFromWindow(getWindowToken(), 0);
    }

    void restart(int kind) {
        this.kind = kind;
        imm().restartInput(this);
    }

    void update(String text, int textStart, int selStart, int selEnd, int compStart, int compEnd) {
        this.text = text == null ? "" : text;
        this.textStart = textStart;
        this.selectionStart = selStart;
        this.selectionEnd = selEnd;
        this.composingStart = compStart;
        this.composingEnd = compEnd;
        imm().updateSelection(this, selStart, selEnd, compStart, compEnd);
    }

    @Override
    public boolean onCheckIsTextEditor() {
        return true;
    }

    @Override
    public InputConnection onCreateInputConnection(EditorInfo info) {
        if (kind == 0) {
            info.inputType = InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_VARIATION_VISIBLE_PASSWORD
                    | InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS;
        } else {
            info.inputType = InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_FLAG_MULTI_LINE
                    | InputType.TYPE_TEXT_FLAG_AUTO_CORRECT | InputType.TYPE_TEXT_FLAG_CAP_SENTENCES;
        }
        info.imeOptions = EditorInfo.IME_FLAG_NO_FULLSCREEN | EditorInfo.IME_FLAG_NO_EXTRACT_UI
                | EditorInfo.IME_ACTION_NONE;
        info.initialSelStart = selectionStart;
        info.initialSelEnd = selectionEnd;
        return new Connection(this);
    }

    private final class Connection extends BaseInputConnection {
        Connection(View view) {
            super(view, false);
        }

        private long window() {
            return NativeBridge.MAIN_WINDOW;
        }

        @Override
        public boolean commitText(CharSequence text, int newCursorPosition) {
            NativeBridge.nativeImeCommitText(window(), text.toString(), newCursorPosition);
            return true;
        }

        @Override
        public boolean setComposingText(CharSequence text, int newCursorPosition) {
            NativeBridge.nativeImeSetComposingText(window(), text.toString(), newCursorPosition);
            return true;
        }

        @Override
        public boolean finishComposingText() {
            NativeBridge.nativeImeFinishComposingText(window());
            return true;
        }

        @Override
        public boolean setSelection(int start, int end) {
            NativeBridge.nativeImeSetSelection(window(), start, end);
            return true;
        }

        @Override
        public boolean deleteSurroundingText(int beforeLength, int afterLength) {
            NativeBridge.nativeImeDeleteSurroundingText(window(), beforeLength, afterLength);
            return true;
        }

        @Override
        public boolean sendKeyEvent(KeyEvent event) {
            NativeBridge.nativeImeSendKeyEvent(window(), event.getAction(), event.getKeyCode(),
                    event.getMetaState(), event.getRepeatCount());
            return true;
        }

        @Override
        public boolean performEditorAction(int actionCode) {
            NativeBridge.nativeImePerformEditorAction(window(), actionCode);
            return true;
        }

        @Override
        public CharSequence getTextBeforeCursor(int n, int flags) {
            int caret = Math.max(0, Math.min(text.length(), selectionStart - textStart));
            return text.substring(Math.max(0, caret - n), caret);
        }

        @Override
        public CharSequence getTextAfterCursor(int n, int flags) {
            int caret = Math.max(0, Math.min(text.length(), selectionEnd - textStart));
            return text.substring(caret, Math.min(text.length(), caret + n));
        }

        @Override
        public CharSequence getSelectedText(int flags) {
            int start = Math.max(0, Math.min(text.length(), selectionStart - textStart));
            int end = Math.max(start, Math.min(text.length(), selectionEnd - textStart));
            return start == end ? null : text.substring(start, end);
        }

        @Override
        public ExtractedText getExtractedText(ExtractedTextRequest request, int flags) {
            ExtractedText extracted = new ExtractedText();
            extracted.text = text;
            extracted.startOffset = textStart;
            extracted.selectionStart = selectionStart - textStart;
            extracted.selectionEnd = selectionEnd - textStart;
            return extracted;
        }
    }
}
