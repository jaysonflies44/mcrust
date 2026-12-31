package dev.mcrust;

import android.app.Activity;
import android.app.AlertDialog;
import android.content.DialogInterface;
import android.text.InputType;
import android.view.View;
import android.widget.EditText;
import android.graphics.Color;
import android.media.AudioAttributes;
import android.media.MediaMetadataRetriever;
import android.media.MediaPlayer;
import android.media.PlaybackParams;
import android.media.SoundPool;
import android.opengl.GLSurfaceView;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.util.Log;
import android.view.KeyEvent;
import android.view.MotionEvent;
import android.widget.FrameLayout;
import android.widget.TextView;

import org.json.JSONArray;
import org.json.JSONObject;

import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.InputStream;
import java.net.HttpURLConnection;
import java.net.URL;
import java.security.MessageDigest;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.HashSet;
import java.util.List;
import java.util.Map;
import java.util.Set;

import javax.microedition.khronos.egl.EGLConfig;
import javax.microedition.khronos.opengles.GL10;

/**
 * McRust G6: better downloading screen (terminal log +
 * real progress bar in Rust; Java reports real events
 * over JNI, no fake progress) over the C5-C9/G1-G5 game.
 * Title/menu/pause/HUD + save/load (master
 * prompt sections 9/14/15/16, Phase 14 subset). Plain Java
 * Activity + GLSurfaceView
 * calling the Rust cdylib over JNI.
 *
 * First launch downloads the official 26.4.1 client JAR from Mojang
 * (manifest -> version metadata -> downloads.client, SHA-1 + size
 * verified at every step, atomic cache writes) because block
 * textures/models/blockstates ship in the client JAR, not the
 * asset index (tools/evidence_c5.py). Rust re-verifies the JAR and
 * extracts only starter-scope data into the app cache; nothing
 * proprietary is bundled in the APK. Download/prepare failures are
 * shown on screen with tap-to-retry; a missing texture is never
 * faked. Transport is platform HttpURLConnection/TLS (zero crates;
 * ureq rejected in DECISIONS.md C5).
 *
 * Touch: menus tap buttons; in world left joystick move,
 * drag right side look, BREAK/JUMP/PLACE/SNEAK/SPRINT
 * buttons, OG hotbar tap row, top-right pause button and
 * Android Back = pause menu. Seed/name entry uses an
 * Android keyboard dialog; failures are shown, never silent.
 * Panorama faces download from the official asset index
 * (hash/size verified); failure falls back to the OG menu
 * background texture with status noted in Rust.
 */
public class McRustActivity extends Activity {
    private static final String TAG = "McRust";
    private static final String VERSION_MANIFEST_URL =
            "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json";
    private static final String TARGET_VERSION = "26.4.1";

    private static final String LOAD_ERROR;

    static {
        String error = null;
        try {
            // App-class static initializer: native methods register
            // under the app classloader (see ANDROID.md).
            System.loadLibrary("mcrust");
        } catch (Throwable t) {
            error = "System.loadLibrary(\"mcrust\") failed: " + t;
            Log.e(TAG, error, t);
        }
        LOAD_ERROR = error;
    }

    // JNI boundary: src/android/mod.rs (raw FFI, no jni crate).
    private native void nativeSurfaceCreated();

    private native void nativeSurfaceChanged(int width, int height);

    /** Returns frames drawn so far, or -1 when not drawable. */
    private native long nativeDrawFrame();

    private native void nativePause();

    private native void nativeResume();

    /** Drag-look proof; returns touches seen so far. */
    private native long nativeTouch(int action, int pointerId, float x, float y);

    /**
     * Verify + extract the client JAR and build the world/meshes.
     * Returns "OK ..." status or "ERROR: ..." naming the step.
     */
    private native String nativePrepare(String cacheDir, String jarPath,
                                        String jarSha1, long jarSize);

    private native String nativeCreateWorld(long seed);

    private native String nativeLoadWorld(String id);

    private native String nativeSaveWorld();

    private native String nativeSaveAndQuit();

    private native String nativeSaveOptions();

    private native String nativePollAction();

    private native void nativeSetInput(String kind, String text);
    private native String nativeDeleteWorld(String id);
    private native String nativeRenameWorld(String id, String name);
    private native String nativeInputInitial(String kind);

    private native long nativeBack();

    private native long nativeKey(int keycode, int ctrl);

    private native String nativeStatus();

    /** G6: load cached OG GUI assets early if present. */
    private native String nativeBootstrapCache(String cacheDir);

    /** G6: real downloader event -> Rust progress screen. */
    private native void nativeDownloadEvent(String kind, String text,
                                            long done, long total);

    /** G12: queued Rust sound commands (newline-joined). */
    private native String nativePollSoundCommands();

    /** G12: MediaPlayer completion -> Rust MusicManager. */
    private native void nativeSoundFinished(long id);

    private GLSurfaceView glView;
    private TextView overlay;
    private final Handler handler = new Handler(Looper.getMainLooper());

    private volatile long framesDrawn = -1;
    private volatile int surfaceWidth = 0;
    private volatile int surfaceHeight = 0;
    private volatile String status = "starting";
    private volatile String failure = null;
    private volatile boolean preparing = false;
    private volatile boolean downloadFailed = false;

    private final Runnable overlayTick = new Runnable() {
        @Override
        public void run() {
            pollNativeAction();
            updateOverlay();
            handler.postDelayed(this, 250);
        }
    };

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);

        FrameLayout root = new FrameLayout(this);
        glView = new GLSurfaceView(this);
        glView.setEGLContextClientVersion(3);
        glView.setPreserveEGLContextOnPause(false);
        glView.setRenderer(new GLSurfaceView.Renderer() {
            @Override
            public void onSurfaceCreated(GL10 gl, EGLConfig config) {
                callNative("nativeSurfaceCreated", new Runnable() {
                    @Override
                    public void run() {
                        nativeSurfaceCreated();
                    }
                });
            }

            @Override
            public void onSurfaceChanged(GL10 gl, int width, int height) {
                surfaceWidth = width;
                surfaceHeight = height;
                callNative("nativeSurfaceChanged", new Runnable() {
                    @Override
                    public void run() {
                        nativeSurfaceChanged(width, height);
                    }
                });
            }

            @Override
            public void onDrawFrame(GL10 gl) {
                if (LOAD_ERROR != null) {
                    return;
                }
                try {
                    framesDrawn = nativeDrawFrame();
                    pollSoundCommands();
                } catch (Throwable t) {
                    reportFailure("nativeDrawFrame", t);
                }
            }
        });
        glView.setRenderMode(GLSurfaceView.RENDERMODE_CONTINUOUSLY);
        root.addView(glView);

        overlay = new TextView(this);
        overlay.setTextColor(Color.WHITE);
        overlay.setBackgroundColor(0x66000000);
        overlay.setPadding(24, 16, 24, 16);
        overlay.setTextSize(14);
        root.addView(overlay, new FrameLayout.LayoutParams(
                FrameLayout.LayoutParams.WRAP_CONTENT,
                FrameLayout.LayoutParams.WRAP_CONTENT));
        setContentView(root);
        // G6: if a previous launch extracted OG assets,
        // the download screen uses OG menu background +
        // font while we re-verify; first launch uses the
        // Rust procedural dirt fallback (labelled in log).
        if (LOAD_ERROR == null) {
            try {
                File cacheDir = new File(getFilesDir(), "mcrust-cache");
                Log.i(TAG, "bootstrap cache: "
                        + nativeBootstrapCache(cacheDir.getAbsolutePath()));
            } catch (Throwable t) {
                Log.w(TAG, "nativeBootstrapCache failed", t);
            }
        }
        updateOverlay();
        startPrepare();
    }

    @Override
    protected void onResume() {
        super.onResume();
        resumeSoundPlayers();
        glView.onResume();
        callNative("nativeResume", new Runnable() {
            @Override
            public void run() {
                nativeResume();
            }
        });
        handler.post(overlayTick);
    }

    @Override
    protected void onPause() {
        pauseSoundPlayers();
        handler.removeCallbacks(overlayTick);
        callNative("nativePause", new Runnable() {
            @Override
            public void run() {
                nativePause();
            }
        });
        glView.onPause();
        super.onPause();
    }

    @Override
    public boolean onTouchEvent(MotionEvent event) {
        if (failure != null && event.getActionMasked() == MotionEvent.ACTION_DOWN) {
            failure = null;
            downloadFailed = false;
            startPrepare();
            return true;
        }
        if (LOAD_ERROR == null) {
            try {
                int action = event.getActionMasked();
                if (action == MotionEvent.ACTION_MOVE) {
                    for (int i = 0; i < event.getPointerCount(); i++) {
                        nativeTouch(action, event.getPointerId(i),
                                event.getX(i), event.getY(i));
                    }
                } else {
                    int i = event.getActionIndex();
                    nativeTouch(action, event.getPointerId(i),
                            event.getX(i), event.getY(i));
                }
            } catch (Throwable t) {
                reportFailure("nativeTouch", t);
            }
        }
        return true;
    }

    // G4 hardware keyboard: E inventory, Q drop,
    // F offhand swap, 1-9 swap/select, Esc back.
    @Override
    public boolean onKeyDown(int keyCode, KeyEvent event) {
        if (LOAD_ERROR == null
                && (keyCode == KeyEvent.KEYCODE_E
                || keyCode == KeyEvent.KEYCODE_Q
                || keyCode == KeyEvent.KEYCODE_F
                || keyCode == KeyEvent.KEYCODE_F5
                || keyCode == KeyEvent.KEYCODE_ESCAPE
                || (keyCode >= KeyEvent.KEYCODE_1
                && keyCode <= KeyEvent.KEYCODE_9))) {
            try {
                if (nativeKey(keyCode, event.isCtrlPressed() ? 1 : 0) == 1) {
                    return true;
                }
            } catch (Throwable t) {
                reportFailure("nativeKey", t);
                return true;
            }
        }
        return super.onKeyDown(keyCode, event);
    }

    @Override
    public void onBackPressed() {
        if (LOAD_ERROR == null) {
            try {
                if (nativeBack() == 1) {
                    return;
                }
            } catch (Throwable t) {
                reportFailure("nativeBack", t);
                return;
            }
        }
        super.onBackPressed();
    }

    private void pollNativeAction() {
        if (LOAD_ERROR != null || failure != null) {
            return;
        }
        final String action;
        try {
            action = nativePollAction();
        } catch (Throwable t) {
            reportFailure("nativePollAction", t);
            return;
        }
        if (action == null || action.isEmpty()) {
            return;
        }
        if ("QUIT".equals(action)) {
            finish();
        } else if (action.startsWith("INPUT:")) {
            showTextInput(action.substring(6));
        } else if (action.startsWith("CREATE:")) {
            final long seed = Long.parseLong(action.substring(7));
            runNativeWorker("mcrust-create-world", new NativeCall() {
                @Override public String call() { return nativeCreateWorld(seed); }
            });
        } else if (action.startsWith("LOAD:")) {
            final String id = action.substring(5);
            runNativeWorker("mcrust-load-world", new NativeCall() {
                @Override public String call() { return nativeLoadWorld(id); }
            });
        } else if ("SAVE_QUIT".equals(action)) {
            runNativeWorker("mcrust-save-quit", new NativeCall() {
                @Override public String call() { return nativeSaveAndQuit(); }
            });
        } else if ("AUTOSAVE".equals(action)) {
            runNativeWorker("mcrust-autosave", new NativeCall() {
                @Override public String call() { return nativeSaveWorld(); }
            });
        } else if (action.startsWith("DELETE:")) {
            final String id = action.substring(7);
            runNativeWorker("mcrust-delete-world", new NativeCall() {
                @Override public String call() { return nativeDeleteWorld(id); }
            });
        } else if (action.startsWith("RENAME:")) {
            final String rest = action.substring(7);
            final int split = rest.indexOf('\n');
            final String id = split >= 0 ? rest.substring(0, split) : rest;
            final String name = split >= 0 ? rest.substring(split + 1) : "";
            runNativeWorker("mcrust-rename-world", new NativeCall() {
                @Override public String call() { return nativeRenameWorld(id, name); }
            });
        } else if ("SAVE_OPTIONS".equals(action)) {
            runNativeWorker("mcrust-save-options", new NativeCall() {
                @Override public String call() { return nativeSaveOptions(); }
            });
        }
    }

    private interface NativeCall {
        String call();
    }

    /** Worker for create/load/save: Rust owns menu status and
     * error screens, so failures are shown as status, never
     * as the download tap-to-retry failure. */
    private void runNativeWorker(String name, final NativeCall call) {
        new Thread(new Runnable() {
            @Override
            public void run() {
                try {
                    String result = call.call();
                    if (result != null && result.startsWith("OK")) {
                        setStatus(result.substring(3).trim());
                    } else {
                        setStatus(String.valueOf(result));
                        Log.e(TAG, name + " -> " + result);
                    }
                } catch (Throwable t) {
                    setStatus(name + " failed: " + t.getMessage());
                    Log.e(TAG, name, t);
                }
            }
        }, name).start();
    }

    private void showTextInput(final String kind) {
        try {
            final EditText input = new EditText(this);
            input.setSingleLine(true);
            input.setInputType(InputType.TYPE_CLASS_TEXT);
            input.setHint("seed".equals(kind)
                    ? "Seed (blank = random)"
                    : "search".equals(kind) ? "Search..." : "World name");
            try {
                String initial = nativeInputInitial(kind);
                if (initial != null) {
                    input.setText(initial);
                    input.setSelection(initial.length());
                }
            } catch (Throwable t) {
                reportFailure("nativeInputInitial", t);
            }
            new AlertDialog.Builder(this)
                    .setTitle("seed".equals(kind) ? "World seed"
                            : "search".equals(kind) ? "Search worlds" : "World name")
                    .setView(input)
                    .setPositiveButton("OK", new DialogInterface.OnClickListener() {
                        @Override
                        public void onClick(DialogInterface dialog, int which) {
                            try {
                                nativeSetInput(kind, input.getText().toString());
                            } catch (Throwable t) {
                                reportFailure("nativeSetInput", t);
                            }
                        }
                    })
                    .setNegativeButton("Cancel", null)
                    .show();
        } catch (Throwable t) {
            // Keyboard bridge failure must be loud, never silent.
            reportFailure("keyboard dialog (" + kind + ")", t);
        }
    }

    // ---- official download (platform TLS, verified, atomic) ----

    private void startPrepare() {
        if (LOAD_ERROR != null || preparing) {
            return;
        }
        preparing = true;
        new Thread(new Runnable() {
            @Override
            public void run() {
                try {
                    event("begin", "official Mojang download check for Minecraft "
                            + TARGET_VERSION
                            + " (manifest -> metadata -> client JAR)");
                    prepare();
                } catch (Throwable t) {
                    // Exact error on the Rust download screen
                    // (+ offline hint there); tap retries.
                    // Partial .tmp is kept for Range resume;
                    // verified cache files are reused.
                    downloadFailed = true;
                    String exact = t.getClass().getSimpleName() + ": "
                            + String.valueOf(t.getMessage());
                    event("fail", exact);
                    reportFailure("download/prepare", t);
                } finally {
                    preparing = false;
                }
            }
        }, "mcrust-prepare").start();
    }

    /** G6 event to the Rust progress screen (never fatal). */
    private void event(String kind, String text) {
        Log.i(TAG, "[" + kind + "] " + text);
        if (LOAD_ERROR != null) {
            return;
        }
        try {
            nativeDownloadEvent(kind, text, 0, 0);
        } catch (Throwable t) {
            Log.w(TAG, "nativeDownloadEvent failed", t);
        }
    }

    private void eventBytes(long done, long total) {
        if (LOAD_ERROR != null) {
            return;
        }
        try {
            nativeDownloadEvent("bytes", "", done, total);
        } catch (Throwable t) {
            Log.w(TAG, "nativeDownloadEvent bytes failed", t);
        }
    }

    private static String fmtBytes(long bytes) {
        if (bytes >= 1000000000L) {
            return String.format("%.2f GB", bytes / 1.0e9);
        }
        if (bytes >= 1000000L) {
            return String.format("%.1f MB", bytes / 1.0e6);
        }
        if (bytes >= 1000L) {
            return String.format("%.1f KB", bytes / 1.0e3);
        }
        return bytes + " B";
    }

    private void prepare() throws Exception {
        File cacheDir = new File(getFilesDir(), "mcrust-cache");
        if (!cacheDir.exists() && !cacheDir.mkdirs()) {
            throw new IllegalStateException("cannot create cache dir");
        }
        event("phase:manifest",
                "fetching version manifest from piston-meta.mojang.com...");
        byte[] manifestBytes = fetchBytes(VERSION_MANIFEST_URL);
        JSONObject manifest = new JSONObject(new String(manifestBytes, "UTF-8"));
        JSONArray versions = manifest.getJSONArray("versions");
        event("ok", "manifest received (" + fmtBytes(manifestBytes.length)
                + ", " + versions.length() + " versions listed)");
        JSONObject entry = null;
        for (int i = 0; i < versions.length(); i++) {
            JSONObject v = versions.getJSONObject(i);
            if (TARGET_VERSION.equals(v.getString("id"))) {
                entry = v;
                break;
            }
        }
        if (entry == null) {
            throw new IllegalStateException(
                    "version " + TARGET_VERSION + " not in official manifest");
        }
        event("phase:metadata", "resolving " + TARGET_VERSION + " metadata...");
        byte[] metadataBytes = fetchBytes(entry.getString("url"));
        if (entry.has("sha1")) {
            verify(metadataBytes, entry.getString("sha1"), -1, "version metadata");
            event("ok", "metadata SHA-1 verified (" + fmtBytes(metadataBytes.length) + ")");
        }
        JSONObject metadata = new JSONObject(new String(metadataBytes, "UTF-8"));
        JSONObject client = metadata.getJSONObject("downloads").getJSONObject("client");
        String jarUrl = client.getString("url");
        String jarSha1 = client.getString("sha1");
        long jarSize = client.getLong("size");
        event("log", "client JAR: " + fmtBytes(jarSize) + ", SHA-1 "
                + jarSha1.substring(0, 12) + "...");

        File jar = new File(cacheDir, "client-" + TARGET_VERSION + ".jar");
        boolean cacheOk = false;
        if (jar.exists() && jar.length() == jarSize) {
            event("phase:verify", "checking cached client JAR SHA-1...");
            cacheOk = jarSha1.equals(sha1OfFile(jar));
            if (cacheOk) {
                event("ok", "cached client JAR verified (" + fmtBytes(jarSize)
                        + ") - no download needed");
            } else {
                event("warn", "cached client JAR SHA-1 mismatch - re-downloading");
            }
        } else if (jar.exists()) {
            event("warn", "cached client JAR size " + fmtBytes(jar.length())
                    + " != " + fmtBytes(jarSize) + " - re-downloading");
        }
        if (!cacheOk) {
            event("phase:jar", "downloading official client JAR ("
                    + fmtBytes(jarSize) + ")...");
            File tmp = new File(cacheDir, "client.jar.tmp");
            downloadTo(jarUrl, tmp, jarSize);
            event("phase:verify", "verifying client JAR SHA-1...");
            try {
                verifyFile(tmp, jarSha1, jarSize, "client JAR");
            } catch (Exception verifyError) {
                // Corrupt bytes must not be resumed into.
                if (tmp.delete()) {
                    event("warn", "corrupt download discarded (will restart clean)");
                }
                throw verifyError;
            }
            event("ok", "client JAR SHA-1 verified OK");
            if (!tmp.renameTo(jar)) {
                throw new IllegalStateException("cannot move client JAR into cache");
            }
        }

        downloadPanorama(metadata, cacheDir);
        downloadSounds(metadata, cacheDir);
        event("log", "handing verified JAR to Rust for extraction...");
        String result = nativePrepare(cacheDir.getAbsolutePath(),
                jar.getAbsolutePath(), jarSha1, jarSize);
        if (result != null && result.startsWith("OK")) {
            setStatus(result.substring(3).trim());
        } else {
            throw new IllegalStateException(String.valueOf(result));
        }
    }

    /**
     * Panorama faces are asset-index objects (1x1 placeholders
     * in the client JAR). Download panorama_0..5 (CubeMap) from the
     * official index, hash/size verified. Non-fatal:
     * Rust falls back to menu_background and says so.
     * Note (G6, verified): menu_background/dirt/font are
     * NOT in the asset index, so they cannot be fetched
     * early; they arrive inside the client JAR.
     */
    private void downloadPanorama(JSONObject metadata, File cacheDir) {
        try {
            JSONObject index = metadata.getJSONObject("assetIndex");
            event("phase:panorama", "fetching asset index for title panorama...");
            byte[] indexBytes = fetchBytes(index.getString("url"));
            if (index.has("sha1")) {
                verify(indexBytes, index.getString("sha1"),
                        index.optLong("size", -1), "asset index");
                event("ok", "asset index SHA-1 verified ("
                        + fmtBytes(indexBytes.length) + ")");
            }
            JSONObject objects = new JSONObject(new String(indexBytes, "UTF-8"))
                    .getJSONObject("objects");
            File dir = new File(cacheDir, "panorama");
            if (!dir.exists() && !dir.mkdirs()) {
                throw new IllegalStateException("cannot create panorama dir");
            }
            String[] faces = {"panorama_0.png", "panorama_1.png",
                    "panorama_2.png", "panorama_3.png",
                    "panorama_4.png", "panorama_5.png"};
            for (String face : faces) {
                String key = "minecraft/textures/gui/title/background/" + face;
                JSONObject obj = objects.getJSONObject(key);
                String hash = obj.getString("hash");
                long size = obj.getLong("size");
                File dest = new File(dir, face);
                if (dest.exists() && dest.length() == size
                        && hash.equals(sha1OfFile(dest))) {
                    event("ok", "title panorama cached + verified ("
                            + fmtBytes(size) + ")");
                    continue;
                }
                event("log", "downloading title panorama (" + fmtBytes(size) + ")...");
                String url = "https://resources.download.minecraft.net/"
                        + hash.substring(0, 2) + "/" + hash;
                File tmp = new File(dir, face + ".tmp");
                downloadTo(url, tmp, size);
                verifyFile(tmp, hash, size, "panorama " + face);
                event("ok", "title panorama SHA-1 verified OK");
                if (!tmp.renameTo(dest)) {
                    throw new IllegalStateException("cannot move panorama into cache");
                }
            }
        } catch (Throwable t) {
            Log.w(TAG, "panorama download failed, menu background fallback: " + t);
            event("warn", "panorama unavailable (" + t.getMessage()
                    + ") - menu background fallback");
        }
    }

    private byte[] fetchBytes(String url) throws Exception {
        HttpURLConnection conn = open(url);
        try {
            InputStream in = conn.getInputStream();
            ByteArrayOutputStream out = new ByteArrayOutputStream();
            byte[] buf = new byte[16384];
            int n;
            while ((n = in.read(buf)) >= 0) {
                out.write(buf, 0, n);
            }
            in.close();
            return out.toByteArray();
        } finally {
            conn.disconnect();
        }
    }

    /**
     * Download with real byte-progress events to Rust and
     * honest Range resume: a partial .tmp from an earlier
     * attempt resumes when the server answers 206; a 200
     * answer restarts from scratch and the log says so.
     * Final SHA-1 verification (caller) is the guard
     * against resuming into wrong bytes.
     */
    private void downloadTo(String url, File dest, long expectedSize) throws Exception {
        long resumeFrom = 0;
        if (dest.exists() && dest.length() > 0 && dest.length() < expectedSize) {
            resumeFrom = dest.length();
        }
        HttpURLConnection conn = open(url, resumeFrom);
        try {
            int code = conn.getResponseCode();
            boolean append = false;
            long done = 0;
            if (resumeFrom > 0 && code == 206) {
                append = true;
                done = resumeFrom;
                event("log", "resuming download at " + fmtBytes(resumeFrom)
                        + " / " + fmtBytes(expectedSize));
            } else if (resumeFrom > 0) {
                event("warn", "server did not accept resume (HTTP " + code
                        + ") - restarting download from scratch");
            }
            if (code != 200 && code != 206) {
                throw new IllegalStateException("HTTP " + code + " for " + url);
            }
            InputStream in = conn.getInputStream();
            FileOutputStream out = new FileOutputStream(dest, append);
            byte[] buf = new byte[65536];
            long lastEventBytes = done;
            long lastEventMs = System.currentTimeMillis();
            eventBytes(done, expectedSize);
            int n;
            while ((n = in.read(buf)) >= 0) {
                out.write(buf, 0, n);
                done += n;
                long now = System.currentTimeMillis();
                if (done - lastEventBytes >= 131072 || now - lastEventMs >= 250) {
                    lastEventBytes = done;
                    lastEventMs = now;
                    eventBytes(done, expectedSize);
                }
            }
            out.getFD().sync();
            out.close();
            in.close();
            eventBytes(done, expectedSize);
            event("ok", "download complete: " + fmtBytes(done)
                    + " / " + fmtBytes(expectedSize));
        } finally {
            conn.disconnect();
        }
    }

    private HttpURLConnection open(String url) throws Exception {
        HttpURLConnection conn = open(url, 0);
        int code = conn.getResponseCode();
        if (code != 200) {
            conn.disconnect();
            throw new IllegalStateException("HTTP " + code + " for " + url);
        }
        return conn;
    }

    private HttpURLConnection open(String url, long rangeStart) throws Exception {
        // Official Mojang hosts only.
        URL u = new URL(url);
        String host = u.getHost();
        if (!host.endsWith(".mojang.com") && !host.endsWith(".minecraft.net")) {
            throw new IllegalStateException("refusing non-official host " + host);
        }
        HttpURLConnection conn = (HttpURLConnection) u.openConnection();
        conn.setConnectTimeout(30000);
        conn.setReadTimeout(60000);
        conn.setRequestProperty("User-Agent", "McRust/0.15.0");
        if (rangeStart > 0) {
            conn.setRequestProperty("Range", "bytes=" + rangeStart + "-");
        }
        return conn;
    }

    private static String sha1Hex(byte[] data) throws Exception {
        MessageDigest md = MessageDigest.getInstance("SHA-1");
        byte[] digest = md.digest(data);
        StringBuilder sb = new StringBuilder();
        for (byte b : digest) {
            sb.append(String.format("%02x", b));
        }
        return sb.toString();
    }

    private static String sha1OfFile(File file) throws Exception {
        MessageDigest md = MessageDigest.getInstance("SHA-1");
        InputStream in = new FileInputStream(file);
        byte[] buf = new byte[65536];
        int n;
        while ((n = in.read(buf)) >= 0) {
            md.update(buf, 0, n);
        }
        in.close();
        StringBuilder sb = new StringBuilder();
        for (byte b : md.digest()) {
            sb.append(String.format("%02x", b));
        }
        return sb.toString();
    }

    private static void verify(byte[] data, String sha1, long size, String what)
            throws Exception {
        if (size >= 0 && data.length != size) {
            throw new IllegalStateException(what + " size " + data.length
                    + " != expected " + size);
        }
        String actual = sha1Hex(data);
        if (!actual.equalsIgnoreCase(sha1)) {
            throw new IllegalStateException(what + " SHA-1 mismatch");
        }
    }

    private static void verifyFile(File file, String sha1, long size, String what)
            throws Exception {
        if (file.length() != size) {
            throw new IllegalStateException(what + " size " + file.length()
                    + " != expected " + size);
        }
        if (!sha1OfFile(file).equalsIgnoreCase(sha1)) {
            throw new IllegalStateException(what + " SHA-1 mismatch");
        }
    }

    // ---- G12 sound download + playback bridge ----
    //
    // sounds.json + the SFX .ogg set are asset-index
    // objects (not in the client JAR), downloaded from
    // the official index, SHA-1 + size verified, cached
    // under cacheDir/sounds/. Music tracks (42 unique
    // files, ~133.5 MB in index 36) download on demand
    // when Rust MusicManager selects them, verified the
    // same way; nothing proprietary is embedded.
    // Playback: SoundPool for short sounds, MediaPlayer
    // for stream/looping/music (OG stream flag). Rust
    // computes volume/pitch/pan with OG formulas.

    /** Mirror of Rust platform::sound::SFX_EVENTS
     * (evidence_g12.py checks the two lists match). */
    private static final String[] SFX_EVENTS = {
            "block.stone.break", "block.stone.step", "block.stone.place",
            "block.stone.hit", "block.stone.fall",
            "block.grass.break", "block.grass.step", "block.grass.place",
            "block.grass.hit", "block.grass.fall",
            "block.gravel.break", "block.gravel.step", "block.gravel.place",
            "block.gravel.hit", "block.gravel.fall",
            "block.wood.break", "block.wood.step", "block.wood.place",
            "block.wood.hit", "block.wood.fall",
            "block.sand.break", "block.sand.step", "block.sand.place",
            "block.sand.hit", "block.sand.fall",
            "block.glass.break", "block.glass.step", "block.glass.place",
            "block.glass.hit", "block.glass.fall",
            "block.snow.break", "block.snow.step", "block.snow.place",
            "block.snow.hit", "block.snow.fall",
            "block.ice.break", "block.ice.step", "block.ice.place",
            "block.ice.hit", "block.ice.fall",
            "block.packed_ice.break", "block.packed_ice.step",
            "block.packed_ice.place", "block.packed_ice.hit",
            "block.packed_ice.fall",
            "block.blue_ice.break", "block.blue_ice.step",
            "block.blue_ice.place", "block.blue_ice.hit",
            "block.blue_ice.fall",
            "ui.button.click",
            "entity.player.hurt", "entity.player.hurt_drown",
            "entity.player.hurt_on_fire", "entity.player.death",
            "entity.player.small_fall", "entity.player.big_fall",
            "entity.player.splash", "entity.player.splash.high_speed",
            "entity.player.swim", "entity.player.levelup",
            "entity.experience_orb.pickup", "entity.item.pickup",
            "entity.generic.burn", "entity.generic.extinguish_fire",
            "item.bucket.fill", "item.bucket.fill_lava",
            "item.bucket.empty", "item.bucket.empty_lava",
            "block.water.ambient", "block.lava.ambient",
            "block.lava.pop", "block.lava.extinguish",
            "ambient.cave", "ambient.underwater.enter",
            "ambient.underwater.exit", "ambient.underwater.loop",
            "ambient.underwater.loop.additions",
            "ambient.underwater.loop.additions.rare",
            "ambient.underwater.loop.additions.ultra_rare"
    };

    private File soundsDir() {
        return new File(new File(getFilesDir(), "mcrust-cache"), "sounds");
    }

    /** Fetch + verify the asset index; also cached to
     * cacheDir/asset-index.json for on-demand music. */
    private JSONObject fetchAssetObjects(JSONObject metadata, File cacheDir)
            throws Exception {
        JSONObject index = metadata.getJSONObject("assetIndex");
        byte[] indexBytes = fetchBytes(index.getString("url"));
        if (index.has("sha1")) {
            verify(indexBytes, index.getString("sha1"),
                    index.optLong("size", -1), "asset index");
        }
        File cached = new File(cacheDir, "asset-index.json");
        File tmp = new File(cacheDir, "asset-index.json.tmp");
        FileOutputStream out = new FileOutputStream(tmp);
        out.write(indexBytes);
        out.getFD().sync();
        out.close();
        if (!tmp.renameTo(cached)) {
            throw new IllegalStateException("cannot cache asset index");
        }
        return new JSONObject(new String(indexBytes, "UTF-8"))
                .getJSONObject("objects");
    }

    /** Download one verified asset object to dest.
     * Returns true when a download happened. */
    private boolean downloadObject(JSONObject objects, String key, File dest)
            throws Exception {
        JSONObject obj = objects.getJSONObject(key);
        String hash = obj.getString("hash");
        long size = obj.getLong("size");
        if (dest.exists() && dest.length() == size
                && hash.equals(sha1OfFile(dest))) {
            return false;
        }
        File parent = dest.getParentFile();
        if (parent != null && !parent.exists() && !parent.mkdirs()) {
            throw new IllegalStateException("cannot create " + parent);
        }
        String url = "https://resources.download.minecraft.net/"
                + hash.substring(0, 2) + "/" + hash;
        File tmp = new File(parent, dest.getName() + ".tmp");
        downloadToQuiet(url, tmp, size);
        verifyFile(tmp, hash, size, key);
        if (!tmp.renameTo(dest)) {
            throw new IllegalStateException("cannot move " + key + " into cache");
        }
        return true;
    }

    /** downloadTo without per-file progress events (the
     * sounds phase reports cumulative real counts). */
    private void downloadToQuiet(String url, File dest, long expectedSize)
            throws Exception {
        long resumeFrom = 0;
        if (dest.exists() && dest.length() > 0 && dest.length() < expectedSize) {
            resumeFrom = dest.length();
        }
        HttpURLConnection conn = open(url, resumeFrom);
        try {
            int code = conn.getResponseCode();
            if (code != 200 && code != 206) {
                throw new IllegalStateException("HTTP " + code + " for " + url);
            }
            boolean append = resumeFrom > 0 && code == 206;
            InputStream in = conn.getInputStream();
            FileOutputStream out = new FileOutputStream(dest, append);
            byte[] buf = new byte[65536];
            int n;
            while ((n = in.read(buf)) >= 0) {
                out.write(buf, 0, n);
            }
            out.getFD().sync();
            out.close();
            in.close();
        } finally {
            conn.disconnect();
        }
    }

    private void collectSoundFiles(JSONObject soundsJson, String event,
                                   Set<String> out, int depth) throws Exception {
        if (depth > 8 || !soundsJson.has(event)) {
            return;
        }
        JSONArray sounds = soundsJson.getJSONObject(event)
                .optJSONArray("sounds");
        if (sounds == null) {
            return;
        }
        for (int i = 0; i < sounds.length(); i++) {
            Object entry = sounds.get(i);
            if (entry instanceof String) {
                out.add((String) entry);
            } else if (entry instanceof JSONObject) {
                JSONObject obj = (JSONObject) entry;
                if ("event".equals(obj.optString("type", "file"))) {
                    collectSoundFiles(soundsJson, obj.getString("name"),
                            out, depth + 1);
                } else {
                    out.add(obj.getString("name"));
                }
            }
        }
    }

    /** G12 first-launch sounds: sounds.json + SFX set,
     * real cumulative counts on the download screen.
     * Non-fatal: failure leaves the game silent with a
     * stated warning and retries next launch (verified
     * cache files are reused). */
    private void downloadSounds(JSONObject metadata, File cacheDir) {
        try {
            event("phase:sounds", "fetching asset index for sounds...");
            JSONObject objects = fetchAssetObjects(metadata, cacheDir);
            File dir = soundsDir();
            if (!dir.exists() && !dir.mkdirs()) {
                throw new IllegalStateException("cannot create sounds dir");
            }
            File soundsJsonFile = new File(dir, "sounds.json");
            boolean fetched = downloadObject(objects, "minecraft/sounds.json",
                    soundsJsonFile);
            event("ok", "sounds.json " + (fetched ? "downloaded" : "cached")
                    + " + SHA-1 verified (" + fmtBytes(soundsJsonFile.length())
                    + ")");
            JSONObject soundsJson = new JSONObject(
                    new String(readAll(soundsJsonFile), "UTF-8"));
            Set<String> files = new HashSet<String>();
            for (String eventName : SFX_EVENTS) {
                collectSoundFiles(soundsJson, eventName, files, 0);
            }
            List<String> sorted = new ArrayList<String>(files);
            java.util.Collections.sort(sorted);
            long totalBytes = 0;
            for (String name : sorted) {
                totalBytes += objects.getJSONObject(
                        "minecraft/sounds/" + name + ".ogg").getLong("size");
            }
            event("log", "sound set: " + sorted.size() + " ogg files, "
                    + fmtBytes(totalBytes) + " (music tracks download"
                    + " on demand when selected)");
            long doneBytes = 0;
            int downloaded = 0;
            int cached = 0;
            for (String name : sorted) {
                String key = "minecraft/sounds/" + name + ".ogg";
                long size = objects.getJSONObject(key).getLong("size");
                File dest = new File(dir, "sounds/" + name + ".ogg");
                if (downloadObject(objects, key, dest)) {
                    downloaded++;
                } else {
                    cached++;
                }
                doneBytes += size;
                eventBytes(doneBytes, totalBytes);
            }
            event("ok", "sounds ready: " + downloaded + " downloaded, "
                    + cached + " cached+verified, " + fmtBytes(totalBytes)
                    + " total");
        } catch (Throwable t) {
            Log.w(TAG, "sounds download failed, silent fallback: " + t);
            event("warn", "sounds unavailable (" + t.getMessage()
                    + ") - game will be silent, retry next launch");
        }
    }

    private static byte[] readAll(File file) throws Exception {
        FileInputStream in = new FileInputStream(file);
        ByteArrayOutputStream out = new ByteArrayOutputStream();
        byte[] buf = new byte[16384];
        int n;
        while ((n = in.read(buf)) >= 0) {
            out.write(buf, 0, n);
        }
        in.close();
        return out.toByteArray();
    }

    // ---- playback ----

    // OG Library channel pools at the default total
    // 30: static 25, streaming 5 (I3). OG
    // CountingChannelPool.acquire returns null at
    // the limit -- new sound dropped, playing sounds
    // never stolen/cut. SoundPool steals instead, so
    // active streams are tracked with duration expiry
    // and new plays are skipped at the cap.
    private static final int STATIC_CHANNELS = 25;
    private static final int STREAMING_CHANNELS = 5;
    private SoundPool soundPool;
    private final Map<Integer, Long> poolStreamExpiry =
            new HashMap<Integer, Long>();
    private final Map<String, Long> poolDurationsMs =
            new HashMap<String, Long>();
    private long poolPausedAtMs = 0;
    private final Map<String, Integer> poolIds = new HashMap<String, Integer>();
    private final Set<Integer> poolLoaded = new HashSet<Integer>();
    private final Map<Integer, List<String[]>> poolPending =
            new HashMap<Integer, List<String[]>>();
    private final Map<Long, MediaPlayer> mediaPlayers =
            new HashMap<Long, MediaPlayer>();
    private final Map<Long, String> mediaSources = new HashMap<Long, String>();
    private final Map<Long, Float> mediaVolumes = new HashMap<Long, Float>();
    private final Map<Long, Float> mediaPans = new HashMap<Long, Float>();
    private final Set<Long> mediaWantPlaying = new HashSet<Long>();
    private final Set<Long> pendingDownloads = new HashSet<Long>();
    private boolean soundPausedExcept = false;

    private SoundPool pool() {
        if (soundPool == null) {
            AudioAttributes attrs = new AudioAttributes.Builder()
                    .setUsage(AudioAttributes.USAGE_GAME)
                    .setContentType(AudioAttributes.CONTENT_TYPE_SONIFICATION)
                    .build();
            soundPool = new SoundPool.Builder()
                    .setMaxStreams(STATIC_CHANNELS)
                    .setAudioAttributes(attrs)
                    .build();
            soundPool.setOnLoadCompleteListener(
                    new SoundPool.OnLoadCompleteListener() {
                        @Override
                        public void onLoadComplete(SoundPool pool, int sampleId,
                                                   int status) {
                            synchronized (McRustActivity.this) {
                                if (status == 0) {
                                    poolLoaded.add(sampleId);
                                    List<String[]> pending =
                                            poolPending.remove(sampleId);
                                    if (pending != null) {
                                        for (String[] cmd : pending) {
                                            playPool(sampleId, cmd);
                                        }
                                    }
                                } else {
                                    Log.w(TAG, "SoundPool load failed "
                                            + sampleId + " status " + status);
                                    poolPending.remove(sampleId);
                                }
                            }
                        }
                    });
        }
        return soundPool;
    }

    private static float[] panVolumes(float volume, float pan) {
        double angle = (Math.max(-1.0, Math.min(1.0, pan)) + 1.0)
                * Math.PI / 4.0;
        return new float[]{
                (float) (volume * Math.cos(angle)),
                (float) (volume * Math.sin(angle))};
    }

    private long poolDurationMs(String path) {
        Long cached = poolDurationsMs.get(path);
        if (cached != null) {
            return cached;
        }
        long duration = 1000;
        MediaMetadataRetriever retriever =
                new MediaMetadataRetriever();
        try {
            retriever.setDataSource(path);
            String value = retriever.extractMetadata(
                    MediaMetadataRetriever.METADATA_KEY_DURATION);
            if (value != null) {
                duration = Math.max(50, Long.parseLong(value));
            }
        } catch (Throwable t) {
            Log.w(TAG, "sound duration failed " + path, t);
        } finally {
            try {
                retriever.release();
            } catch (Throwable ignored) {
            }
        }
        poolDurationsMs.put(path, duration);
        return duration;
    }

    private void playPool(int sampleId, String[] cmd) {
        float volume = Float.parseFloat(cmd[3]);
        float pitch = Float.parseFloat(cmd[4]);
        float pan = Float.parseFloat(cmd[5]);
        float[] lr = panVolumes(volume, pan);
        float rate = Math.max(0.5f, Math.min(2.0f, pitch));
        long now = System.currentTimeMillis();
        poolStreamExpiry.values().removeIf(expiry -> expiry <= now);
        if (poolStreamExpiry.size() >= STATIC_CHANNELS) {
            // OG acquire() == null: drop the new sound,
            // never steal/cut a playing one.
            Log.w(TAG, "static sound pool full, dropping "
                    + cmd[2]);
            return;
        }
        int streamId = pool().play(sampleId, lr[0], lr[1], 1, 0, rate);
        if (streamId != 0) {
            String path = new File(soundsDir(), cmd[2])
                    .getAbsolutePath();
            long audibleMs = (long) (poolDurationMs(path) / rate) + 50;
            poolStreamExpiry.put(streamId, now + audibleMs);
        }
    }

    private synchronized void pollSoundCommands() {
        if (LOAD_ERROR != null) {
            return;
        }
        String text;
        try {
            text = nativePollSoundCommands();
        } catch (Throwable t) {
            Log.w(TAG, "nativePollSoundCommands failed", t);
            return;
        }
        if (text == null || text.isEmpty()) {
            return;
        }
        for (String line : text.split("\n")) {
            if (line.isEmpty()) {
                continue;
            }
            String[] cmd = line.split(" ");
            try {
                handleSoundCommand(cmd);
            } catch (Throwable t) {
                Log.w(TAG, "sound command failed: " + line + " -> " + t);
            }
        }
    }

    private void handleSoundCommand(String[] cmd) {
        if ("PLAY".equals(cmd[0])) {
            // PLAY id path volume pitch pan looping stream source
            long id = Long.parseLong(cmd[1]);
            String path = cmd[2];
            boolean looping = "1".equals(cmd[6]);
            boolean stream = "1".equals(cmd[7]);
            String source = cmd[8];
            File file = new File(soundsDir(), path);
            if (!file.exists()) {
                downloadThenPlay(id, path, cmd);
                return;
            }
            playSoundFile(id, file, cmd, looping, stream, source);
        } else if ("STOP".equals(cmd[0])) {
            long id = Long.parseLong(cmd[1]);
            pendingDownloads.remove(id);
            stopMedia(id, true);
        } else if ("SETVOL".equals(cmd[0])) {
            long id = Long.parseLong(cmd[1]);
            float volume = Float.parseFloat(cmd[2]);
            mediaVolumes.put(id, volume);
            MediaPlayer player = mediaPlayers.get(id);
            if (player != null) {
                float pan = mediaPans.containsKey(id) ? mediaPans.get(id) : 0f;
                float[] lr = panVolumes(volume, pan);
                player.setVolume(lr[0], lr[1]);
            }
        } else if ("PAUSE_EXCEPT".equals(cmd[0])) {
            soundPausedExcept = true;
            poolPausedAtMs = System.currentTimeMillis();
            if (soundPool != null) {
                soundPool.autoPause();
            }
            for (Map.Entry<Long, MediaPlayer> e : mediaPlayers.entrySet()) {
                String source = mediaSources.get(e.getKey());
                if (!"music".equals(source) && !"ui".equals(source)) {
                    try {
                        if (e.getValue().isPlaying()) {
                            e.getValue().pause();
                        }
                    } catch (Throwable ignored) {
                    }
                }
            }
        } else if ("RESUME".equals(cmd[0])) {
            soundPausedExcept = false;
            if (poolPausedAtMs != 0) {
                long shift = System.currentTimeMillis()
                        - poolPausedAtMs;
                poolPausedAtMs = 0;
                for (Map.Entry<Integer, Long> e
                        : poolStreamExpiry.entrySet()) {
                    e.setValue(e.getValue() + shift);
                }
            }
            if (soundPool != null) {
                soundPool.autoResume();
            }
            for (Map.Entry<Long, MediaPlayer> e : mediaPlayers.entrySet()) {
                if (mediaWantPlaying.contains(e.getKey())) {
                    try {
                        e.getValue().start();
                    } catch (Throwable ignored) {
                    }
                }
            }
        }
    }

    private void playSoundFile(long id, File file, String[] cmd,
                               boolean looping, boolean stream,
                               String source) {
        if (stream || looping || "music".equals(source)) {
            playMedia(id, file, cmd, looping, source);
            return;
        }
        String key = file.getAbsolutePath();
        Integer sampleId = poolIds.get(key);
        if (sampleId == null) {
            sampleId = pool().load(key, 1);
            poolIds.put(key, sampleId);
            if (sampleId == 0) {
                Log.w(TAG, "SoundPool load returned 0 for " + key);
                return;
            }
        }
        if (poolLoaded.contains(sampleId)) {
            playPool(sampleId, cmd);
        } else {
            List<String[]> pending = poolPending.get(sampleId);
            if (pending == null) {
                pending = new ArrayList<String[]>();
                poolPending.put(sampleId, pending);
            }
            if (pending.size() < 8) {
                pending.add(cmd);
            }
        }
    }

    private void playMedia(final long id, File file, String[] cmd,
                           final boolean looping, String source) {
        if (!mediaPlayers.containsKey(id)
                && mediaPlayers.size() >= STREAMING_CHANNELS) {
            // OG streaming pool acquire() == null: drop
            // the new stream, notify finished so Rust
            // state (music manager) does not stall.
            Log.w(TAG, "streaming sound pool full, dropping "
                    + cmd[2]);
            stopMedia(id, true);
            return;
        }
        stopMedia(id, false);
        final float volume = Float.parseFloat(cmd[3]);
        final float pitch = Float.parseFloat(cmd[4]);
        final float pan = Float.parseFloat(cmd[5]);
        final MediaPlayer player = new MediaPlayer();
        try {
            player.setAudioAttributes(new AudioAttributes.Builder()
                    .setUsage(AudioAttributes.USAGE_GAME)
                    .setContentType("music".equals(source)
                            ? AudioAttributes.CONTENT_TYPE_MUSIC
                            : AudioAttributes.CONTENT_TYPE_SONIFICATION)
                    .build());
            player.setDataSource(file.getAbsolutePath());
            player.setLooping(looping);
            float[] lr = panVolumes(volume, pan);
            player.setVolume(lr[0], lr[1]);
            mediaPlayers.put(id, player);
            mediaSources.put(id, source);
            mediaVolumes.put(id, volume);
            mediaPans.put(id, pan);
            mediaWantPlaying.add(id);
            player.setOnPreparedListener(new MediaPlayer.OnPreparedListener() {
                @Override
                public void onPrepared(MediaPlayer mp) {
                    synchronized (McRustActivity.this) {
                        if (mediaPlayers.get(id) != mp) {
                            return;
                        }
                        try {
                            if (pitch != 1.0f) {
                                mp.setPlaybackParams(new PlaybackParams()
                                        .setPitch(Math.max(0.5f,
                                                Math.min(2.0f, pitch))));
                            }
                        } catch (Throwable t) {
                            Log.w(TAG, "setPitch failed: " + t);
                        }
                        if (!soundPausedExcept
                                || "music".equals(mediaSources.get(id))) {
                            mp.start();
                        }
                    }
                }
            });
            player.setOnCompletionListener(
                    new MediaPlayer.OnCompletionListener() {
                        @Override
                        public void onCompletion(MediaPlayer mp) {
                            synchronized (McRustActivity.this) {
                                if (!looping) {
                                    stopMedia(id, true);
                                }
                            }
                        }
                    });
            player.setOnErrorListener(new MediaPlayer.OnErrorListener() {
                @Override
                public boolean onError(MediaPlayer mp, int what, int extra) {
                    Log.w(TAG, "MediaPlayer error id=" + id + " what=" + what
                            + " extra=" + extra);
                    synchronized (McRustActivity.this) {
                        stopMedia(id, true);
                    }
                    return true;
                }
            });
            player.prepareAsync();
        } catch (Throwable t) {
            Log.w(TAG, "MediaPlayer setup failed id=" + id + ": " + t);
            stopMedia(id, true);
        }
    }

    private void stopMedia(long id, boolean notifyFinished) {
        MediaPlayer player = mediaPlayers.remove(id);
        mediaSources.remove(id);
        mediaVolumes.remove(id);
        mediaPans.remove(id);
        mediaWantPlaying.remove(id);
        if (player != null) {
            try {
                player.stop();
            } catch (Throwable ignored) {
            }
            player.release();
        }
        if (notifyFinished && LOAD_ERROR == null) {
            try {
                nativeSoundFinished(id);
            } catch (Throwable t) {
                Log.w(TAG, "nativeSoundFinished failed", t);
            }
        }
    }

    /** Music track not cached yet: download verified
     * from the official index, then play if still wanted. */
    private void downloadThenPlay(final long id, final String path,
                                  final String[] cmd) {
        pendingDownloads.add(id);
        new Thread(new Runnable() {
            @Override
            public void run() {
                try {
                    File cacheDir = new File(getFilesDir(), "mcrust-cache");
                    File indexFile = new File(cacheDir, "asset-index.json");
                    if (!indexFile.exists()) {
                        Log.w(TAG, "no cached asset index for music " + path);
                        synchronized (McRustActivity.this) {
                            pendingDownloads.remove(id);
                            stopMedia(id, true);
                        }
                        return;
                    }
                    JSONObject objects = new JSONObject(
                            new String(readAll(indexFile), "UTF-8"))
                            .getJSONObject("objects");
                    String key = "minecraft/" + path;
                    JSONObject obj = objects.getJSONObject(key);
                    Log.i(TAG, "downloading music " + path + " ("
                            + fmtBytes(obj.getLong("size")) + ")");
                    File dest = new File(soundsDir(), path);
                    downloadObject(objects, key, dest);
                    synchronized (McRustActivity.this) {
                        if (!pendingDownloads.remove(id)) {
                            return; // stopped while downloading
                        }
                        boolean looping = "1".equals(cmd[6]);
                        boolean stream = "1".equals(cmd[7]);
                        playSoundFile(id, dest, cmd, looping, stream, cmd[8]);
                    }
                } catch (Throwable t) {
                    Log.w(TAG, "music download failed " + path + ": " + t);
                    synchronized (McRustActivity.this) {
                        pendingDownloads.remove(id);
                        stopMedia(id, true);
                    }
                }
            }
        }, "mcrust-music-download").start();
    }

    private synchronized void pauseSoundPlayers() {
        if (soundPool != null) {
            soundPool.autoPause();
        }
        for (MediaPlayer player : mediaPlayers.values()) {
            try {
                if (player.isPlaying()) {
                    player.pause();
                }
            } catch (Throwable ignored) {
            }
        }
    }

    private synchronized void resumeSoundPlayers() {
        if (soundPool != null && !soundPausedExcept) {
            soundPool.autoResume();
        }
        for (Map.Entry<Long, MediaPlayer> e : mediaPlayers.entrySet()) {
            if (mediaWantPlaying.contains(e.getKey())
                    && (!soundPausedExcept
                    || "music".equals(mediaSources.get(e.getKey())))) {
                try {
                    e.getValue().start();
                } catch (Throwable ignored) {
                }
            }
        }
    }

    // ---- overlay / errors ----

    private void setStatus(String s) {
        status = s;
        Log.i(TAG, s);
        runOnUiThread(new Runnable() {
            @Override
            public void run() {
                updateOverlay();
            }
        });
    }

    private void callNative(String step, Runnable call) {
        if (LOAD_ERROR != null) {
            return;
        }
        try {
            call.run();
        } catch (Throwable t) {
            reportFailure(step, t);
        }
    }

    private void reportFailure(String step, Throwable t) {
        failure = step + " failed: " + t.getMessage();
        Log.e(TAG, failure, t);
        runOnUiThread(new Runnable() {
            @Override
            public void run() {
                updateOverlay();
            }
        });
    }

    private void updateOverlay() {
        if (overlay == null) {
            return;
        }
        // G6: the Rust download/generating screen is the
        // loading UI. This overlay remains only for
        // failures Rust cannot render (library load) or
        // non-download native failures.
        if (LOAD_ERROR != null) {
            overlay.setVisibility(View.VISIBLE);
            overlay.setText("McRust 0.15.0\nERROR: " + LOAD_ERROR);
        } else if (failure != null && !downloadFailed) {
            overlay.setVisibility(View.VISIBLE);
            overlay.setText("McRust 0.15.0\nERROR: " + failure + "\nTap to retry");
        } else {
            overlay.setVisibility(View.GONE);
        }
    }
}
