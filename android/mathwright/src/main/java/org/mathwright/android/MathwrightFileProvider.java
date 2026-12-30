package org.mathwright.android;

import android.content.ContentProvider;
import android.content.ContentValues;
import android.content.Context;
import android.database.Cursor;
import android.database.MatrixCursor;
import android.net.Uri;
import android.os.ParcelFileDescriptor;
import android.provider.OpenableColumns;
import java.io.File;
import java.io.FileNotFoundException;
import java.io.IOException;
import java.util.Objects;

/** Minimal read-only FileProvider for Mathwright export files in the app cache. */
public final class MathwrightFileProvider extends ContentProvider {
    private static final String CACHE_DIR = "mathwright-shared";

    /** Builds a content URI for a file in the Mathwright share cache. */
    public static Uri uriForFile(Context context, String authority, File file) throws IOException {
        Objects.requireNonNull(context, "context");
        Objects.requireNonNull(authority, "authority");
        Objects.requireNonNull(file, "file");
        File root = rootDir(context).getCanonicalFile();
        File target = file.getCanonicalFile();
        if (!target.getPath().startsWith(root.getPath() + File.separator)) {
            throw new SecurityException("File is outside the Mathwright share cache");
        }
        return new Uri.Builder()
                .scheme("content")
                .authority(authority)
                .appendPath(target.getName())
                .build();
    }

    private static File rootDir(Context context) {
        return new File(context.getCacheDir(), CACHE_DIR);
    }

    private File fileFor(Uri uri) throws FileNotFoundException {
        Context context = getContext();
        if (context == null) {
            throw new FileNotFoundException("Provider context is unavailable");
        }
        String name = uri.getLastPathSegment();
        if (name == null || name.isBlank() || name.contains("/") || name.contains("..")) {
            throw new FileNotFoundException("Invalid file name");
        }
        try {
            File root = rootDir(context).getCanonicalFile();
            File file = new File(root, name).getCanonicalFile();
            if (!file.getPath().startsWith(root.getPath() + File.separator) || !file.isFile()) {
                throw new FileNotFoundException("File is outside the Mathwright share cache");
            }
            return file;
        } catch (IOException error) {
            FileNotFoundException failure = new FileNotFoundException(
                    "Cannot resolve shared file: " + error.getMessage());
            failure.initCause(error);
            throw failure;
        }
    }

    @Override
    public boolean onCreate() {
        return true;
    }

    @Override
    public String getType(Uri uri) {
        String name = uri.getLastPathSegment();
        if (name == null) {
            return null;
        }
        if (name.endsWith(".png")) {
            return "image/png";
        }
        if (name.endsWith(".svg")) {
            return "image/svg+xml";
        }
        if (name.endsWith(".txt")) {
            return "text/plain";
        }
        return "application/octet-stream";
    }

    @Override
    public Cursor query(
            Uri uri,
            String[] projection,
            String selection,
            String[] selectionArgs,
            String sortOrder) {
        File file;
        try {
            file = fileFor(uri);
        } catch (FileNotFoundException error) {
            return null;
        }
        String[] columns = projection == null
                ? new String[] {OpenableColumns.DISPLAY_NAME, OpenableColumns.SIZE}
                : projection;
        MatrixCursor cursor = new MatrixCursor(columns, 1);
        Object[] row = new Object[columns.length];
        for (int index = 0; index < columns.length; index++) {
            if (OpenableColumns.DISPLAY_NAME.equals(columns[index])) {
                row[index] = file.getName();
            } else if (OpenableColumns.SIZE.equals(columns[index])) {
                row[index] = file.length();
            }
        }
        cursor.addRow(row);
        return cursor;
    }

    @Override
    public ParcelFileDescriptor openFile(Uri uri, String mode) throws FileNotFoundException {
        if (mode == null || !mode.equals("r")) {
            throw new SecurityException("MathwrightFileProvider is read-only");
        }
        return ParcelFileDescriptor.open(fileFor(uri), ParcelFileDescriptor.MODE_READ_ONLY);
    }

    @Override
    public Uri insert(Uri uri, ContentValues values) {
        throw new UnsupportedOperationException("MathwrightFileProvider is read-only");
    }

    @Override
    public int delete(Uri uri, String selection, String[] selectionArgs) {
        throw new UnsupportedOperationException("MathwrightFileProvider is read-only");
    }

    @Override
    public int update(Uri uri, ContentValues values, String selection, String[] selectionArgs) {
        throw new UnsupportedOperationException("MathwrightFileProvider is read-only");
    }
}
