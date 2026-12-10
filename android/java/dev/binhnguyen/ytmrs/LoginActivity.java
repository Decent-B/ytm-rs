package dev.binhnguyen.ytmrs;

import android.app.Activity;
import android.os.Bundle;
import android.view.WindowInsets;
import android.widget.FrameLayout;
import android.webkit.CookieManager;
import android.webkit.WebSettings;
import android.webkit.WebView;
import android.webkit.WebViewClient;

/**
 * "Sign in with Google" (and Spotify, for the transfer) on Android: the service's normal
 * sign-in page in a WebView, until the flow lands on the app's site; then the session
 * cookies (HttpOnly ones included) go back to the app, as src/login.rs does on desktop.
 */
public class LoginActivity extends Activity {
    private long id;
    private String home, cookieName;
    private boolean whole, done;
    private WebView web;

    @Override
    protected void onCreate(Bundle state) {
        super.onCreate(state);
        id = getIntent().getLongExtra("id", 0);
        home = getIntent().getStringExtra("home");
        cookieName = getIntent().getStringExtra("cookie");
        whole = getIntent().getBooleanExtra("whole", true);
        setTitle(getIntent().getStringExtra("title"));

        CookieManager cookies = CookieManager.getInstance();
        // Each sign-in starts fresh, as the desktop's deleted profile folder does.
        cookies.removeAllCookies(null);
        web = new WebView(this);
        cookies.setAcceptThirdPartyCookies(web, true);
        WebSettings s = web.getSettings();
        s.setJavaScriptEnabled(true);
        s.setDomStorageEnabled(true);
        // Google refuses sign-in in a page that says it's a WebView ("; wv", "Version/4.0").
        s.setUserAgentString(s.getUserAgentString().replace("; wv", "").replaceAll("Version/\\S+ ", ""));
        web.setWebViewClient(new WebViewClient() {
            @Override
            public void onPageFinished(WebView view, String url) {
                if (url != null && url.startsWith(home)) check();
            }
        });
        // Android 15 draws apps edge to edge: keep the page clear of the system bars and keyboard.
        FrameLayout root = new FrameLayout(this);
        root.addView(web);
        root.setOnApplyWindowInsetsListener((v, insets) -> {
            android.graphics.Insets bars = insets.getInsets(WindowInsets.Type.systemBars() | WindowInsets.Type.ime());
            v.setPadding(bars.left, bars.top, bars.right, bars.bottom);
            return WindowInsets.CONSUMED;
        });
        setContentView(root);
        web.loadUrl(getIntent().getStringExtra("start"));
    }

    private void check() {
        String header = CookieManager.getInstance().getCookie(home);
        if (header == null) return;
        String session = null;
        for (String part : header.split(";\\s*")) {
            if (part.startsWith(cookieName + "=")) session = part.substring(cookieName.length() + 1);
        }
        if (session == null) return;
        finishWith(whole ? header : session, null);
    }

    private void finishWith(String cookie, String error) {
        if (done) return;
        done = true;
        CookieManager.getInstance().removeAllCookies(null);
        Bridge.loginDone(id, cookie, error);
        finish();
    }

    @Override
    public void onBackPressed() {
        if (web.canGoBack()) web.goBack();
        else super.onBackPressed();
    }

    @Override
    protected void onDestroy() {
        finishWith(null, null);
        web.destroy();
        super.onDestroy();
    }
}
