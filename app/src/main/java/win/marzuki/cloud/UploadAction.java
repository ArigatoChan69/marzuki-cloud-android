package win.marzuki.cloud;

import android.app.NotificationManager;
import android.content.*;

// Only explicit immutable PendingIntents created inside this app can reach this receiver.
public final class UploadAction extends BroadcastReceiver {
  public void onReceive(Context context, Intent intent) {
    String op = intent.getAction();
    if (!"retry".equals(op) && !"pauseAll".equals(op)) return;
    Bridge b = new Bridge(context);
    if (b.account.isEmpty() || !b.account.equals(intent.getStringExtra("account"))) return;
    PendingResult pending = goAsync();
    new Thread(
            () -> {
              try {
                if (!b.current()) return;
                if (b.run(op).has("error")) return;
                if (op.equals("retry")) SyncWorker.kick(b.ctx, 0);
                b.ctx
                    .getSystemService(NotificationManager.class)
                    .cancel(op.equals("retry") ? 2 : 1);
                b.ctx.sendBroadcast(
                    new Intent(b.ctx.getPackageName() + ".SYNC")
                        .setPackage(b.ctx.getPackageName()));
              } catch (Exception ignored) {
              } finally {
                pending.finish();
              }
            },
            "upload-action")
        .start();
  }
}
