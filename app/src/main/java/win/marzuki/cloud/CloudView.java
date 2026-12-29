package win.marzuki.cloud;

import static android.view.ViewGroup.LayoutParams.*;

import android.animation.*;
import android.content.*;
import android.graphics.*;
import android.graphics.drawable.*;
import android.os.*;
import android.text.*;
import android.util.*;
import android.view.*;
import android.view.animation.*;
import android.widget.*;
import androidx.core.graphics.PathParser;
import java.io.*;
import java.util.*;
import java.util.concurrent.*;
import org.json.*;

final class CloudView extends FrameLayout {
  static final int WHITE = 0xfffaf9f6, MUTED = 0xffe2e4e5, ICE = 0xff80eff8, INK = 0xff211f1c;
  final Main host;
  final ImageView wallpaper;
  final LinearLayout body;
  final ListView list;
  final Typeface regular, bold;
  final Map<String, Path> paths = new HashMap<>();
  final ThreadPoolExecutor images =
      new ThreadPoolExecutor(
          2,
          2,
          20,
          TimeUnit.SECONDS,
          new ArrayBlockingQueue<>(32),
          new ThreadPoolExecutor.DiscardOldestPolicy());
  final LruCache<String, Bitmap> cache =
      new LruCache<String, Bitmap>(12 * 1024 * 1024) {
        protected int sizeOf(String k, Bitmap v) {
          return v.getAllocationByteCount();
        }
      };
  JSONObject material;
  boolean animate, haptic, opaque, low, opening;
  String wall = "";
  int lastTab = -1;
  String lastScreen = "";

  int d(float x) {
    return Math.round(getResources().getDisplayMetrics().density * x);
  }

  static String read(InputStream input) throws IOException {
    try (InputStream in = input;
        ByteArrayOutputStream out = new ByteArrayOutputStream()) {
      byte[] buf = new byte[8192];
      int n;
      while ((n = in.read(buf)) != -1) out.write(buf, 0, n);
      return out.toString("UTF-8");
    }
  }

  float touchX, touchY;
  boolean startedAtTop;

  @Override
  public boolean dispatchTouchEvent(MotionEvent e) {
    if (e.getActionMasked() == MotionEvent.ACTION_DOWN) {
      touchX = e.getX();
      touchY = e.getY();
      startedAtTop = !list.canScrollVertically(-1) && touchY > list.getTop() + body.getPaddingTop();
    } else if (e.getActionMasked() == MotionEvent.ACTION_UP && lastTab >= 0) {
      float dx = e.getX() - touchX, dy = e.getY() - touchY;
      if (startedAtTop && dy > d(100) && Math.abs(dx) < d(40)) host.dispatch("sync");
      if (touchX < d(34) && dx > d(110) && Math.abs(dy) < d(40) && !host.history.isEmpty())
        host.dispatch("back");
    }
    return super.dispatchTouchEvent(e);
  }

  CloudView(Main c) {
    super(c);
    host = c;
    regular = Typeface.createFromAsset(c.getAssets(), "manrope520.ttf");
    bold = Typeface.createFromAsset(c.getAssets(), "manrope730.ttf");
    try {
      JSONObject icons = new JSONObject(read(c.getAssets().open("icons.json")));
      for (Iterator<String> it = icons.keys(); it.hasNext(); ) {
        String name = it.next();
        paths.put(name, PathParser.createPathFromPathData(icons.getString(name)));
      }
    } catch (Exception ignored) {
    }
    setBackgroundColor(0xff16191c);
    wallpaper = new ImageView(c);
    wallpaper.setScaleType(ImageView.ScaleType.CENTER_CROP);
    addView(wallpaper, new LayoutParams(MATCH_PARENT, MATCH_PARENT));
    View shade = new View(c);
    shade.setBackground(
        new GradientDrawable(
            GradientDrawable.Orientation.TOP_BOTTOM,
            new int[] {0x60101114, 0x8016191c, 0x57171a1c, 0xaa101317}));
    addView(shade);
    body = box(false);
    body.setPadding(d(15), 0, d(15), d(10));
    addView(body, new LayoutParams(MATCH_PARENT, MATCH_PARENT));
    list = new ListView(c);
    list.setDivider(null);
    list.setVerticalScrollBarEnabled(false);
    list.setClipToPadding(false);
    list.setSelector(new ColorDrawable(0));
    list.setPadding(0, d(5), 0, d(6));
    if (Build.VERSION.SDK_INT >= 35)
      setOnApplyWindowInsetsListener(
          (v, ins) -> {
            Insets i =
                ins.getInsets(WindowInsets.Type.systemBars() | WindowInsets.Type.displayCutout());
            body.setPadding(i.left + d(15), i.top, i.right + d(15), i.bottom + d(10));
            return ins;
          });
    images.allowCoreThreadTimeOut(true);
  }

  void background(String name) {
    if (name.equals(wall)) return;
    wall = name;
    wallpaper.setImageDrawable(null);
    setBackgroundColor(name.equals("Midnight") ? 0xff081426 : 0xff24272b);
    if (name.equals("Graphite") || name.equals("Midnight")) return;
    images.execute(
        () -> {
          try (InputStream in =
              name.equals("Custom")
                  ? host.openFileInput("wall-" + host.bridge.account)
                  : host.getAssets().open("dusk.webp")) {
            Bitmap b = BitmapFactory.decodeStream(in);
            post(
                () -> {
                  if (wall.equals(name)) wallpaper.setImageBitmap(b);
                });
          } catch (Exception ignored) {
          }
        });
  }

  LinearLayout box(boolean horizontal) {
    LinearLayout b = new LinearLayout(host);
    b.setOrientation(horizontal ? LinearLayout.HORIZONTAL : LinearLayout.VERTICAL);
    b.setGravity(horizontal ? Gravity.CENTER_VERTICAL : Gravity.CENTER_HORIZONTAL);
    return b;
  }

  LinearLayout.LayoutParams flex() {
    return new LinearLayout.LayoutParams(0, WRAP_CONTENT, 1);
  }

  TextView text(String t, int size, int color, boolean heavy) {
    TextView v = new TextView(host);
    v.setTypeface(heavy ? bold : regular);
    v.setTextSize(size);
    v.setTextColor(color);
    v.setIncludeFontPadding(false);
    v.setText(t);
    v.setLineSpacing(d(1), 1.06f);
    v.setGravity(Gravity.START | Gravity.CENTER_VERTICAL);
    return v;
  }

  void gap(LinearLayout p, int dp) {
    p.addView(
        new Space(host),
        p.getOrientation() == LinearLayout.HORIZONTAL ? d(dp) : 1,
        p.getOrientation() == LinearLayout.HORIZONTAL ? 1 : d(dp));
  }

  View icon(String name, int dp, int color) {
    View v =
        new View(host) {
          final Paint pen = new Paint(Paint.ANTI_ALIAS_FLAG);

          protected void onDraw(Canvas c) {
            Path p = paths.get(name);
            if (p == null) return;
            pen.setColor(color);
            pen.setStrokeWidth(1.85f);
            pen.setStyle(Paint.Style.STROKE);
            pen.setStrokeCap(Paint.Cap.ROUND);
            pen.setStrokeJoin(Paint.Join.ROUND);
            float z = Math.min(getWidth(), getHeight()) / 24f;
            c.save();
            c.translate((getWidth() - 24 * z) / 2, (getHeight() - 24 * z) / 2);
            c.scale(z, z);
            c.drawPath(p, pen);
            c.restore();
          }
        };
    v.setLayoutParams(new LinearLayout.LayoutParams(d(dp), d(dp)));
    return v;
  }

  void tap(View view, String cmd, String label) {
    if (cmd.isEmpty()) return;
    if (!label.isEmpty()) view.setContentDescription(label);
    view.setFocusable(true);
    view.setOnClickListener(
        v -> {
          if (haptic) v.performHapticFeedback(HapticFeedbackConstants.VIRTUAL_KEY);
          host.dispatch(cmd);
        });
    view.setOnTouchListener(
        (v, e) -> {
          if (animate) {
            boolean down = e.getAction() == 0;
            if (down || e.getAction() == 1 || e.getAction() == 3)
              v.animate()
                  .scaleX(down ? .974f : 1)
                  .scaleY(down ? .974f : 1)
                  .setDuration(material.optInt("pressMs"))
                  .start();
          }
          return false;
        });
  }

  class Glass extends Drawable {
    final Paint paint = new Paint(3);
    final int level;
    final float radius;
    Shader shader, edge, fallback;

    Glass(int l, int r) {
      level = l;
      radius = d(r);
    }

    protected void onBoundsChange(Rect b) {
      float h = Math.max(1, b.height()), w = Math.max(1, b.width());
      shader = null;
      if (level == 4)
        shader =
            new LinearGradient(
                0,
                0,
                w,
                h,
                new int[] {0xfffff8e8, 0xffebdfc9, 0xfffbf1e0},
                null,
                Shader.TileMode.CLAMP);
      else if (Build.VERSION.SDK_INT >= 33 && !opaque && !low) {
        try {
          RuntimeShader agsl = new RuntimeShader(material.getString("shader"));
          agsl.setFloatUniform("bounds", w, h);
          agsl.setFloatUniform(
              "strength", (float) material.optDouble(level == 3 ? "dockAlpha" : "paneAlpha", .76));
          shader = agsl;
        } catch (Exception ignored) {
        }
      }
      fallback =
          new LinearGradient(
              0,
              0,
              w,
              h,
              opaque ? 0xff45474b : 0xd05a5757,
              opaque ? 0xff2a2c30 : 0xbb292b30,
              Shader.TileMode.CLAMP);
      if (level == 4) fallback = shader;
      edge =
          new LinearGradient(
              0,
              0,
              w,
              h,
              new int[] {0x99ffffff, 0x27ffffff, 0x65fff5e7},
              null,
              Shader.TileMode.CLAMP);
    }

    public void draw(Canvas c) {
      RectF r = new RectF(getBounds());
      float sw = Math.max(1, d(1) * .76f);
      r.inset(sw, sw);
      paint.setShader(c.isHardwareAccelerated() && shader != null ? shader : fallback);
      paint.setStyle(Paint.Style.FILL);
      c.drawRoundRect(r, radius, radius, paint);
      paint.setShader(edge);
      paint.setStrokeWidth(sw);
      paint.setStyle(Paint.Style.STROKE);
      c.drawRoundRect(r, radius, radius, paint);
    }

    public void getOutline(Outline o) {
      o.setRoundRect(getBounds(), radius);
      o.setAlpha(.7f);
    }

    public int getOpacity() {
      return PixelFormat.TRANSLUCENT;
    }

    public void setAlpha(int a) {}

    public void setColorFilter(ColorFilter f) {}
  }

  void pane(View v, int level, int radius) {
    v.setBackground(new Glass(level, radius));
    v.setElevation(d(level == 3 ? 7 : 3));
  }

  View button(String icon, String label, String cmd, boolean filled) {
    FrameLayout b = new FrameLayout(host);
    if (filled) pane(b, 2, 28);
    b.addView(icon(icon, 22, WHITE), new LayoutParams(d(22), d(22), Gravity.CENTER));
    tap(b, cmd, label);
    b.setLayoutParams(new LinearLayout.LayoutParams(d(48), d(48)));
    return b;
  }

  View folder(int width, boolean chain) {
    View v =
        new View(host) {
          final Paint paint = new Paint(3);
          final Path back = PathParser.createPathFromPathData(material.optString("folderBack")),
              front = PathParser.createPathFromPathData(material.optString("folderFront"));
          final Shader mist =
              new LinearGradient(
                  15,
                  22,
                  45,
                  95,
                  new int[] {0xffe0f9ff, 0xff93b3bc, 0xc1546872, 0xf8a4b3ba},
                  null,
                  Shader.TileMode.CLAMP);
          final Path[] panes = {back, front};
          final Shader frost =
              new LinearGradient(
                  30,
                  29,
                  66,
                  105,
                  new int[] {0xfff2ffff, 0xfa9dbdc7, 0xda546970, 0xebadc3ca},
                  null,
                  Shader.TileMode.CLAMP);

          protected void onDraw(Canvas c) {
            c.save();
            c.scale(getWidth() / 120f, getHeight() / 100f);
            for (Path p : panes) {
              paint.setStyle(Paint.Style.FILL);
              paint.setShader(p == back ? mist : frost);
              c.drawPath(p, paint);
              paint.setShader(null);
              paint.setStyle(Paint.Style.STROKE);
              paint.setColor(0xdaedfeff);
              paint.setStrokeWidth(chain ? 1.2f : 2.5f);
              c.drawPath(p, paint);
            }
            if (chain && paths.containsKey("link")) {
              paint.setColor(WHITE);
              paint.setStrokeWidth(2.6f);
              paint.setStrokeCap(Paint.Cap.ROUND);
              c.translate(43, 41);
              c.scale(1.65f, 1.65f);
              c.drawPath(paths.get("link"), paint);
            }
            c.restore();
          }
        };
    v.setLayoutParams(new LinearLayout.LayoutParams(d(width), d(width * .84f)));
    return v;
  }

  View ring(JSONObject r) {
    LinearLayout frame = box(true);
    frame.setGravity(Gravity.CENTER);
    frame.setPadding(0, d(10), 0, d(12));
    float fraction = (float) r.optDouble("fraction", -1);
    View circle =
        new View(host) {
          final Paint pen = new Paint(3);
          final RectF rect = new RectF();

          protected void onDraw(Canvas c) {
            float cx = getWidth() * .5f, cy = getHeight() * .5f, z = Math.min(cx, cy) - d(13);
            float shown = fraction * getAlpha();
            rect.set(cx - z, cy - z, cx + z, cy + z);
            pen.setStyle(Paint.Style.STROKE);
            pen.setStrokeWidth(d(11));
            pen.setStrokeCap(Paint.Cap.ROUND);
            pen.setColor(0x657dabb4);
            c.drawCircle(cx, cy, z, pen);
            if (shown > 0) {
              for (int i = 4; i >= 0; i--) {
                pen.setStrokeWidth(d(10 + i * 5));
                pen.setColor(i == 0 ? ICE : 0x1471eeff);
                c.drawArc(rect, -90, 360 * shown, false, pen);
              }
            }
            pen.setColor(WHITE);
            pen.setTypeface(bold);
            pen.setStyle(Paint.Style.FILL);
            pen.setTextAlign(Paint.Align.CENTER);
            pen.setTextSize(z * .54f);
            c.drawText(
                fraction < 0 ? "—" : Math.round(shown * 100) + "%",
                cx,
                cy - (pen.ascent() + pen.descent()) / 2,
                pen);
          }
        };
    circle.setContentDescription(
        fraction < 0 ? "Usage unavailable" : Math.round(fraction * 100) + " percent used");
    frame.addView(circle, new LinearLayout.LayoutParams(0, d(176), 1.2f));
    if (animate && opening) {
      ValueAnimator a = ValueAnimator.ofFloat(.05f, 1);
      a.setDuration(material.optInt("ringMs"));
      a.addUpdateListener(
          t -> {
            circle.setAlpha((float) t.getAnimatedValue());
            circle.invalidate();
          });
      a.start();
    }
    gap(frame, 10);
    View sep = new View(host);
    sep.setBackgroundColor(0x66ffffff);
    frame.addView(sep, d(1), d(82));
    gap(frame, 17);
    LinearLayout stats = box(false);
    stats.setGravity(Gravity.START);
    stats.addView(text("Google storage", 13, MUTED, false));
    gap(stats, 4);
    stats.addView(text(r.optString("title"), 23, WHITE, true));
    stats.addView(text(r.optString("sub"), 15, WHITE, false));
    frame.addView(stats, flex());
    tap(frame, r.optString("cmd"), "");
    return frame;
  }

  ImageView thumb(String uri, int radius) {
    ImageView im = new ImageView(host);
    im.setScaleType(ImageView.ScaleType.CENTER_CROP);
    im.setBackgroundColor(0x65404951);
    im.setOutlineProvider(
        new ViewOutlineProvider() {
          public void getOutline(View v, Outline o) {
            o.setRoundRect(0, 0, v.getWidth(), v.getHeight(), d(radius));
          }
        });
    im.setClipToOutline(true);
    im.setImageResource(R.drawable.document);
    im.setScaleType(ImageView.ScaleType.CENTER_INSIDE);
    Bitmap hit = cache.get(uri);
    if (hit != null) {
      im.setImageBitmap(hit);
      im.setScaleType(ImageView.ScaleType.CENTER_CROP);
    } else if (!uri.isEmpty())
      images.execute(
          () -> {
            try {
              int px = low ? 190 : 400;
              Bitmap bitmap =
                  host.getContentResolver()
                      .loadThumbnail(android.net.Uri.parse(uri), new Size(px, px), null);
              if (bitmap != null) {
                cache.put(uri, bitmap);
                im.post(
                    () -> {
                      im.setScaleType(ImageView.ScaleType.CENTER_CROP);
                      im.setImageBitmap(bitmap);
                    });
              }
            } catch (Exception ignored) {
            }
          });
    return im;
  }

  View tile(JSONObject r, boolean grid) {
    String kind = r.optString("kind"),
        title = r.optString("title"),
        sub = r.optString("sub"),
        ic = r.optString("icon"),
        cmd = r.optString("cmd");
    LinearLayout b = box(true);
    boolean primary = kind.equals("primary"), small = kind.equals("small");
    if (kind.equals("ring")) return ring(r);
    if (kind.equals("pair") || kind.equals("grid")) {
      boolean gallery = kind.equals("grid");
      JSONArray a = r.optJSONArray("files");
      b.addView(tile(gallery ? a.optJSONObject(0) : r.optJSONObject("a"), gallery), flex());
      gap(b, 8);
      b.addView(
          gallery && a.length() == 1
              ? new Space(host)
              : tile(gallery ? a.optJSONObject(1) : r.optJSONObject("b"), gallery),
          flex());
      return b;
    }
    if (kind.equals("section") || kind.equals("note")) {
      boolean header = kind.equals("section");
      TextView v = text(title, header ? 18 : 14, header ? WHITE : MUTED, header);
      v.setPadding(d(7), d(header ? 12 : 3), d(7), d(5));
      v.setLineSpacing(0, 1.22f);
      return v;
    }
    if (kind.equals("hero") || kind.equals("link") || kind.equals("intro")) {
      boolean hero = kind.equals("hero"), intro = kind.equals("intro");
      b = box(false);
      b.setGravity(Gravity.CENTER);
      b.setPadding(d(14), d(hero ? 70 : intro ? 24 : 14), d(14), d(hero ? 42 : 22));
      if (intro) pane(b, 2, 25);
      if (hero) b.addView(icon("cloud", 85, WHITE));
      else if (r.has("uri")) b.addView(thumb(r.optString("uri"), 20), d(160), d(152));
      else b.addView(folder(intro ? 62 : 174, !intro));
      gap(b, 13);
      TextView t = text(title, hero ? 33 : intro ? 21 : 24, WHITE, true);
      t.setGravity(Gravity.CENTER);
      b.addView(t);
      gap(b, 8);
      TextView detail = text(sub, hero ? 19 : 15, hero ? WHITE : MUTED, false);
      detail.setGravity(Gravity.CENTER);
      detail.setLineSpacing(0, 1.22f);
      b.addView(detail);
      tap(b, cmd, "");
      return b;
    }
    if (kind.equals("today")) {
      b = box(false);
      pane(b, 2, 24);
      b.setGravity(Gravity.START);
      b.setPadding(d(18), d(18), d(18), d(18));
      LinearLayout h = box(true);
      h.addView(icon(ic, 23, WHITE));
      gap(h, 10);
      h.addView(text(title, 19, WHITE, true), flex());
      h.addView(icon("chevron-right", 22, WHITE));
      b.addView(h, MATCH_PARENT, WRAP_CONTENT);
      gap(b, 9);
      b.addView(text(r.optString("metric"), 24, WHITE, true));
      gap(b, 4);
      b.addView(text(sub, 14, MUTED, false));
      JSONArray arr = r.optJSONArray("thumbs");
      if (arr != null && arr.length() > 0) {
        gap(b, 15);
        LinearLayout g = box(true);
        for (int i = 0; i < arr.length(); i++) {
          if (i > 0) gap(g, 7);
          g.addView(thumb(arr.optString(i), 13), new LinearLayout.LayoutParams(0, d(95), 1));
        }
        b.addView(g, MATCH_PARENT, WRAP_CONTENT);
      }
      tap(b, cmd, "");
      return b;
    }
    pane(b, primary ? 4 : 2, primary ? 32 : small ? 26 : 18);
    b.setMinimumHeight(d(primary ? 59 : small ? 50 : 62));
    b.setPadding(d(small ? 9 : 15), d(small ? 11 : 13), d(small ? 9 : 15), d(small ? 11 : 13));
    String remote = r.optString("remote");
    if (grid) {
      b.setOrientation(LinearLayout.VERTICAL);
      b.setPadding(d(5), d(5), d(5), d(10));
      b.addView(thumb(r.optString("uri"), 14), MATCH_PARENT, d(138));
      gap(b, 7);
      TextView name = text(title, 14, r.optBoolean("selected") ? ICE : WHITE, true);
      name.setSingleLine();
      name.setEllipsize(TextUtils.TruncateAt.MIDDLE);
      name.setPadding(d(6), 0, d(6), 0);
      b.addView(name);
    } else {
      boolean pill = primary || small;
      if (pill) b.setGravity(Gravity.CENTER);
      if (kind.equals("file")) {
        b.addView(thumb(r.optString("uri"), 10), d(47), d(49));
        gap(b, 12);
      } else if (!ic.isEmpty()) {
        b.addView(
            ic.equals("folder")
                ? folder(43, false)
                : icon(ic, small ? 19 : 24, primary ? INK : WHITE));
        gap(b, small ? 7 : 12);
      }
      LinearLayout labels = box(false);
      labels.setGravity(pill ? Gravity.CENTER : Gravity.START);
      TextView label =
          text(
              title,
              small ? 14 : primary ? 17 : 16,
              primary ? INK : r.optBoolean("selected") ? ICE : WHITE,
              true);
      if (pill) label.setGravity(Gravity.CENTER);
      label.setMaxLines(3);
      label.setEllipsize(TextUtils.TruncateAt.END);
      labels.addView(label);
      if (!sub.isEmpty()) {
        gap(labels, 4);
        labels.addView(text(sub, 13, MUTED, false));
      }
      if (r.has("progress")) {
        gap(labels, 6);
        ProgressBar bar = new ProgressBar(host, null, android.R.attr.progressBarStyleHorizontal);
        bar.setProgress((int) (100 * r.optDouble("progress")));
        labels.addView(bar, MATCH_PARENT, d(9));
      }
      if (pill) b.addView(labels, WRAP_CONTENT, WRAP_CONTENT);
      else b.addView(labels, flex());
      if (r.has("on")) {
        Switch sw = new Switch(host);
        sw.setChecked(r.optBoolean("on"));
        sw.setClickable(false);
        sw.setFocusable(false);
        sw.setImportantForAccessibility(IMPORTANT_FOR_ACCESSIBILITY_NO);
        b.addView(sw);
        b.setContentDescription(title + (sw.isChecked() ? ", on" : ", off"));
      } else if (r.has("extra"))
        b.addView(button("copy", "Copy link", r.optString("extra"), false));
      else if (!pill && !cmd.isEmpty()) b.addView(icon("chevron-right", 18, MUTED));
    }
    if (r.optBoolean("selected")) {
      b.setBackgroundColor(0xff12626c);
      b.setContentDescription(title + ", selected");
    }
    tap(b, cmd, "");
    if (r.has("selected") && !remote.isEmpty())
      b.setOnLongClickListener(
          v -> {
            host.dispatch("select:" + remote);
            return true;
          });
    return b;
  }

  void show(JSONObject model, String screen, boolean reset) {
    material = model.optJSONObject("material");
    if (material == null) return;
    int tab = model.optInt("tab", -1);
    opening = !lastScreen.equals(screen);
    String title = model.optString("title");
    animate = model.optInt("motion") > 0 && ValueAnimator.areAnimatorsEnabled();
    haptic = model.optBoolean("haptic");
    opaque = model.optBoolean("opaque");
    low = model.optBoolean("memory");
    cache.resize((low ? 4 : 12) * 1024 * 1024);
    background(model.optString("wall"));
    int first = list.getFirstVisiblePosition(),
        offset = list.getChildCount() == 0 ? 0 : list.getChildAt(0).getTop() - list.getPaddingTop();
    body.removeAllViews();
    boolean home = screen.equals("home") && tab == 0;
    if (!title.isEmpty()) {
      LinearLayout header = box(true);
      header.setPadding(d(3), d(home ? 24 : 10), d(2), d(7));
      if (model.optBoolean("back")) header.addView(button("arrow-left", "Go back", "back", true));
      else if (home) header.addView(icon("cloud", 39, WHITE));
      gap(header, 8);
      TextView wordmark = text(title, home ? 22 : 26, WHITE, true);
      wordmark.setMaxLines(2);
      wordmark.setEllipsize(TextUtils.TruncateAt.END);
      wordmark.setAccessibilityHeading(true);
      header.addView(wordmark, flex());
      if (home || (tab == 1 && !screen.equals("files")))
        header.addView(button("search", "Search files", "search", true));
      if (home) header.addView(button("user", "Account", "go:account", false));
      body.addView(header, MATCH_PARENT, WRAP_CONTENT);
    }
    JSONArray data = model.optJSONArray("rows");
    list.setAdapter(
        new BaseAdapter() {
          public int getCount() {
            return data.length();
          }

          public JSONObject getItem(int i) {
            return data.optJSONObject(i);
          }

          public long getItemId(int i) {
            return i;
          }

          public boolean isEnabled(int i) {
            return false;
          }

          public View getView(int pos, View convert, ViewGroup p) {
            FrameLayout v = new FrameLayout(host);
            v.setPadding(d(2), d(4), d(2), d(5));
            v.addView(tile(getItem(pos), false), MATCH_PARENT, WRAP_CONTENT);
            return v;
          }
        });
    body.addView(list, new LinearLayout.LayoutParams(MATCH_PARENT, 0, 1));
    if (!reset && !opening) list.setSelectionFromTop(first, offset);
    if (animate && opening) {
      list.setTranslationY(d(13));
      list.setAlpha(.35f);
      list.animate()
          .translationY(0)
          .alpha(1)
          .setDuration(model.optInt("motion"))
          .setInterpolator(new DecelerateInterpolator(2))
          .start();
    }
    if (tab >= 0) {
      LinearLayout dock = box(true);
      dock.setPadding(d(8), d(6), d(8), d(6));
      pane(dock, 3, 34);
      JSONArray tabs = material.optJSONArray("tabs");
      for (int i = 0; i < 4; i++) {
        JSONArray it = tabs.optJSONArray(i);
        FrameLayout slot = new FrameLayout(host);
        boolean active = tab == i;
        FrameLayout token = new FrameLayout(host);
        if (active) pane(token, 4, 26);
        token.addView(
            icon(it.optString(0), 24, active ? INK : WHITE),
            new LayoutParams(d(24), d(24), Gravity.CENTER));
        slot.addView(token, new LayoutParams(d(59), d(45), Gravity.CENTER));
        tap(slot, "tab:" + it.optString(2), it.optString(1));
        slot.setSelected(active);
        dock.addView(slot, new LinearLayout.LayoutParams(0, d(48), 1));
        if (animate && active && lastTab >= 0 && lastTab != tab) {
          token.setTranslationX((lastTab - tab) * (getWidth() - d(50)) / 4f);
          token
              .animate()
              .translationX(0)
              .setDuration(material.optInt("navMs"))
              .setInterpolator(new DecelerateInterpolator())
              .start();
        }
      }
      body.addView(dock, MATCH_PARENT, WRAP_CONTENT);
    }
    lastTab = tab;
    lastScreen = screen;
  }
}
