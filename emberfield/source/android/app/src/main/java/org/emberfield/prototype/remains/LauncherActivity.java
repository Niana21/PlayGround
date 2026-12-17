package org.emberfield.prototype.remains;
import android.app.Activity;
import android.os.Bundle;
import android.content.Intent;
/** Forwarding launcher retains update identity; only the side-view game exists. */
public final class LauncherActivity extends Activity {
    @Override public void onCreate(Bundle state) {
        super.onCreate(state);
        startActivity(new Intent(this, GameActivity.class));
        finish();
    }
}
