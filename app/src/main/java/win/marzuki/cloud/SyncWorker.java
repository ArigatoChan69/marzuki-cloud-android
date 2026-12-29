package win.marzuki.cloud;

import android.app.*;
import android.content.*;
import android.os.*;
import androidx.work.*;
import java.time.LocalDate;
import java.util.concurrent.TimeUnit;
import org.json.*;

public final class SyncWorker extends Worker {
  public SyncWorker(Context context, WorkerParameters params) {
    super(context, params);
  }

  static void kick(Context c, int after) {
    WorkManager.getInstance(c)
        .enqueueUniqueWork(
            "transfer",
            ExistingWorkPolicy.APPEND_OR_REPLACE,
            new OneTimeWorkRequest.Builder(SyncWorker.class)
                .setInitialDelay(after, TimeUnit.SECONDS)
                .setConstraints(
                    new Constraints.Builder().setRequiredNetworkType(NetworkType.CONNECTED).build())
                .setBackoffCriteria(BackoffPolicy.EXPONENTIAL, 30, TimeUnit.SECONDS)
                .build());
  }

  static void schedule(Context c, boolean on) {
    WorkManager wm = WorkManager.getInstance(c);
    if (on)
      wm.enqueueUniquePeriodicWork(
          "reconcile",
          ExistingPeriodicWorkPolicy.KEEP,
          new PeriodicWorkRequest.Builder(SyncWorker.class, 15, TimeUnit.MINUTES)
              .setInitialDelay(15, TimeUnit.MINUTES)
              .setConstraints(
                  new Constraints.Builder().setRequiredNetworkType(NetworkType.CONNECTED).build())
              .build());
    else wm.cancelUniqueWork("reconcile");
  }

  void notifyUser(int id, String text) {
    Context c = getApplicationContext();
    if (Build.VERSION.SDK_INT >= 33
        && c.checkSelfPermission("android.permission.POST_NOTIFICATIONS")
            != android.content.pm.PackageManager.PERMISSION_GRANTED) return;
    NotificationManager nm = c.getSystemService(NotificationManager.class);
    nm.createNotificationChannel(
        new NotificationChannel("sync", "Cloud uploads", NotificationManager.IMPORTANCE_LOW));
    PendingIntent pi =
        PendingIntent.getActivity(
            c,
            0,
            new Intent(c, Main.class).putExtra("activity", true),
            PendingIntent.FLAG_IMMUTABLE | PendingIntent.FLAG_UPDATE_CURRENT);
    Notification.Builder builder =
        new Notification.Builder(c, "sync")
            .setSmallIcon(R.drawable.status)
            .setContentTitle("Marzuki Cloud")
            .setContentText(text)
            .setContentIntent(pi)
            .setOnlyAlertOnce(true)
            .setAutoCancel(true);
    PendingIntent home =
        PendingIntent.getActivity(c, 1, new Intent(c, Main.class), PendingIntent.FLAG_IMMUTABLE);
    builder.addAction(
        new Notification.Action.Builder((android.graphics.drawable.Icon) null, "Dashboard", home)
            .build());
    if (id == 1 || id == 2 && !Bridge.AUTH.equals(text)) {
      String op = id == 1 ? "pauseAll" : "retry";
      Intent action =
          new Intent(c, UploadAction.class)
              .setAction(op)
              .putExtra("account", new Bridge(c).account);
      PendingIntent event =
          PendingIntent.getBroadcast(
              c, id, action, PendingIntent.FLAG_IMMUTABLE | PendingIntent.FLAG_UPDATE_CURRENT);
      builder.addAction(
          new Notification.Action.Builder(
                  (android.graphics.drawable.Icon) null,
                  id == 1 ? "Pause uploads" : "Retry failed",
                  event)
              .build());
    }
    nm.notify(id, builder.build());
  }

  @Override
  public Result doWork() {
    synchronized (Bridge.TRANSFER) {
      Bridge b = new Bridge(getApplicationContext());
      b.worker = this;
      if (b.account.isEmpty() || !b.current()) return Result.success();
      try {
        JSONObject config = b.run("sources");
        if (config.optBoolean("paused")) return Result.success();
        int found = 0;
        if (config.optBoolean("auto")) {
          JSONArray sources = config.getJSONArray("sources");
          for (int i = 0; i < sources.length() && b.current(); i++) {
            try {
              found += b.scan(sources.getJSONObject(i).getString("uri"), false).count;
            } catch (Exception denied) {
              if (config.optBoolean("failure") && b.current())
                notifyUser(3, "Check source folder permissions");
            }
          }
        }
        if (!b.current()) return Result.success();
        if (found > 0) kick(b.ctx, 7);
        if (config.optBoolean("summary") && java.time.LocalTime.now().getHour() >= 20) {
          long day = LocalDate.now().atStartOfDay(java.time.ZoneId.systemDefault()).toEpochSecond();
          JSONObject summary = b.run("summary", Bridge.j("start", day));
          if (summary.has("text")) notifyUser(5, summary.getString("text"));
        }
        if (config.optInt("pending") == 0 && found == 0) return Result.success();
        b.ctx.sendBroadcast(
            new Intent(b.ctx.getPackageName() + ".SYNC").setPackage(b.ctx.getPackageName()));
        JSONObject result = b.authorized("sync", Bridge.j());
        if (!b.current()) return Result.success();
        if (result.has("error")) {
          if (Bridge.AUTH.equals(result.optString("error"))) {
            if (config.optBoolean("reconnect")) notifyUser(2, Bridge.AUTH);
            return Result.success();
          }
          return getRunAttemptCount() < 6 ? Result.retry() : Result.failure();
        }
        int done = result.optInt("uploaded");
        if (done > 0 && config.optBoolean("complete"))
          notifyUser(1, done + (done == 1 ? " file uploaded" : " files uploaded"));
        if (result.optInt("failed") > 0 && config.optBoolean("failure"))
          notifyUser(2, "Open Activity to review interrupted uploads");
        if (result.optBoolean("warning") && config.optBoolean("warning"))
          notifyUser(4, "Google storage is almost full");
        if (result.optInt("pending") > 0 && found == 0) {
          if (done > 0) kick(b.ctx, 4);
          else if (getRunAttemptCount() < 5) return Result.retry();
        }
        return Result.success();
      } catch (Exception e) {
        if (getRunAttemptCount() < 4) return Result.retry();
        if (b.current())
          try {
            if (b.run("sources").optBoolean("failure"))
              notifyUser(2, "Check your internet connection and Google account");
          } catch (Exception ignored) {
          }
        return Result.failure();
      } finally {
        b.ctx.sendBroadcast(
            new Intent(b.ctx.getPackageName() + ".SYNC").setPackage(b.ctx.getPackageName()));
      }
    }
  }
}
