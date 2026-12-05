package dev.malikov.washi;

/** What the Java side tells the Rust side (vendor/gpui-android). */
final class NativeBridge {
    private NativeBridge() {}

    /** The main window's id on the bridge (gpui-android's PRIMARY_WINDOW_ID). */
    static final long MAIN_WINDOW = 0;

    static native void nativeOnWindowInsetsChanged(long windowId, int left, int top, int right, int bottom,
            int obscuredBottom, boolean inMultiWindowMode);

    static native void nativeImeCommitText(long windowId, String text, int newCursorPosition);
    static native void nativeImeSetComposingText(long windowId, String text, int newCursorPosition);
    static native void nativeImeFinishComposingText(long windowId);
    static native void nativeImeSetSelection(long windowId, int start, int end);
    static native void nativeImeDeleteSurroundingText(long windowId, int beforeLength, int afterLength);
    static native void nativeImeSendKeyEvent(long windowId, int action, int keyCode, int metaState, int repeatCount);
    static native boolean nativeImeRouteAsKeys(long windowId);
    static native void nativeImePerformEditorAction(long windowId, int actionId);
    static native void nativeSetSoftKeyboardVisible(boolean visible);
    static native void nativeSetPhysicalKeyboardBlocksIme(boolean blocks);
    static native void nativeOnBack();
}
