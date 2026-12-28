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

    // Use real touch events, accounting for the canvas margins in both orientations.
    private void tap(ActivityScenario<ArcadeActivity> app, String selector, double u, double v) throws Exception {
        JSONArray rect = new JSONArray(evaluate(app,
            "(() => { const r = document.querySelector('" + selector + "').getBoundingClientRect();" +
            "return [r.x, r.y, r.width, r.height, devicePixelRatio]; })()"));
        int[] origin = new int[2];
        app.onActivity(activity -> {
            ViewGroup content = activity.findViewById(android.R.id.content);
            content.getChildAt(0).getLocationOnScreen(origin);
        });
        double x = rect.getDouble(0) + u * rect.getDouble(2);
        double y = rect.getDouble(1) + v * rect.getDouble(3);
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
                tap(app, "canvas", (i % 8 + 0.5) / 8, i < 8 ? 0.33 : 0.64);
                await(app, mode + "?.startsWith('" + layouts[i] + "')");
                String layout = layouts[i];
                // A fresh game or picker must never expose Escape as a Pause button.
                await(app, "document.querySelector('#back').offsetWidth === 0" +
                    " || document.querySelector('#back').textContent === 'Back'");
                SystemClock.sleep(1200); // Let the incoming scene finish fading in.
                if (layout.equals("prism")) {
                    await(app, "(() => {" +
                        "const slider = document.querySelector('#paddle').getBoundingClientRect();" +
                        "return slider.width >= innerWidth * 0.25 && slider.width <= innerWidth * 0.30" +
                        " && slider.right < innerWidth/2; })()");
                    String readout = "Number(document.querySelector('#paddle').getAttribute('aria-valuenow'))";
                    tap(app, "#paddle", 0.05, 0.5);
                    await(app, readout + " < 10");
                    tap(app, "#paddle", 0.95, 0.5);
                    await(app, readout + " > 90");
                    tap(app, "canvas", 0.18, 0.52);
                    SystemClock.sleep(500);
                    await(app, readout + " > 90");
                    // A court tap must leave the ball ready to serve.
                    await(app, "document.querySelector('#back').offsetWidth === 0");
                } else if (layout.equals("siege")) {
                    await(app, "(() => {" +
                        "const [l,r] = [...document.querySelectorAll('.tread')].map(t => t.getBoundingClientRect());" +
                        "const fire = document.querySelector('#actions [data-action=main]').getBoundingClientRect();" +
                        "return l.width > 0 && l.right < innerWidth/2 && r.left > innerWidth/2" +
                        " && fire.bottom < r.top && fire.left < r.right && fire.right > r.left; })()");
                } else if (layout.equals("flight")) {
                    await(app, "(() => {" +
                        "const box = selector => document.querySelector(selector).getBoundingClientRect();" +
                        "const stick = box('#stick'), knob = box('#stick span');" +
                        "const boost = box('[data-action=second]'), fire = box('[data-action=main]');" +
                        "return knob.width > 0 && stick.right < innerWidth/2" +
                        " && boost.left > innerWidth/2 && fire.left > innerWidth/2 && boost.bottom < fire.top" +
                        " && [...document.querySelectorAll('#actions button')].filter(b => b.offsetWidth > 0)" +
                        ".map(b => b.textContent).join() === 'Boost,Fire'; })()");
                    // Diagonal touches must turn and release without thrusting or braking.
                    evaluate(app, "window.turns = [];" +
                        "for (const type of ['keydown','keyup']) document.querySelector('canvas')" +
                        ".addEventListener(type, e => turns.push(type + e.code), true);");
                    tap(app, "#stick", 0.15, 0.24);
                    tap(app, "#stick", 0.85, 0.76);
                    await(app, "turns.join() === 'keydownArrowLeft,keyupArrowLeft,keydownArrowRight,keyupArrowRight'");
                }

                String paused = "paused";
                if (layout.equals("cards")) {
                    device.sendKeyDownUpSync(KeyEvent.KEYCODE_BACK);
                    paused = "board-paused";
                } else if (layout.equals("reef")) {
                    tap(app, "canvas", 0.5, 447.0 / 800);
                    tap(app, "canvas", 890.0 / 1200, 48.0 / 800);
                    paused = "board-paused";
                } else if (layout.equals("garage")) {
                    tap(app, "canvas", 940.0 / 1200, 602.0 / 800);
                    await(app, mode + " === 'driving'");
                    tap(app, "canvas", 1120.0 / 1200, 39.0 / 800);
                    paused = "resume";
                } else if (layout.equals("tables")) {
                    await(app, "document.querySelector('#pad').hidden");
                    tap(app, "canvas", 148.0 / 1200, 270.0 / 800);
                    await(app, mode + " === 'pinball'");
                    await(app, "(() => {" +
                        "const box = key => document.querySelector('[data-action=' + key + ']').getBoundingClientRect();" +
                        "const l = box('second'), r = box('third'), launch = box('main');" +
                        "return document.querySelector('#stick').offsetWidth === 0 && l.width > 0" +
                        " && l.right < innerWidth/2 && r.left > innerWidth/2" +
                        " && launch.bottom < r.top && launch.left < r.right && launch.right > r.left; })()");
                    tap(app, "#back", 0.5, 0.5);
                } else if (layout.equals("golf-menu")) {
                    await(app, "document.querySelector('#pad').hidden");
                    tap(app, "canvas", 0.5, 671.0 / 800);
                    await(app, mode + " === 'golf' && document.querySelector('#pad').hidden" +
                        " && document.querySelector('#putt-hint').getClientRects().length > 0");
                    tap(app, "canvas", 0.55, 0.5);
                    await(app, "!document.querySelector('canvas').hasAttribute('data-golf-hint')");
                    tap(app, "canvas", 963.0 / 1200, 48.0 / 800);
                } else {
                    if (layout.equals("prism")) {
                        tap(app, "[data-action=main]", 0.5, 0.5);
                    } else {
                        double startY = layout.equals("shooter") ? 505 : 462;
                        tap(app, "canvas", 0.5, startY / 800);
                    }
                    await(app, "document.querySelector('#back').offsetWidth > 0");
                    tap(app, "#back", 0.5, 0.5);
                }
                await(app, mode + " === '" + paused + "'");
                // Home preserves the paused game. The same top-left tap must
                // work on every screen, including Prism's narrower margin.
                tap(app, "canvas", 32.0 / 1200, 38.0 / 800);
                await(app, mode + " === 'launcher'");
                SystemClock.sleep(900);
                tap(app, "canvas", (i % 8 + 0.5) / 8, i < 8 ? 0.33 : 0.64);
                await(app, mode + " === '" + paused + "'");
                SystemClock.sleep(900);
                tap(app, "canvas", 720.0 / 1200, 669.0 / 800);
                await(app, mode + " === 'launcher'");
            }
        }
    }
}
