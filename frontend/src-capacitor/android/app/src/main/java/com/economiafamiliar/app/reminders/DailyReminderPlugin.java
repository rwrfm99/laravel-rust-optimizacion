package com.economiafamiliar.app.reminders;

import android.Manifest;
import android.content.Context;
import android.content.Intent;
import android.content.SharedPreferences;
import android.content.pm.PackageManager;
import android.net.Uri;
import android.os.Build;

import androidx.core.content.ContextCompat;

import com.getcapacitor.JSObject;
import com.getcapacitor.Plugin;
import com.getcapacitor.PluginCall;
import com.getcapacitor.PluginMethod;
import com.getcapacitor.annotation.CapacitorPlugin;
import com.getcapacitor.annotation.Permission;
import com.getcapacitor.annotation.PermissionCallback;

@CapacitorPlugin(name = "DailyReminder", permissions = {
    @Permission(strings = { Manifest.permission.POST_NOTIFICATIONS }, alias = "notifications")
})
public class DailyReminderPlugin extends Plugin {
    private static final String PREFS = "daily_expense_reminder";
    private static final String ENABLED = "enabled";
    private static final String PERMISSION_ALIAS = "notifications";

    @PluginMethod
    public void getStatus(PluginCall call) {
        JSObject result = new JSObject();
        result.put("enabled", preferences().getBoolean(ENABLED, false));
        result.put("permissionGranted", hasNotificationPermission());
        call.resolve(result);
    }

    @PluginMethod
    public void requestPermission(PluginCall call) {
        if (hasNotificationPermission()) {
            JSObject result = new JSObject();
            result.put("granted", true);
            call.resolve(result);
            return;
        }
        requestPermissionForAlias(PERMISSION_ALIAS, call, "permissionResponse");
    }

    @PermissionCallback
    private void permissionResponse(PluginCall call) {
        JSObject result = new JSObject();
        result.put("granted", hasNotificationPermission());
        call.resolve(result);
    }

    @PluginMethod
    public void setEnabled(PluginCall call) {
        boolean enabled = Boolean.TRUE.equals(call.getBoolean("enabled", false));
        if (enabled && !hasNotificationPermission()) {
            call.reject("Concede el permiso para mostrar recordatorios.");
            return;
        }
        preferences().edit().putBoolean(ENABLED, enabled).apply();
        if (enabled) DailyReminderReceiver.schedule(getContext());
        else DailyReminderReceiver.cancel(getContext());
        JSObject result = new JSObject();
        result.put("enabled", enabled);
        call.resolve(result);
    }

    @PluginMethod
    public void getLaunchRoute(PluginCall call) {
        String route = routeFromIntent(getActivity() == null ? null : getActivity().getIntent());
        JSObject result = new JSObject();
        if (route == null) result.put("route", org.json.JSONObject.NULL);
        else {
            result.put("route", route);
            getActivity().setIntent(new Intent(getActivity(), getActivity().getClass()));
        }
        call.resolve(result);
    }

    public void dispatchRoute(Intent intent) {
        String route = routeFromIntent(intent);
        if (route == null) return;
        notifyListeners("openRoute", new JSObject().put("route", route));
    }

    private String routeFromIntent(Intent intent) {
        Uri uri = intent == null ? null : intent.getData();
        if (uri == null || !"nomia".equals(uri.getScheme())) return null;
        return "movimientos".equals(uri.getHost()) ? "movimientos" : null;
    }

    private SharedPreferences preferences() {
        return getContext().getApplicationContext().getSharedPreferences(PREFS, Context.MODE_PRIVATE);
    }

    private boolean hasNotificationPermission() {
        return Build.VERSION.SDK_INT < 33 || ContextCompat.checkSelfPermission(getContext(), Manifest.permission.POST_NOTIFICATIONS) == PackageManager.PERMISSION_GRANTED;
    }
}
