package win.marzuki.cloud;

import static org.junit.Assert.*;

import android.graphics.*;
import android.view.*;
import android.widget.*;
import java.io.*;
import org.json.*;
import org.junit.*;
import org.junit.runner.RunWith;
import org.robolectric.*;
import org.robolectric.annotation.*;

@RunWith(RobolectricTestRunner.class)
@Config(sdk = 34, qualifiers = "w390dp-h845dp-port-xhdpi")
@GraphicsMode(GraphicsMode.Mode.NATIVE)
public class ScreenTest {
  @Test
  public void welcomeAndSetup() throws Exception {
    Main main = Robolectric.buildActivity(Main.class).setup().get();
    main.generation++;
    Bridge b = main.bridge;
    JSONObject model = b.run("render", Bridge.j("page", "welcome"));
    assertEquals("Marzuki Cloud", model.getJSONArray("rows").getJSONObject(0).getString("title"));
    assertTrue(main.view.paths.containsKey("settings"));
    main.view.show(model, "welcome", true);
    draw(main.view, "welcome", 390, 845);
    assertTrue(main.view.list.getChildCount() > 0);
    View row = main.view.list.getChildAt(main.view.list.getChildCount() - 1);
    assertTrue(row instanceof ViewGroup);
    View setupButton = ((ViewGroup) row).getChildAt(0);
    assertTrue(setupButton.isClickable());
    Rect rect = new Rect();
    setupButton.getDrawingRect(rect);
    main.view.offsetDescendantRectToMyCoords(setupButton, rect);
    assertTrue(rect.centerY() > 0);
    long time = android.os.SystemClock.uptimeMillis();
    for (int a : new int[] {MotionEvent.ACTION_DOWN, MotionEvent.ACTION_UP}) {
      MotionEvent event =
          MotionEvent.obtain(time, time + 20 * a, a, rect.centerX(), rect.centerY(), 0);
      main.view.dispatchTouchEvent(event);
      event.recycle();
    }
    org.robolectric.Shadows.shadowOf(android.os.Looper.getMainLooper())
        .idleFor(java.time.Duration.ofMillis(500));
    assertEquals("setup", main.page);
    main.generation++;
    JSONObject setup = b.run("render", Bridge.j("page", "setup", "sha", "TEST"));
    main.view.show(setup, "setup", true);
    draw(main.view, "setup", 320, 620);
    b.prefs.edit().putString("account", "localtest").commit();
    Bridge test = new Bridge(main);
    test.run("sources");
    String path =
        main.getNoBackupFilesDir()
            + "/"
            + java.util.HexFormat.of()
                .formatHex(
                    java.security.MessageDigest.getInstance("SHA-256")
                        .digest("localtest".getBytes()))
            + ".sqlite";
    try (android.database.sqlite.SQLiteDatabase db =
        android.database.sqlite.SQLiteDatabase.openDatabase(path, null, 0)) {
      db.execSQL(
          "INSERT OR REPLACE INTO kv VALUES('ready','1'),('profile',?)",
          new Object[] {
            Bridge.j(
                    "user",
                    Bridge.j("displayName", "Test account", "emailAddress", "test@example.invalid"),
                    "storageQuota",
                    Bridge.j("usage", "2000000000", "limit", "6000000000"))
                .toString()
          });
    }
    for (String page :
        new String[] {
          "home",
          "activity",
          "settings",
          "files",
          "sources",
          "review",
          "appearance",
          "notifications",
          "about",
          "preferences",
          "account",
          "categories",
          "recent",
          "favorites",
          "search"
        }) {
      JSONObject v = test.run("render", Bridge.j("page", page));
      assertTrue(page + v, v.has("rows"));
      v.put("motion", 0);
      main.view.show(v, page, true);
      draw(main.view, page, 390, 845);
    }
    String day = "Marzuki Cloud/2026/December/29 December";
    try (android.database.sqlite.SQLiteDatabase db =
        android.database.sqlite.SQLiteDatabase.openDatabase(path, null, 0)) {
      db.execSQL(
          "INSERT INTO folder(path,id,parent,link,created) VALUES (?, 'day', 'month',"
              + " 'https://example.invalid/day', '2026-12-29T10:00:00Z')",
          new Object[] {day});
      for (String cat :
          new String[] {"Camera", "Screenshots", "Documents", "Videos", "WhatsApp", "Downloads"}) {
        db.execSQL(
            "INSERT INTO folder(path,id,parent,link,created) VALUES (?, ?, 'day',"
                + " 'https://example.invalid/test', '2026-12-29T10:00:00Z')",
            new Object[] {day + "/" + cat, cat});
      }
      db.execSQL(
          "INSERT INTO jobs (uri,day,category,name,size,mime,state,remote,completed,link) VALUES"
              + " ('content://fixture/plan',?,'Documents','Roof"
              + " plan.dwg',2000000,'image/vnd.dwg','Completed','abc',1798562080,'https://example.invalid/test')",
          new Object[] {day});
      db.execSQL(
          "INSERT INTO jobs (uri,day,category,name,size,mime,state,sent,speed) VALUES"
              + " ('content://fixture/report',?,'Documents','Field"
              + " report.pdf',3000000,'application/pdf','Uploading',1024000,34567)",
          new Object[] {day});
    }
    for (String page :
        new String[] {
          "folder:" + day,
          "folder:" + day + "/Documents",
          "link:day",
          "link:abc",
          "job:2",
          "activity"
        }) {
      JSONObject v = test.run("render", Bridge.j("page", page));
      assertTrue(page + v, v.has("rows"));
      v.put("motion", 0);
      main.view.show(v, page, true);
      draw(main.view, page.replaceAll("[^a-zA-Z0-9]", "_"), 390, 845);
    }
    assertTrue(test.run("toggle:wifi").length() == 0);
    assertEquals("https://example.invalid/test", test.run("copy:abc").getString("url"));
    assertTrue(test.run("toggle:grid").length() == 0);
    main.view.show(
        test.run("render", Bridge.j("page", "folder:" + day + "/Documents")), "grid", true);
    draw(main.view, "grid", 320, 640);
  }

  static void draw(CloudView v, String label, int w, int h) throws Exception {
    int width = v.d(w), height = v.d(h);
    v.measure(
        View.MeasureSpec.makeMeasureSpec(width, View.MeasureSpec.EXACTLY),
        View.MeasureSpec.makeMeasureSpec(height, View.MeasureSpec.EXACTLY));
    v.layout(0, 0, width, height);
    v.list.animate().cancel();
    v.list.setTranslationY(0);
    v.list.setAlpha(1);
    v.wallpaper.setImageBitmap(
        BitmapFactory.decodeStream(v.getContext().getAssets().open("dusk.webp")));
    Bitmap b = Bitmap.createBitmap(width, height, Bitmap.Config.ARGB_8888);
    v.draw(new Canvas(b));
    File folder = new File("build/test-renders");
    folder.mkdirs();
    try (FileOutputStream out = new FileOutputStream(new File(folder, label + ".png"))) {
      b.compress(Bitmap.CompressFormat.PNG, 100, out);
    }
  }
}
