package win.marzuki.cloud;

import android.app.*;
import android.content.*;
import android.database.ContentObserver;
import android.graphics.*;
import android.net.*;
import android.os.*;
import android.provider.*;
import android.view.*;
import android.widget.*;
import com.google.android.gms.auth.api.identity.*;
import com.google.android.gms.common.api.ApiException;
import java.io.*;
import java.security.MessageDigest;
import java.time.LocalDate;
import java.util.*;
import java.util.concurrent.*;
import org.json.*;

public final class Main extends Activity {
  static final int CONSENT = 10, TREE = 11, PICK = 12, WALL = 13;
  final ExecutorService io = Executors.newSingleThreadExecutor();
  final Handler main = new Handler(Looper.getMainLooper());
  final Deque<String> history = new ArrayDeque<>();
  final Set<String> selected = new LinkedHashSet<>();
  String page = "home", query = "", level = "", fingerprint = "";
  int offset, generation;
  CloudView view;
  Bridge bridge;
  boolean active, waiting, ready, observing;
  View spinner;
  final Runnable refresh =
      () -> {
        if (active && ready) render(false);
      };
  final BroadcastReceiver updates =
      new BroadcastReceiver() {
        public void onReceive(Context ctx, Intent i) {
          main.removeCallbacks(refresh);
          main.postDelayed(refresh, 300);
        }
      };
  final Runnable changed =
      () -> {
        if (active && ready) SyncWorker.kick(this, 6);
      };
  final ContentObserver observer =
      new ContentObserver(main) {
        public void onChange(boolean self) {
          main.removeCallbacks(changed);
          main.postDelayed(changed, 1800);
        }
      };
  final Runnable tick =
      new Runnable() {
        public void run() {
          if (active
              && !isFinishing()
              && ready
              && (page.equals("activity") || page.startsWith("job:") || page.equals("home"))) {
            render(false);
          }
        }
      };

  @Override
  public void onCreate(Bundle b) {
    super.onCreate(b);
    bridge = new Bridge(this);
    if (bridge.account.isEmpty()) page = "welcome";
    else if (!bridge.prefs.getBoolean("ready", false)) page = "sources";
    else if (getIntent().getBooleanExtra("activity", false)) page = "activity";
    if (b != null) {
      page = b.getString("page", page);
      query = b.getString("query", "");
      offset = b.getInt("offset");
    }
    view = new CloudView(this);
    setContentView(view);
    spinner = new ProgressBar(this);
    spinner.setVisibility(View.GONE);
    view.addView(
        spinner,
        new android.widget.FrameLayout.LayoutParams(view.d(44), view.d(44), Gravity.CENTER));
    try {
      byte[] cert =
          getPackageManager()
              .getPackageInfo(
                  getPackageName(), android.content.pm.PackageManager.GET_SIGNING_CERTIFICATES)
              .signingInfo
              .getApkContentsSigners()[0]
              .toByteArray();
      StringJoiner bits = new StringJoiner(":");
      for (byte v : MessageDigest.getInstance("SHA-1").digest(cert))
        bits.add(String.format(Locale.US, "%02X", v));
      fingerprint = bits.toString();
    } catch (Exception ignored) {
    }
  }

  protected void onSaveInstanceState(Bundle b) {
    super.onSaveInstanceState(b);
    b.putString("page", page);
    b.putString("query", query);
    b.putInt("offset", offset);
  }

  protected void onResume() {
    super.onResume();
    active = true;
    IntentFilter filter = new IntentFilter(getPackageName() + ".SYNC");
    filter.addAction(Intent.ACTION_DATE_CHANGED);
    filter.addAction(Intent.ACTION_TIMEZONE_CHANGED);
    androidx.core.content.ContextCompat.registerReceiver(
        this, updates, filter, androidx.core.content.ContextCompat.RECEIVER_NOT_EXPORTED);
    if (!bridge.current()) {
      bridge = new Bridge(this);
      history.clear();
      page = bridge.account.isEmpty() ? "welcome" : "home";
    }
    render(false);
    watch(false);
  }

  protected void onPause() {
    active = false;
    unregisterReceiver(updates);
    main.removeCallbacks(refresh);
    main.removeCallbacks(tick);
    main.removeCallbacks(changed);
    unwatch();
    super.onPause();
  }

  protected void onDestroy() {
    io.shutdownNow();
    view.images.shutdownNow();
    view.cache.evictAll();
    super.onDestroy();
  }

  public void onTrimMemory(int level) {
    super.onTrimMemory(level);
    if (view != null && level >= 10) view.cache.evictAll();
  }

  void unwatch() {
    if (observing) {
      getContentResolver().unregisterContentObserver(observer);
      observing = false;
    }
  }

  void watch(boolean kick) {
    unwatch();
    Bridge b = bridge;
    if (b.account.isEmpty()) return;
    io.execute(
        () -> {
          try {
            JSONObject cfg = b.run("sources");
            if (!b.current()) return;
            boolean auto = cfg.optBoolean("auto");
            SyncWorker.schedule(
                b.ctx,
                cfg.optBoolean("background")
                    && (auto || cfg.optBoolean("summary") || cfg.optInt("pending") > 0));
            if (kick) SyncWorker.kick(b.ctx, 0);
            main.post(
                () -> {
                  if (!active || !auto || !b.current()) return;
                  try {
                    JSONArray a = cfg.getJSONArray("sources");
                    for (int i = 0; i < a.length(); i++) {
                      getContentResolver()
                          .registerContentObserver(
                              Uri.parse(a.getJSONObject(i).getString("uri")), true, observer);
                      observing = true;
                    }
                    getContentResolver()
                        .registerContentObserver(
                            MediaStore.Files.getContentUri("external"), true, observer);
                    observing = true;
                  } catch (Exception ignored) {
                  }
                });
          } catch (Exception ignored) {
          }
        });
  }

  void toast(String text) {
    Toast.makeText(this, text, Toast.LENGTH_SHORT).show();
  }

  void busy(boolean on) {
    waiting = on;
    spinner.setVisibility(on ? View.VISIBLE : View.GONE);
  }

  interface Task {
    JSONObject run() throws Exception;
  }

  interface Done {
    void apply(JSONObject v) throws Exception;
  }

  void work(Task task, Done done) {
    if (waiting) return;
    busy(true);
    Bridge b = bridge;
    io.execute(
        () -> {
          JSONObject result;
          try {
            result = task.run();
          } catch (Exception ex) {
            result =
                Bridge.j(
                    "error",
                    ex instanceof SecurityException
                        ? "File access was denied"
                        : "Could not finish. Check access and try again.");
          }
          JSONObject value = result;
          main.post(
              () -> {
                if (isDestroyed()) return;
                busy(false);
                if (!b.current()) return;
                if (value.has("error")) {
                  String error = value.optString("error");
                  toast(error);
                  if (error.equals(Bridge.AUTH)) render(false);
                  else if (bridge.account.isEmpty() && error.equals("Drive request declined"))
                    explainSetup();
                  return;
                }
                try {
                  done.apply(value);
                } catch (Exception e) {
                  toast("Could not finish this action");
                }
              });
        });
  }

  void render(boolean reset) {
    if (isDestroyed()) return;
    int id = ++generation;
    Bridge b = bridge;
    String screen = page;
    JSONObject arg =
        Bridge.j(
            "page",
            page,
            "sha",
            fingerprint,
            "query",
            query,
            "level",
            level,
            "offsetRows",
            offset,
            "selected",
            new JSONArray(selected));
    io.execute(
        () -> {
          try {
            ConnectivityManager cm = getSystemService(ConnectivityManager.class);
            arg.put("online", cm.getActiveNetwork() != null);
            JSONObject m = b.run("render", arg);
            main.post(
                () -> {
                  if (id != generation || !b.current() || isDestroyed()) return;
                  if (m.has("error")) {
                    toast(m.optString("error"));
                    if (!screen.equals("home")) tab("home");
                    return;
                  }
                  ready = m.optBoolean("ready");
                  String digest = m.toString();
                  if (reset || !screen.equals(view.lastScreen) || !digest.equals(view.getTag())) {
                    view.setTag(digest);
                    view.show(m, screen, reset);
                  }
                  main.removeCallbacks(tick);
                  if (active
                      && ready
                      && (page.equals("activity") || page.startsWith("job:") || page.equals("home"))
                      && m.optBoolean("pending"))
                    main.postDelayed(tick, page.equals("home") ? 4200 : 1650);
                });
          } catch (Exception e) {
            main.post(
                () -> {
                  if (id == generation) toast("Unable to read app data");
                });
          }
        });
  }

  void show(String dest) {
    page = dest;
    offset = 0;
    level = "";
    selected.clear();
    render(true);
  }

  void tab(String dest) {
    history.clear();
    show(dest);
  }

  void go(String dest) {
    if (!dest.equals(page)) history.push(page);
    show(dest);
  }

  @Override
  public void onBackPressed() {
    if (waiting) return;
    if (!selected.isEmpty()) {
      selected.clear();
      render(false);
    } else if (!history.isEmpty()) show(history.pop());
    else if (ready && !page.equals("home")) tab("home");
    else super.onBackPressed();
  }

  void confirm(String title, String msg, String action, Runnable yes) {
    new AlertDialog.Builder(this)
        .setTitle(title)
        .setMessage(msg)
        .setNegativeButton("Cancel", null)
        .setPositiveButton(action, (d, w) -> yes.run())
        .show();
  }

  void copy(String value) {
    getSystemService(ClipboardManager.class)
        .setPrimaryClip(ClipData.newPlainText("Marzuki Cloud", value));
    if (view.haptic)
      view.performHapticFeedback(
          Build.VERSION.SDK_INT >= 30
              ? HapticFeedbackConstants.CONFIRM
              : HapticFeedbackConstants.VIRTUAL_KEY);
    TextView t = view.text("Link copied", 15, CloudView.INK, true);
    t.setGravity(Gravity.CENTER);
    t.setPadding(view.d(25), view.d(13), view.d(25), view.d(13));
    view.pane(t, 4, 26);
    FrameLayout.LayoutParams p =
        new FrameLayout.LayoutParams(-2, -2, Gravity.CENTER_HORIZONTAL | Gravity.BOTTOM);
    p.bottomMargin = view.d(110);
    view.addView(t, p);
    if (view.animate) {
      t.setAlpha(0);
      t.animate().alpha(1).setDuration(150).start();
    }
    main.postDelayed(() -> view.removeView(t), 1500);
  }

  void share(String value) {
    startActivity(
        Intent.createChooser(
            new Intent(Intent.ACTION_SEND).setType("text/plain").putExtra(Intent.EXTRA_TEXT, value),
            "Share"));
  }

  void external(Intent i) {
    try {
      startActivity(i);
    } catch (Exception e) {
      toast("No compatible app available");
    }
  }

  void explainSetup() {
    confirm(
        "Google Drive setup",
        "Check the Android OAuth client, test user and signing certificate. Google Play services"
            + " and an internet connection are required.",
        "Setup guide",
        () -> {
          if (bridge.account.isEmpty()) go("setup");
          else {
            getSystemService(ClipboardManager.class)
                .setPrimaryClip(ClipData.newPlainText("SHA-1", fingerprint));
            toast("Signing SHA-1 copied");
          }
        });
  }

  void login(boolean change) {
    if (waiting) return;
    busy(true);
    if (change) {
      Intent choose =
          android.accounts.AccountManager.newChooseAccountIntent(
              null, null, new String[] {"com.google"}, null, null, null, null);
      busy(false);
      startActivityForResult(choose, 14);
      return;
    }
    authorize(bridge.email);
  }

  void authorize(String email) {
    busy(true);
    Identity.getAuthorizationClient(this)
        .authorize(Bridge.request(email))
        .addOnSuccessListener(
            this,
            result -> {
              busy(false);
              if (result.hasResolution()) {
                try {
                  startIntentSenderForResult(
                      result.getPendingIntent().getIntentSender(), CONSENT, null, 0, 0, 0);
                } catch (Exception e) {
                  explainSetup();
                }
              } else connected(result);
            })
        .addOnFailureListener(
            this,
            e -> {
              busy(false);
              if (e instanceof ApiException && ((ApiException) e).getStatusCode() == 16)
                toast("Connection cancelled");
              else explainSetup();
            });
  }

  void connected(AuthorizationResult auth) {
    if (auth.getAccessToken() == null) {
      explainSetup();
      return;
    }
    work(
        () -> {
          synchronized (Bridge.TRANSFER) {
            return bridge.run("login", Bridge.j("token", auth.getAccessToken()));
          }
        },
        v -> {
          boolean onboard = v.getBoolean("onboard");
          unwatch();
          bridge
              .prefs
              .edit()
              .putString("account", v.getString("account"))
              .putString("email", v.getString("email"))
              .putBoolean("ready", !onboard)
              .apply();
          bridge = new Bridge(this);
          view.cache.evictAll();
          view.wall = "";
          tab(onboard ? "sources" : "home");
          watch(!onboard);
        });
  }

  void logout() {
    unwatch();
    bridge.prefs.edit().clear().apply();
    bridge = new Bridge(this);
    SyncWorker.schedule(this, false);
    androidx.work.WorkManager.getInstance(this).cancelUniqueWork("transfer");
    view.cache.evictAll();
    view.wall = "";
    tab("welcome");
  }

  void access(String id, String change) {
    work(
        () -> bridge.authorized("access", Bridge.j("id", id, "change", change)),
        v -> {
          level = v.getString("level");
          render(false);
          if (!change.isEmpty()) {
            toast(level);
            return;
          }
          boolean pub = v.optBoolean("public");
          String name = "";
          try {
            JSONArray rows = bridgeModel().getJSONArray("rows");
            for (int j = 0; j < rows.length(); j++) {
              JSONObject row = rows.getJSONObject(j);
              if (id.equals(row.optString("id"))) name = row.getString("title");
            }
          } catch (Exception ignored) {
          }
          if (name.isEmpty() || pub && !v.optBoolean("reader")) {
            toast("Manage this permission in Google Drive");
            return;
          }
          confirm(
              level,
              (pub ? "Remove link-based reader access to " : "Allow anyone with the link to view ")
                  + name
                  + "? Folder access can extend to child files. You can revoke direct link access"
                  + " later. Inherited access must be changed on its parent.",
              pub ? "Revoke" : "Allow viewing",
              () -> access(id, pub ? "revoke" : "grant"));
        });
  }

  JSONObject bridgeModel() throws JSONException {
    return new JSONObject((String) view.getTag());
  }

  void files(int request) {
    Intent intent =
        new Intent(
            request == TREE ? Intent.ACTION_OPEN_DOCUMENT_TREE : Intent.ACTION_OPEN_DOCUMENT);
    if (request != TREE)
      intent
          .addCategory(Intent.CATEGORY_OPENABLE)
          .setType(request == WALL ? "image/*" : "*/*")
          .putExtra(Intent.EXTRA_ALLOW_MULTIPLE, request == PICK);
    intent.addFlags(
        Intent.FLAG_GRANT_READ_URI_PERMISSION | Intent.FLAG_GRANT_PERSISTABLE_URI_PERMISSION);
    try {
      startActivityForResult(intent, request);
    } catch (Exception e) {
      toast("Android file picker unavailable");
    }
  }

  void dispatch(String cmd) {
    if (waiting || cmd.isEmpty()) return;
    int i = cmd.indexOf(':');
    String op = i < 0 ? cmd : cmd.substring(0, i), arg = i < 0 ? "" : cmd.substring(i + 1);
    switch (op) {
      case "tab":
        tab(arg);
        break;
      case "back":
        onBackPressed();
        break;
      case "go":
        if (arg.startsWith("link:") && !selected.isEmpty()) dispatch("select:" + arg.substring(5));
        else go(arg);
        break;
      case "login":
        login(false);
        break;
      case "switch":
        login(true);
        break;
      case "fingerprint":
        getSystemService(ClipboardManager.class)
            .setPrimaryClip(ClipData.newPlainText("SHA-1", fingerprint));
        toast("Signing SHA-1 copied");
        break;
      case "signout":
        confirm(
            "Sign out?",
            "Queued files will stay on this phone until you reconnect.",
            "Sign out",
            this::logout);
        break;
      case "disconnect":
        confirm(
            "Disconnect Google Drive?",
            "Revoke Drive access and stop uploads. Files already in Drive stay there.",
            "Disconnect",
            () -> {
              busy(true);
              Identity.getAuthorizationClient(this)
                  .revokeAccess(
                      RevokeAccessRequest.builder()
                          .setAccount(new android.accounts.Account(bridge.email, "com.google"))
                          .setScopes(Bridge.SCOPES)
                          .build())
                  .addOnCompleteListener(
                      this,
                      t -> {
                        busy(false);
                        if (t.isSuccessful()) logout();
                        else toast("Could not revoke access. Check your connection.");
                      });
            });
        break;
      case "pick":
        files(PICK);
        break;
      case "tree":
        files(TREE);
        break;
      case "wallpaper":
        files(WALL);
        break;
      case "local":
        external(
            new Intent(Intent.ACTION_VIEW, Uri.parse(arg))
                .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION));
        break;
      case "access":
        access(arg, "");
        break;
      case "select":
        if (!selected.remove(arg) && selected.size() < 120) selected.add(arg);
        render(false);
        break;
      case "unselect":
        selected.clear();
        render(false);
        break;
      case "next":
        offset += 60;
        render(true);
        break;
      case "prev":
        offset = Math.max(0, offset - 60);
        render(true);
        break;
      case "search":
        {
          EditText field = new EditText(this);
          field.setSingleLine();
          field.setHint("File name");
          field.setText(query);
          new AlertDialog.Builder(this)
              .setTitle("Search uploads")
              .setView(field)
              .setNegativeButton("Cancel", null)
              .setPositiveButton(
                  "Search",
                  (d, w) -> {
                    query = field.getText().toString().trim();
                    go("search");
                  })
              .show();
          break;
        }
      case "calendar":
        {
          LocalDate today = LocalDate.now();
          new DatePickerDialog(
                  this,
                  (v, y, m, day) ->
                      action(cmd, Bridge.j("date", LocalDate.of(y, m + 1, day).toString())),
                  today.getYear(),
                  today.getMonthValue() - 1,
                  today.getDayOfMonth())
              .show();
          break;
        }
      case "mapping":
        {
          String[] options = {
            "Automatic", "Camera", "Screenshots", "Documents", "Videos", "WhatsApp", "Downloads"
          };
          new AlertDialog.Builder(this)
              .setTitle("Destination category")
              .setItems(options, (d, k) -> action(cmd, Bridge.j("map", k == 0 ? "" : options[k])))
              .show();
          break;
        }
      case "clearcache":
        view.cache.evictAll();
        toast("Thumbnails cleared");
        break;
      case "notify":
        external(
            new Intent(Settings.ACTION_APP_NOTIFICATION_SETTINGS)
                .putExtra(Settings.EXTRA_APP_PACKAGE, getPackageName()));
        break;
      case "licenses":
        work(
            () -> {
              StringBuilder out = new StringBuilder();
              for (String name : new String[] {"MANROPE.txt", "LUCIDE.txt", "NOTICES.txt"})
                out.append(CloudView.read(getAssets().open(name))).append("\n");
              return Bridge.j("text", out.toString());
            },
            v ->
                new AlertDialog.Builder(this)
                    .setTitle("Open-source notices")
                    .setMessage(v.getString("text"))
                    .setPositiveButton("Close", null)
                    .show());
        break;
      case "sync":
        watch(true);
        toast("Sync requested");
        render(false);
        break;
      case "again":
      case "cancel":
      case "remove":
      case "clear":
        confirm(
            op.equals("again")
                ? "Upload an additional copy?"
                : op.equals("clear")
                    ? "Hide completed uploads?"
                    : op.equals("remove") ? "Remove this source?" : "Cancel this upload?",
            "Existing local and cloud files will be kept.",
            "Continue",
            () -> action(cmd, Bridge.j()));
        break;
      default:
        action(cmd, Bridge.j("selected", new JSONArray(selected)));
    }
  }

  void action(String cmd, JSONObject args) {
    work(
        () -> bridge.run(cmd, args),
        v -> {
          if (v.has("url")) {
            String url = v.getString("url");
            if (cmd.startsWith("share:")) share(url);
            else if (cmd.startsWith("open:"))
              external(new Intent(Intent.ACTION_VIEW, Uri.parse(url)));
            else {
              copy(url);
              selected.clear();
              render(false);
            }
            return;
          }
          if (v.has("go")) {
            go(v.getString("go"));
            return;
          }
          if (v.has("text")) {
            share(v.getString("text"));
            return;
          }
          if (cmd.equals("confirm")) {
            bridge.prefs.edit().putBoolean("ready", true).apply();
            tab("home");
            if (Build.VERSION.SDK_INT >= 33
                && checkSelfPermission("android.permission.POST_NOTIFICATIONS")
                    != android.content.pm.PackageManager.PERMISSION_GRANTED)
              confirm(
                  "Upload notifications",
                  "Get a notification when uploads finish or need attention.",
                  "Allow",
                  () ->
                      requestPermissions(
                          new String[] {"android.permission.POST_NOTIFICATIONS"}, 20));
          } else if (cmd.startsWith("again:")
              || cmd.startsWith("cancel:")
              || cmd.startsWith("resume:")) tab("activity");
          else render(false);
          if (cmd.startsWith("source")
              || cmd.startsWith("remove:")
              || cmd.matches(
                  "toggle:(auto|wifi|charging|saver|background|summary|paused|quiet|novideo|off.*)")
              || cmd.equals("confirm")
              || cmd.equals("retry")
              || cmd.startsWith("resume:")
              || cmd.startsWith("again:")) watch(true);
        });
  }

  @Override
  protected void onActivityResult(int request, int result, Intent data) {
    super.onActivityResult(request, result, data);
    busy(false);
    if (result != RESULT_OK || data == null) {
      toast("Cancelled");
      return;
    }
    if (request == 14) {
      String account = data.getStringExtra(android.accounts.AccountManager.KEY_ACCOUNT_NAME);
      if (account != null) authorize(account);
      return;
    }
    if (request == CONSENT) {
      try {
        connected(Identity.getAuthorizationClient(this).getAuthorizationResultFromIntent(data));
      } catch (Exception e) {
        explainSetup();
      }
      return;
    }
    Uri uri = data.getData();
    if (request == WALL && uri != null) {
      work(
          () -> {
            ImageDecoder.Source src = ImageDecoder.createSource(getContentResolver(), uri);
            Bitmap bmp =
                ImageDecoder.decodeBitmap(
                    src,
                    (decoder, info, source) -> {
                      int w = info.getSize().getWidth(), h = info.getSize().getHeight();
                      float scale = Math.min(1, 1800f / Math.max(w, h));
                      decoder.setTargetSize(
                          Math.max(1, (int) (w * scale)), Math.max(1, (int) (h * scale)));
                    });
            try (FileOutputStream out = openFileOutput("wall-" + bridge.account, MODE_PRIVATE)) {
              bmp.compress(Bitmap.CompressFormat.JPEG, 85, out);
            }
            return bridge.run("custom");
          },
          v -> {
            view.wall = "";
            view.setTag(null);
            render(false);
          });
      return;
    }
    if (request == TREE && uri != null) {
      work(
          () -> {
            Bridge.Stats stats = bridge.scan(uri.toString(), true);
            return Bridge.j("count", stats.count, "bytes", stats.bytes);
          },
          v -> {
            String estimate =
                String.format(
                    Locale.US,
                    "Include existing files · %d items, %.1f MB",
                    v.getInt("count"),
                    v.getLong("bytes") / 1048576.0);
            new AlertDialog.Builder(this)
                .setTitle("Files to back up")
                .setSingleChoiceItems(new String[] {"New files only", estimate}, 0, null)
                .setNegativeButton("Cancel", null)
                .setPositiveButton(
                    "Add folder",
                    (dialog, which) -> {
                      boolean include =
                          ((AlertDialog) dialog).getListView().getCheckedItemPosition() == 1;
                      try {
                        getContentResolver()
                            .takePersistableUriPermission(
                                uri, Intent.FLAG_GRANT_READ_URI_PERMISSION);
                      } catch (Exception e) {
                        toast("Choose a folder with persistent read access");
                        return;
                      }
                      String label = DocumentsContract.getTreeDocumentId(uri);
                      work(
                          () -> {
                            JSONObject response =
                                bridge.run(
                                    "source",
                                    Bridge.j(
                                        "uri",
                                        uri.toString(),
                                        "label",
                                        label,
                                        "existing",
                                        include));
                            if (!include) bridge.scan(uri.toString(), false);
                            return response;
                          },
                          x -> {
                            render(false);
                            if (ready) watch(true);
                          });
                    })
                .show();
          });
      return;
    }
    if (request == PICK) {
      work(
          () -> {
            ClipData clip = data.getClipData();
            int count = clip == null ? 1 : clip.getItemCount(), added = 0;
            for (int i = 0; i < count; i++) {
              Uri u = clip == null ? uri : clip.getItemAt(i).getUri();
              if (u == null) continue;
              try {
                getContentResolver()
                    .takePersistableUriPermission(u, Intent.FLAG_GRANT_READ_URI_PERMISSION);
                added +=
                    bridge
                        .run(
                            "discover",
                            Bridge.j(
                                "source",
                                "manual",
                                "items",
                                new JSONArray().put(bridge.meta(u, "", true))))
                        .optInt("count");
              } catch (Exception ignored) {
              }
            }
            return Bridge.j("added", added, "count", count);
          },
          v -> {
            toast(v.getInt("added") + " of " + v.getInt("count") + " files queued");
            if (v.getInt("added") > 0) {
              tab("activity");
              SyncWorker.kick(this, 6);
              watch(false);
            }
          });
    }
  }
}
