package com.economiafamiliar.app;

import android.util.Log;
import com.getcapacitor.JSObject;
import com.getcapacitor.Plugin;
import com.getcapacitor.PluginCall;
import com.getcapacitor.PluginMethod;
import com.getcapacitor.annotation.CapacitorPlugin;

import java.io.ByteArrayOutputStream;
import java.io.InputStream;
import java.net.CookieHandler;
import java.net.CookiePolicy;
import java.net.HttpURLConnection;
import java.net.URI;
import java.net.URL;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.List;

@CapacitorPlugin(name = "NativeApi")
public class NativeApiPlugin extends Plugin {
    private static final java.net.CookieManager COOKIES = new java.net.CookieManager(null, CookiePolicy.ACCEPT_ALL);

    static {
        CookieHandler.setDefault(COOKIES);
    }

    @PluginMethod
    public void request(PluginCall call) {
        String url = call.getString("url");
        if (url == null || !(url.startsWith("http://") || url.startsWith("https://"))) {
            call.reject("URL de API no válida");
            return;
        }
        String method = call.getString("method", "GET");
        String body = call.getString("body");
        JSObject headers = call.getObject("headers", new JSObject());
        new Thread(() -> {
            HttpURLConnection connection = null;
            try {
                URI requestUri = new URI(url);
                connection = (HttpURLConnection) new URL(url).openConnection();
                connection.setRequestMethod(method);
                connection.setConnectTimeout(15000);
                connection.setReadTimeout(30000);
                java.util.Iterator<String> keys = headers.keys();
                boolean hasCsrf = false;
                while (keys.hasNext()) {
                    String key = keys.next();
                    connection.setRequestProperty(key, headers.getString(key));
                    if (key.equalsIgnoreCase("X-CSRF-TOKEN")) hasCsrf = true;
                }
                List<String> cookiePairs = new ArrayList<>();
                List<String> cookieNames = new ArrayList<>();
                for (java.net.HttpCookie cookie : COOKIES.getCookieStore().get(requestUri)) {
                    cookiePairs.add(cookie.getName() + "=" + cookie.getValue());
                    cookieNames.add(cookie.getName() + "@" + cookie.getPath());
                }
                if (!cookiePairs.isEmpty()) connection.setRequestProperty("Cookie", String.join("; ", cookiePairs));
                Log.i("NativeApi", method + " " + new URL(url).getPath() + " starting, csrf=" + hasCsrf
                    + ", cookies=" + cookieNames);
                if (body != null && !method.equals("GET") && !method.equals("HEAD")) {
                    connection.setDoOutput(true);
                    connection.getOutputStream().write(body.getBytes(StandardCharsets.UTF_8));
                }
                int status = connection.getResponseCode();
                COOKIES.put(requestUri, connection.getHeaderFields());
                Log.i("NativeApi", method + " " + new URL(url).getPath() + " -> " + status
                    + ", cookieCount=" + COOKIES.getCookieStore().get(requestUri).size());
                InputStream stream = status >= 400 ? connection.getErrorStream() : connection.getInputStream();
                ByteArrayOutputStream output = new ByteArrayOutputStream();
                if (stream != null) {
                    byte[] buffer = new byte[8192];
                    int count;
                    while ((count = stream.read(buffer)) != -1) output.write(buffer, 0, count);
                    stream.close();
                }
                JSObject result = new JSObject();
                result.put("status", status);
                result.put("body", output.toString(StandardCharsets.UTF_8.name()));
                call.resolve(result);
            } catch (Exception error) {
                Log.e("NativeApi", "Request failed", error);
                call.reject("No se pudo conectar con el servidor", error);
            } finally {
                if (connection != null) connection.disconnect();
            }
        }).start();
    }
}
