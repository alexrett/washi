package dev.malikov.washi;

import android.database.Cursor;
import android.database.MatrixCursor;
import android.os.CancellationSignal;
import android.os.ParcelFileDescriptor;
import android.provider.DocumentsContract.Document;
import android.provider.DocumentsContract.Root;
import android.provider.DocumentsProvider;
import android.webkit.MimeTypeMap;

import java.io.File;
import java.io.FileNotFoundException;
import java.io.IOException;
import java.util.Locale;

/**
 * Washi's notes folder in the Files app and every app's file picker, as the
 * iPhone shows "On My iPhone › Washi": the Markdown files the app keeps in
 * {@code files/Documents}, which other apps can open, edit, add and delete.
 * A document's id is "notes" for the folder and "notes/<path>" for what's in
 * it (an empty id would make an unusable URI).
 */
public final class NotesProvider extends DocumentsProvider {
    private static final String ROOT = "washi";
    private static final String TOP = "notes";

    private static final String[] ROOT_COLUMNS = {
        Root.COLUMN_ROOT_ID, Root.COLUMN_FLAGS, Root.COLUMN_TITLE, Root.COLUMN_ICON,
        Root.COLUMN_DOCUMENT_ID, Root.COLUMN_AVAILABLE_BYTES,
    };
    private static final String[] DOCUMENT_COLUMNS = {
        Document.COLUMN_DOCUMENT_ID, Document.COLUMN_DISPLAY_NAME, Document.COLUMN_MIME_TYPE,
        Document.COLUMN_LAST_MODIFIED, Document.COLUMN_SIZE, Document.COLUMN_FLAGS,
    };

    private File base;

    @Override
    public boolean onCreate() {
        base = new File(getContext().getFilesDir(), "Documents");
        return true;
    }

    private File file(String id) throws FileNotFoundException {
        File file;
        if (id.equals(TOP)) {
            file = base;
        } else if (id.startsWith(TOP + "/")) {
            file = new File(base, id.substring(TOP.length() + 1));
        } else {
            throw new FileNotFoundException(id);
        }
        try {
            String path = file.getCanonicalPath();
            String top = base.getCanonicalPath();
            if (!path.equals(top) && !path.startsWith(top + File.separator)) {
                throw new FileNotFoundException(id);
            }
        } catch (IOException e) {
            throw new FileNotFoundException(id);
        }
        return file;
    }

    private String id(File file) {
        String path = file.getAbsolutePath();
        String top = base.getAbsolutePath();
        return path.equals(top) ? TOP : TOP + "/" + path.substring(top.length() + 1);
    }

    private static String mimeType(File file) {
        if (file.isDirectory()) return Document.MIME_TYPE_DIR;
        String name = file.getName().toLowerCase(Locale.ROOT);
        if (name.endsWith(".md") || name.endsWith(".markdown")) return "text/markdown";
        int dot = name.lastIndexOf('.');
        String type = dot < 0 ? null : MimeTypeMap.getSingleton().getMimeTypeFromExtension(name.substring(dot + 1));
        return type == null ? "application/octet-stream" : type;
    }

    private void row(MatrixCursor cursor, File file) {
        int flags = Document.FLAG_SUPPORTS_DELETE | Document.FLAG_SUPPORTS_RENAME;
        if (file.isDirectory()) {
            flags |= Document.FLAG_DIR_SUPPORTS_CREATE;
        } else {
            flags |= Document.FLAG_SUPPORTS_WRITE;
        }
        if (file.equals(base)) flags = Document.FLAG_DIR_SUPPORTS_CREATE;
        cursor.newRow()
                .add(Document.COLUMN_DOCUMENT_ID, id(file))
                .add(Document.COLUMN_DISPLAY_NAME, file.equals(base) ? "Washi" : file.getName())
                .add(Document.COLUMN_MIME_TYPE, mimeType(file))
                .add(Document.COLUMN_LAST_MODIFIED, file.lastModified())
                .add(Document.COLUMN_SIZE, file.isDirectory() ? null : file.length())
                .add(Document.COLUMN_FLAGS, flags);
    }

    @Override
    public Cursor queryRoots(String[] projection) {
        base.mkdirs();
        MatrixCursor cursor = new MatrixCursor(projection != null ? projection : ROOT_COLUMNS);
        cursor.newRow()
                .add(Root.COLUMN_ROOT_ID, ROOT)
                .add(Root.COLUMN_FLAGS, Root.FLAG_SUPPORTS_CREATE | Root.FLAG_LOCAL_ONLY | Root.FLAG_SUPPORTS_IS_CHILD)
                .add(Root.COLUMN_TITLE, "Washi")
                .add(Root.COLUMN_ICON, R.mipmap.ic_launcher)
                .add(Root.COLUMN_DOCUMENT_ID, TOP)
                .add(Root.COLUMN_AVAILABLE_BYTES, base.getFreeSpace());
        return cursor;
    }

    @Override
    public Cursor queryDocument(String documentId, String[] projection) throws FileNotFoundException {
        MatrixCursor cursor = new MatrixCursor(projection != null ? projection : DOCUMENT_COLUMNS);
        File file = file(documentId);
        if (!file.exists() && !file.equals(base)) throw new FileNotFoundException(documentId);
        row(cursor, file);
        return cursor;
    }

    @Override
    public Cursor queryChildDocuments(String parentId, String[] projection, String sortOrder)
            throws FileNotFoundException {
        MatrixCursor cursor = new MatrixCursor(projection != null ? projection : DOCUMENT_COLUMNS);
        File[] children = file(parentId).listFiles();
        if (children != null) {
            for (File child : children) {
                // Hidden files (.git, .DS_Store) aren't notes.
                if (!child.getName().startsWith(".")) row(cursor, child);
            }
        }
        return cursor;
    }

    @Override
    public ParcelFileDescriptor openDocument(String documentId, String mode, CancellationSignal signal)
            throws FileNotFoundException {
        return ParcelFileDescriptor.open(file(documentId), ParcelFileDescriptor.parseMode(mode));
    }

    @Override
    public String createDocument(String parentId, String mimeType, String displayName)
            throws FileNotFoundException {
        File parent = file(parentId);
        File file = new File(parent, displayName);
        for (int n = 2; file.exists(); n++) {
            int dot = displayName.lastIndexOf('.');
            String name = dot <= 0 ? displayName + " " + n
                    : displayName.substring(0, dot) + " " + n + displayName.substring(dot);
            file = new File(parent, name);
        }
        try {
            boolean made = Document.MIME_TYPE_DIR.equals(mimeType) ? file.mkdir() : file.createNewFile();
            if (!made) throw new FileNotFoundException(displayName);
        } catch (IOException e) {
            throw new FileNotFoundException(displayName);
        }
        return id(file);
    }

    @Override
    public void deleteDocument(String documentId) throws FileNotFoundException {
        if (!delete(file(documentId))) throw new FileNotFoundException(documentId);
    }

    private static boolean delete(File file) {
        File[] children = file.listFiles();
        if (children != null) {
            for (File child : children) delete(child);
        }
        return file.delete();
    }

    @Override
    public String renameDocument(String documentId, String displayName) throws FileNotFoundException {
        File file = file(documentId);
        File renamed = new File(file.getParentFile(), displayName);
        if (renamed.exists() || !file.renameTo(renamed)) throw new FileNotFoundException(displayName);
        return id(renamed);
    }

    @Override
    public boolean isChildDocument(String parentId, String documentId) {
        try {
            String parent = file(parentId).getCanonicalPath();
            String child = file(documentId).getCanonicalPath();
            return child.startsWith(parent + File.separator);
        } catch (IOException e) {
            return false;
        }
    }

    @Override
    public String getDocumentType(String documentId) throws FileNotFoundException {
        return mimeType(file(documentId));
    }
}
