package com.globa.app;

import android.app.Activity;
import android.content.Intent;
import android.graphics.Color;
import android.net.Uri;
import android.os.Bundle;
import android.speech.tts.TextToSpeech;
import android.webkit.JavascriptInterface;
import android.webkit.WebResourceRequest;
import android.webkit.WebSettings;
import android.webkit.WebView;
import android.webkit.WebViewClient;
import java.util.Locale;

public class MainActivity extends Activity {
    private WebView web;
    private TextToSpeech voice;

    @Override
    protected void onCreate(Bundle state) {
        super.onCreate(state);
        int navy = Color.parseColor("#171a3d");
        getWindow().setStatusBarColor(navy);
        getWindow().setNavigationBarColor(navy);
        voice = new TextToSpeech(this, status -> {});
        web = new WebView(this);
        web.setBackgroundColor(navy);
        WebSettings settings = web.getSettings();
        settings.setJavaScriptEnabled(true);
        settings.setDomStorageEnabled(true);
        settings.setMediaPlaybackRequiresUserGesture(false);
        web.addJavascriptInterface(new Bridge(), "GlobaAndroid");
        // Nothing but the app's own page is ever shown inside the app.
        web.setWebViewClient(new WebViewClient() {
            @Override
            public boolean shouldOverrideUrlLoading(WebView view, WebResourceRequest request) {
                return true;
            }
        });
        web.loadUrl("file:///android_asset/index.html");
        setContentView(web);
    }

    /** The back gesture goes back inside the app first, and leaves it from the top screen. */
    @Override
    public void onBackPressed() {
        web.evaluateJavascript("(function(){var b=document.getElementById('back');if(b){b.click();return true}return false})()",
                handled -> { if (!"true".equals(handled)) finish(); });
    }

    @Override
    protected void onDestroy() {
        voice.shutdown();
        super.onDestroy();
    }

    private class Bridge {
        @JavascriptInterface
        public void speak(String text, String lang, float rate) {
            voice.setLanguage(Locale.forLanguageTag(lang));
            voice.setSpeechRate(rate);
            voice.speak(text, TextToSpeech.QUEUE_FLUSH, null, "globa");
        }

        @JavascriptInterface
        public void stop() {
            voice.stop();
        }

        @JavascriptInterface
        public void open(String url) {
            if (url.startsWith("https://github.com/telliogluu3734-art/Globa/releases/download/")) {
                startActivity(new Intent(Intent.ACTION_VIEW, Uri.parse(url)));
            }
        }

        @JavascriptInterface
        public String version() {
            return BuildVersion.name(MainActivity.this);
        }

        @JavascriptInterface
        public void setBarColor(String hex) {
            runOnUiThread(() -> {
                try {
                    int c = Color.parseColor(hex);
                    getWindow().setStatusBarColor(c);
                    getWindow().setNavigationBarColor(c);
                    web.setBackgroundColor(c);
                } catch (Exception ignored) {}
            });
        }
    }
}
