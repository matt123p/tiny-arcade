package net.tinycad.tinyarcade;

import android.app.Dialog;
import android.content.ActivityNotFoundException;
import android.content.Intent;
import android.net.Uri;
import android.os.Bundle;
import android.view.View;
import android.view.ViewGroup;
import android.webkit.WebResourceRequest;
import android.webkit.WebResourceResponse;
import android.webkit.WebSettings;
import android.webkit.WebView;
import android.webkit.WebViewClient;

import androidx.activity.ComponentActivity;
import androidx.activity.OnBackPressedCallback;
import androidx.core.graphics.Insets;
import androidx.core.view.ViewCompat;
import androidx.core.view.WindowCompat;
import androidx.core.view.WindowInsetsCompat;
import androidx.core.view.WindowInsetsControllerCompat;

import java.io.IOException;

public final class ArcadeActivity extends ComponentActivity {
    private static final String ROOT = "https://appassets.androidplatform.net/";
    private WebView game;

    @Override
    protected void onCreate(Bundle state) {
        super.onCreate(state);
        game = new WebView(this);
        game.setBackgroundColor(getColor(R.color.night));
        game.setKeepScreenOn(true);
        game.setOverScrollMode(View.OVER_SCROLL_NEVER);
        game.setWebViewClient(new LocalPages(null));
        WebSettings settings = game.getSettings();
        settings.setAllowFileAccess(false);
        settings.setAllowContentAccess(false);
        settings.setBlockNetworkLoads(true);
        settings.setJavaScriptEnabled(true);
        settings.setDomStorageEnabled(true);
        settings.setMediaPlaybackRequiresUserGesture(false);
        setContentView(game);
        // Leave space for a camera cutout or a desktop window's title bar.
        ViewCompat.setOnApplyWindowInsetsListener(findViewById(android.R.id.content), (view, insets) -> {
            Insets safe = insets.getInsets(WindowInsetsCompat.Type.displayCutout()
                | WindowInsetsCompat.Type.captionBar());
            view.setPadding(safe.left, safe.top, safe.right, safe.bottom);
            return insets;
        });
        getOnBackPressedDispatcher().addCallback(this, new OnBackPressedCallback(true) {
            @Override
            public void handleOnBackPressed() {
                // Back at the launcher backgrounds the task. Otherwise let the
                // game or its settings dialog handle the gesture first.
                game.evaluateJavascript(
                    "window.dispatchEvent(new Event('arcade-back', {cancelable:true}))",
                    unhandled -> {
                        if ("true".equals(unhandled)) moveTaskToBack(true);
                    });
            }
        });
        game.loadUrl(ROOT + "index.html");
    }

    @Override
    public void onWindowFocusChanged(boolean focused) {
        super.onWindowFocusChanged(focused);
        if (!focused) return;
        WindowInsetsControllerCompat bars = WindowCompat.getInsetsController(getWindow(), game);
        bars.setSystemBarsBehavior(WindowInsetsControllerCompat.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE);
        bars.hide(WindowInsetsCompat.Type.systemBars());
    }

    @Override
    protected void onPause() {
        game.evaluateJavascript("document.activeElement?.blur()", null);
        game.onPause();
        super.onPause();
    }

    @Override
    protected void onResume() {
        super.onResume();
        game.onResume();
        game.evaluateJavascript(
            "if (!document.querySelector('dialog[open]')) document.querySelector('canvas')?.focus()", null);
    }

    @Override
    protected void onDestroy() {
        ((ViewGroup) game.getParent()).removeView(game);
        game.destroy();
        super.onDestroy();
    }

    // Keep the game and its WebGL context alive while reading the offline policy.
    private void privacy() {
        Dialog dialog = new Dialog(this);
        WebView policy = new WebView(this);
        policy.setWebViewClient(new LocalPages(dialog));
        dialog.setContentView(policy);
        dialog.setOnDismissListener(ignored -> policy.destroy());
        dialog.show();
        policy.loadUrl(ROOT + "privacy.html");
    }

    private final class LocalPages extends WebViewClient {
        private final Dialog policy;

        LocalPages(Dialog policy) {
            this.policy = policy;
        }

        @Override
        public boolean shouldOverrideUrlLoading(WebView view, WebResourceRequest request) {
            Uri uri = request.getUrl();
            if (uri.toString().equals(ROOT + "privacy.html") && policy == null) {
                privacy();
            } else if (uri.toString().equals(ROOT) && policy != null) {
                policy.dismiss();
            } else if ("https".equals(uri.getScheme()) &&
                    ("github.com".equals(uri.getHost()) || "docs.github.com".equals(uri.getHost()))) {
                try {
                    startActivity(new Intent(Intent.ACTION_VIEW, uri));
                } catch (ActivityNotFoundException ignored) {
                    // A browser is optional.
                }
            }
            return true;
        }

        @Override
        public WebResourceResponse shouldInterceptRequest(WebView view, WebResourceRequest request) {
            // Only packaged resources are served. A stable HTTPS origin gives
            // modules, streaming Wasm and localStorage normal browser semantics.
            String url = request.getUrl().toString();
            if (!url.startsWith(ROOT)) return null;
            String file = url.substring(ROOT.length());
            String type;
            switch (file) {
                case "index.html":
                case "privacy.html": type = "text/html"; break;
                case "tinyarcade.js":
                case "controls.js": type = "text/javascript"; break;
                case "controls.css": type = "text/css"; break;
                case "tinyarcade_bg.wasm": type = "application/wasm"; break;
                case "TinyArcade.ico": type = "image/x-icon"; break;
                case "DMSans.ttf": type = "font/ttf"; break;
                default: return null;
            }
            try {
                return new WebResourceResponse(type, type.startsWith("text/") ? "UTF-8" : null,
                    getAssets().open(file));
            } catch (IOException missing) {
                return null;
            }
        }
    }
}
