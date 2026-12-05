package dev.malikov.washi;

/** A picture on the clipboard, for gpui-android's clipboard reader. */
final class ClipboardImage {
    final String mimeType;
    final byte[] bytes;

    ClipboardImage(String mimeType, byte[] bytes) {
        this.mimeType = mimeType;
        this.bytes = bytes;
    }
}
