package net.tinycad.tinyarcade;

import android.app.Instrumentation;
import android.os.SystemClock;
import android.view.KeyEvent;
import android.view.MotionEvent;
import android.view.ViewGroup;
import android.webkit.WebView;

import androidx.test.core.app.ActivityScenario;
import androidx.test.platform.app.InstrumentationRegistry;

import org.json.JSONArray;
import org.junit.Test;

import java.util.concurrent.CompletableFuture;
import java.util.concurrent.TimeUnit;

import static org.junit.Assert.fail;

public class ArcadeTest {
    private final Instrumentation device = InstrumentationRegistry.getInstrumentation();

    private String evaluate(ActivityScenario<ArcadeActivity> app, String script) throws Exception {
        CompletableFuture<String> result = new CompletableFuture<>();
        app.onActivity(activity -> {
            ViewGroup content = activity.findViewById(android.R.id.content);
            WebView game = (WebView) content.getChildAt(0);
            game.evaluateJavascript(script, result::complete);
        });
        return result.get(10, TimeUnit.SECONDS);
    }

    private void await(ActivityScenario<ArcadeActivity> app, String condition) throws Exception {
        long deadline = SystemClock.uptimeMillis() + 30000;
        while (SystemClock.uptimeMillis() < deadline) {
            if ("true".equals(evaluate(app, condition))) return;
            SystemClock.sleep(100);
        }
        fail(condition + " timed out: " + evaluate(app,
            "document.querySelector('#status')?.textContent || document.querySelector('canvas')?.dataset.controls"));
    }

    // Tap the real WebView, accounting for the canvas margins in both orientations.
    private void tapTile(ActivityScenario<ArcadeActivity> app, int tile) throws Exception {
        JSONArray rect = new JSONArray(evaluate(app,
            "(() => { const r = document.querySelector('canvas').getBoundingClientRect();" +
            "return [r.x, r.y, r.width, r.height, devicePixelRatio]; })()"));
        int[] origin = new int[2];
        app.onActivity(activity -> {
            ViewGroup content = activity.findViewById(android.R.id.content);
            content.getChildAt(0).getLocationOnScreen(origin);
        });
        double x = rect.getDouble(0) + (tile % 8 + 0.5) * rect.getDouble(2) / 8;
        double y = rect.getDouble(1) + (tile < 8 ? 0.33 : 0.64) * rect.getDouble(3);
        long start = SystemClock.uptimeMillis();
        for (int action : new int[]{MotionEvent.ACTION_DOWN, MotionEvent.ACTION_UP}) {
            MotionEvent event = MotionEvent.obtain(start, SystemClock.uptimeMillis(), action,
                origin[0] + (float) (x * rect.getDouble(4)), origin[1] + (float) (y * rect.getDouble(4)), 0);
            device.sendPointerSync(event);
            event.recycle();
        }
    }

    @Test
    public void launchEveryGame() throws Exception {
        String[] layouts = {
            "cards", "shooter", "climb", "crossing", "volt", "prism", "flight", "flight",
            "coil", "reef", "golf-menu", "tables", "garage", "siege", "marble", "flux"
        };
        String mode = "document.querySelector('canvas')?.dataset.controls";
        for (int i = 0; i < layouts.length; i++) {
            try (var app = ActivityScenario.launch(ArcadeActivity.class)) {
                await(app, mode + " === 'launcher' && !document.querySelector('#status')");
                tapTile(app, i);
                await(app, mode + "?.startsWith('" + layouts[i] + "')");
                if (layouts[i].equals("tables")) {
                    // Wait for the incoming scene to finish fading in.
                    SystemClock.sleep(1200);
                    evaluate(app, "document.querySelector('[data-action=main]').click()");
                    await(app, mode + " === 'pinball'");
                    device.sendKeyDownUpSync(KeyEvent.KEYCODE_BACK);
                    await(app, mode + " === 'paused'");
                }
            }
        }
    }
}
