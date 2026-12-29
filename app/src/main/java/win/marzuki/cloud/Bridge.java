package win.marzuki.cloud;

import android.accounts.Account;
import android.content.*;
import android.database.Cursor;
import android.net.*;
import android.os.*;
import android.provider.*;
import android.security.keystore.*;
import android.util.Base64;
import com.google.android.gms.auth.api.identity.*;
import com.google.android.gms.common.api.Scope;
import com.google.android.gms.tasks.Tasks;
import java.nio.charset.StandardCharsets;
import java.security.KeyStore;
import java.time.*;
import java.util.*;
import java.util.concurrent.TimeUnit;
import javax.crypto.*;
import javax.crypto.spec.GCMParameterSpec;
import org.json.*;

final class Bridge {
  static {
    System.loadLibrary("marzuki");
  }

  static final List<Scope> SCOPES =
      Collections.singletonList(new Scope("https://www.googleapis.com/auth/drive.file"));
  static final String AUTH = "Reconnect Google Drive";
  static final Object TRANSFER = new Object();
  final Context ctx;
  final ContentResolver cr;
  final SharedPreferences prefs;
  final String account, email;
  SyncWorker worker;

  Bridge(Context c) {
    ctx = c.getApplicationContext();
    cr = ctx.getContentResolver();
    prefs = ctx.getSharedPreferences("active", 0);
    account = prefs.getString("account", "");
    email = prefs.getString("email", "");
  }

  boolean current() {
    return account.equals(prefs.getString("account", ""))
        && (worker == null || !worker.isStopped());
  }

  private native String invoke(String payload);

  static JSONObject j(Object... kv) {
    JSONObject o = new JSONObject();
    try {
      for (int i = 0; i < kv.length; i += 2) o.put((String) kv[i], kv[i + 1]);
    } catch (JSONException e) {
      throw new IllegalArgumentException();
    }
    return o;
  }

  JSONObject run(String op, JSONObject args) throws JSONException {
    args.put("dir", ctx.getNoBackupFilesDir().getAbsolutePath())
        .put("op", op)
        .put("account", account)
        .put("today", LocalDate.now().toString())
        .put("offset", OffsetDateTime.now().getOffset().getTotalSeconds());
    return new JSONObject(invoke(args.toString()));
  }

  JSONObject run(String op) throws JSONException {
    return run(op, j());
  }

  static AuthorizationRequest request(String email) {
    AuthorizationRequest.Builder b = AuthorizationRequest.builder().setRequestedScopes(SCOPES);
    if (!email.isEmpty()) b.setAccount(new Account(email, "com.google"));
    return b.build();
  }

  JSONObject authorized(String op, JSONObject args) throws Exception {
    AuthorizationClient client = Identity.getAuthorizationClient(ctx);
    for (int i = 0; i < 2 && current(); i++) {
      AuthorizationResult a = Tasks.await(client.authorize(request(email)), 45, TimeUnit.SECONDS);
      if (a.hasResolution() || a.getAccessToken() == null) break;
      JSONObject result = run(op, args.put("token", a.getAccessToken()));
      if (!AUTH.equals(result.optString("error"))) return result;
      Tasks.await(
          client.clearToken(ClearTokenRequest.builder().setToken(a.getAccessToken()).build()),
          20,
          TimeUnit.SECONDS);
    }
    run("auth");
    return j("error", AUTH);
  }

  private synchronized String crypt(boolean encrypt, String input) throws Exception {
    String alias = "mc.session.1";
    KeyStore ks = KeyStore.getInstance("AndroidKeyStore");
    ks.load(null);
    if (!ks.containsAlias(alias)) {
      KeyGenerator kg = KeyGenerator.getInstance("AES", "AndroidKeyStore");
      kg.init(
          new KeyGenParameterSpec.Builder(
                  alias, KeyProperties.PURPOSE_ENCRYPT | KeyProperties.PURPOSE_DECRYPT)
              .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
              .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
              .build());
      kg.generateKey();
    }
    Cipher c = Cipher.getInstance("AES/GCM/NoPadding");
    java.security.Key k = ks.getKey(alias, null);
    if (encrypt) {
      c.init(Cipher.ENCRYPT_MODE, k);
      c.updateAAD(account.getBytes(StandardCharsets.UTF_8));
      return Base64.encodeToString(c.getIV(), 2)
          + "."
          + Base64.encodeToString(c.doFinal(input.getBytes(StandardCharsets.UTF_8)), 2);
    }
    String[] fields = input.split("\\.");
    c.init(Cipher.DECRYPT_MODE, k, new GCMParameterSpec(128, Base64.decode(fields[0], 2)));
    c.updateAAD(account.getBytes(StandardCharsets.UTF_8));
    return new String(c.doFinal(Base64.decode(fields[1], 2)), StandardCharsets.UTF_8);
  }

  // Called synchronously on a background thread from Rust. The string "null" reports a provider
  // failure.
  public String platform(String request) {
    try {
      JSONObject a = new JSONObject(request);
      String op = a.getString("op");
      switch (op) {
        case "open":
          return Integer.toString(
              cr.openFileDescriptor(Uri.parse(a.getString("uri")), "r").detachFd());
        case "stat":
          return meta(Uri.parse(a.getString("uri")), "", false).toString();
        case "encrypt":
        case "decrypt":
          return JSONObject.quote(crypt(op.equals("encrypt"), a.getString("value")));
        case "conditions":
          ConnectivityManager cm = ctx.getSystemService(ConnectivityManager.class);
          NetworkCapabilities nc = cm.getNetworkCapabilities(cm.getActiveNetwork());
          BatteryManager bm = ctx.getSystemService(BatteryManager.class);
          PowerManager pm = ctx.getSystemService(PowerManager.class);
          return j(
                  "online",
                  nc != null && nc.hasCapability(NetworkCapabilities.NET_CAPABILITY_VALIDATED),
                  "wifi",
                  nc != null && nc.hasTransport(NetworkCapabilities.TRANSPORT_WIFI),
                  "battery",
                  bm.getIntProperty(BatteryManager.BATTERY_PROPERTY_CAPACITY),
                  "charging",
                  bm.isCharging(),
                  "hot",
                  pm.getCurrentThermalStatus() >= PowerManager.THERMAL_STATUS_SEVERE,
                  "saver",
                  pm.isPowerSaveMode(),
                  "hour",
                  LocalTime.now().getHour(),
                  "running",
                  current())
              .toString();
      }
    } catch (Exception ignored) {
    }
    return "null";
  }

  static String col(Cursor c, String key, String def) {
    int i = c.getColumnIndex(key);
    return i < 0 || c.isNull(i) ? def : c.getString(i);
  }

  static long number(Cursor c, String key) {
    try {
      return Long.parseLong(col(c, key, "0"));
    } catch (Exception e) {
      return 0;
    }
  }

  JSONObject item(Uri u, Cursor c, String path, boolean capture) throws Exception {
    String name = col(c, "_display_name", "Untitled"), mime = col(c, "mime_type", "");
    if (mime.isEmpty()) mime = cr.getType(u);
    long changed = number(c, "last_modified"), size = number(c, "_size");
    long taken = number(c, "datetaken");
    if (capture
        && taken == 0
        && mime != null
        && (mime.startsWith("image/") || mime.startsWith("video/"))) {
      try {
        Uri media = MediaStore.getMediaUri(ctx, u);
        if (media != null)
          try (Cursor m =
              cr.query(media, new String[] {"datetaken", "is_pending"}, null, null, null)) {
            if (m != null && m.moveToFirst()) {
              taken = number(m, "datetaken");
              if (number(m, "is_pending") == 1) size = 0;
            }
          }
      } catch (Exception ignored) {
      }
    }
    long stamp = taken > 0 ? taken : changed;
    LocalDate date =
        stamp <= 0 || stamp > System.currentTimeMillis() + 86400000
            ? LocalDate.now()
            : Instant.ofEpochMilli(stamp).atZone(ZoneId.systemDefault()).toLocalDate();
    return j(
        "name",
        name,
        "uri",
        u.toString(),
        "mime",
        mime == null ? "application/octet-stream" : mime,
        "size",
        size,
        "mtime",
        changed,
        "date",
        date.toString(),
        "path",
        path + "/" + Uri.decode(u.toString()));
  }

  JSONObject meta(Uri u, String path, boolean capture) throws Exception {
    try (Cursor c = cr.query(u, null, null, null, null)) {
      if (c == null || !c.moveToFirst()) throw new java.io.IOException();
      return item(u, c, path, capture);
    }
  }

  static final String[] PROJ = {
    "document_id", "_display_name", "mime_type", "_size", "last_modified"
  };

  static class Stats {
    int count;
    long bytes;
  }

  Stats scan(String source, boolean preview) throws Exception {
    Uri tree = Uri.parse(source);
    Stats totals = new Stats();
    try {
      walk(tree, DocumentsContract.getTreeDocumentId(tree), source, 0, preview, totals);
      if (!preview) run("discover", j("source", source, "end", true));
    } catch (Exception ex) {
      if (!preview) run("issue", j("uri", source));
      throw ex;
    }
    return totals;
  }

  private void walk(Uri tree, String id, String src, int depth, boolean preview, Stats totals)
      throws Exception {
    if (depth > 32 || !current()) throw new java.io.IOException();
    Uri uri = DocumentsContract.buildChildDocumentsUriUsingTree(tree, id);
    try (Cursor cursor = cr.query(uri, PROJ, null, null, null)) {
      if (cursor == null || cursor.getExtras().getBoolean(DocumentsContract.EXTRA_LOADING))
        throw new java.io.IOException();
      JSONArray batch = new JSONArray();
      while (cursor.moveToNext()) {
        String name = col(cursor, "_display_name", ""), child = col(cursor, "document_id", "");
        if (name.startsWith(".") || name.equalsIgnoreCase("cache") || child.isEmpty()) continue;
        if (DocumentsContract.Document.MIME_TYPE_DIR.equals(col(cursor, "mime_type", ""))) {
          walk(tree, child, src, depth + 1, preview, totals);
          continue;
        }
        batch.put(
            item(DocumentsContract.buildDocumentUriUsingTree(tree, child), cursor, id, false));
        if (batch.length() >= 96) {
          flush(src, batch, preview, totals);
          batch = new JSONArray();
        }
      }
      if (batch.length() > 0) flush(src, batch, preview, totals);
    }
  }

  void flush(String src, JSONArray items, boolean preview, Stats totals) throws Exception {
    if (!current()) throw new java.io.IOException();
    if (!preview) {
      JSONObject changes = run("changes", j("source", src, "items", items));
      JSONArray fresh = new JSONArray(), indices = changes.getJSONArray("indices");
      for (int i = 0; i < indices.length(); i++) {
        JSONObject it = items.getJSONObject(indices.getInt(i));
        if (changes.getBoolean("capture") && it.getString("mime").matches("(image|video)/.*")) {
          try {
            JSONObject media = meta(Uri.parse(it.getString("uri")), it.getString("path"), true);
            if (media.getLong("size") <= 0) continue;
            it.put("date", media.getString("date"));
          } catch (Exception ignored) {
          }
        }
        fresh.put(it);
      }
      items = fresh;
      if (items.length() == 0) return;
    }
    JSONObject result = run("discover", j("source", src, "items", items, "preview", preview));
    if (result.has("error")) throw new java.io.IOException();
    totals.count += result.getInt("count");
    totals.bytes += result.getLong("bytes");
  }
}
