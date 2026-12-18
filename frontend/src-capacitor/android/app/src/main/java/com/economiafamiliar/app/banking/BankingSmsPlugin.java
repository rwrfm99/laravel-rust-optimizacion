package com.economiafamiliar.app.banking;

import android.Manifest;
import android.content.Context;
import android.database.Cursor;
import android.provider.Telephony;

import androidx.work.WorkManager;

import com.getcapacitor.JSObject;
import com.getcapacitor.PermissionState;
import com.getcapacitor.Plugin;
import com.getcapacitor.PluginCall;
import com.getcapacitor.PluginMethod;
import com.getcapacitor.annotation.CapacitorPlugin;
import com.getcapacitor.annotation.Permission;
import com.getcapacitor.annotation.PermissionCallback;

import org.json.JSONObject;

import java.time.LocalDate;
import java.time.ZoneId;
import java.time.format.DateTimeParseException;
import java.util.Locale;

/**
 * Plugin local de sincronización bancaria PAGOxMOVIL. Expone estado y
 * consentimiento; nunca expone el buzón de SMS a JavaScript ni permite leer
 * mensajes de forma arbitraria.
 */
@CapacitorPlugin(name = "BankingSms", permissions = {
    @Permission(strings = { Manifest.permission.RECEIVE_SMS }, alias = "banking-receive-sms"),
    @Permission(strings = { Manifest.permission.READ_SMS }, alias = "banking-read-sms-history")
})
public class BankingSmsPlugin extends Plugin {

    private static final String RECEIVE_ALIAS = "banking-receive-sms";
    private static final String HISTORY_ALIAS = "banking-read-sms-history";
    private static final int MAX_HISTORY_LIMIT = 500;

    @PluginMethod
    public void getStatus(PluginCall call) {
        BankingSmsStorage storage = storage();
        BankingSmsStorage.Config config = storage.getConfig();
        JSObject data = new JSObject();
        data.put("available", true);
        data.put("configured", config != null);
        data.put("deviceId", config == null ? JSONObject.NULL : String.valueOf(config.deviceId));
        data.put("enabled", config != null && config.enabled);
        data.put("needsReauth", config != null && config.needsReauth);
        data.put("pendingCount", storage.pendingCount());
        data.put("failedCount", storage.failedCount());
        data.put("latestFailureReason", storage.latestFailureReason());
        data.put("lastSyncAt", config != null && config.lastSyncAt > 0 ? config.lastSyncAt : JSONObject.NULL);
        data.put("lastError", config == null || config.lastError == null ? JSONObject.NULL : config.lastError);
        data.put("receivePermission", getPermissionState(RECEIVE_ALIAS).toString());
        data.put("historyPermission", getPermissionState(HISTORY_ALIAS).toString());
        call.resolve(data);
    }

    @PluginMethod
    public void requestReceivePermission(PluginCall call) {
        requestPermissionForAlias(RECEIVE_ALIAS, call, "receivePermissionResponse");
    }

    @PermissionCallback
    private void receivePermissionResponse(PluginCall call) {
        permissionResponse(call, RECEIVE_ALIAS);
    }

    @PluginMethod
    public void requestHistoryPermission(PluginCall call) {
        requestPermissionForAlias(HISTORY_ALIAS, call, "historyPermissionResponse");
    }

    @PermissionCallback
    private void historyPermissionResponse(PluginCall call) {
        permissionResponse(call, HISTORY_ALIAS);
    }

    @PluginMethod
    public void configure(PluginCall call) {
        String apiBaseUrl = call.getString("apiBaseUrl");
        String token = call.getString("token");
        Integer deviceId = call.getInt("deviceId");
        if (isBlank(apiBaseUrl) || isBlank(token) || deviceId == null) {
            call.reject("Faltan datos de vinculación del dispositivo.");
            return;
        }
        try {
            storage().configure(apiBaseUrl, deviceId.longValue(), token);
        } catch (RuntimeException error) {
            call.reject("No se pudo guardar la configuración segura del dispositivo.");
            return;
        }
        JSObject data = new JSObject();
        data.put("ok", true);
        call.resolve(data);
    }

    @PluginMethod
    public void setEnabled(PluginCall call) {
        Boolean enabled = call.getBoolean("enabled", false);
        BankingSmsStorage storage = storage();
        if (storage.getConfig() == null) {
            call.reject("Vincula el dispositivo antes de activar la sincronización.");
            return;
        }
        if (Boolean.TRUE.equals(enabled) && getPermissionState(RECEIVE_ALIAS) != PermissionState.GRANTED) {
            call.reject("Concede el permiso de SMS nuevos antes de activar la lectura.");
            return;
        }
        storage.setEnabled(Boolean.TRUE.equals(enabled));
        if (Boolean.TRUE.equals(enabled)) {
            BankingSmsWorker.schedule(getContext());
        }
        JSObject data = new JSObject();
        data.put("ok", true);
        data.put("enabled", Boolean.TRUE.equals(enabled));
        call.resolve(data);
    }

    @PluginMethod
    public void importHistory(PluginCall call) {
        BankingSmsStorage storage = storage();
        if (storage.getConfig() == null) {
            call.reject("Vincula el dispositivo antes de importar el historial.");
            return;
        }
        if (getPermissionState(HISTORY_ALIAS) != PermissionState.GRANTED) {
            call.reject("La importación del historial necesita su propio permiso de lectura de SMS.");
            return;
        }
        Integer requested = call.getInt("limit");
        int limit = requested == null || requested <= 0 ? 200 : Math.min(requested, MAX_HISTORY_LIMIT);
        boolean onlyUnifiedBalances = Boolean.TRUE.equals(call.getBoolean("onlyUnifiedBalances", false));
        long fromMillis = dayStart(call.getString("from"));
        long toMillis = dayEnd(call.getString("to"));

        String[] projection = {
            Telephony.Sms.Inbox._ID,
            Telephony.Sms.Inbox.ADDRESS,
            Telephony.Sms.Inbox.BODY,
            Telephony.Sms.Inbox.DATE
        };
        StringBuilder selection = new StringBuilder("UPPER(TRIM(" + Telephony.Sms.Inbox.ADDRESS + ")) IN (?, ?)");
        String[] args = { BankingSmsParser.PROVIDER.toUpperCase(Locale.ROOT), BankingSmsParser.FINCIMEX_SENDER };
        if (fromMillis > 0) {
            selection.append(" AND ").append(Telephony.Sms.Inbox.DATE).append(" >= ?");
            args = withExtra(args, String.valueOf(fromMillis));
        }
        if (toMillis > 0) {
            selection.append(" AND ").append(Telephony.Sms.Inbox.DATE).append(" <= ?");
            args = withExtra(args, String.valueOf(toMillis));
        }

        int imported = 0;
        int skipped = 0;
        Cursor cursor = getContext().getContentResolver().query(
            Telephony.Sms.Inbox.CONTENT_URI,
            projection,
            selection.toString(),
            args,
            Telephony.Sms.Inbox.DATE + " DESC LIMIT " + limit
        );
        try {
            while (cursor != null && cursor.moveToNext()) {
                java.util.List<BankingSmsParser.ParsedEvent> events = BankingAccountBalances.parse(cursor.getString(2));
                if (events.isEmpty() && !onlyUnifiedBalances) {
                    BankingSmsParser.ParsedEvent event = BankingSmsParser.parse(cursor.getString(2));
                    if (event != null) events.add(event);
                }
                if (events.isEmpty()) {
                    skipped++;
                    continue;
                }
                for (int index = 0; index < events.size(); index++) {
                    String eventUuid = BankingSmsIdentity.eventId(cursor.getString(1), cursor.getString(2), cursor.getLong(3), index);
                    if (storage.enqueue(eventUuid, BankingSmsEventJson.build(events.get(index), "android_sms_history", cursor.getLong(3), eventUuid))) imported++;
                }
            }
        } finally {
            if (cursor != null) cursor.close();
        }
        BankingSmsWorker.schedule(getContext());
        JSObject data = new JSObject();
        data.put("imported", imported);
        data.put("skipped", skipped);
        data.put("pendingCount", storage.pendingCount());
        data.put("failedCount", storage.failedCount());
        call.resolve(data);
    }

    @PluginMethod
    public void syncNow(PluginCall call) {
        if (storage().getConfig() == null) {
            call.reject("Vincula el dispositivo antes de sincronizar.");
            return;
        }
        BankingSmsWorker.schedule(getContext());
        JSObject data = new JSObject();
        data.put("ok", true);
        call.resolve(data);
    }

    @PluginMethod
    public void disconnect(PluginCall call) {
        WorkManager.getInstance(getContext().getApplicationContext()).cancelUniqueWork(BankingSmsWorker.UNIQUE_NAME);
        storage().clearAll();
        JSObject data = new JSObject();
        data.put("ok", true);
        call.resolve(data);
    }

    @PluginMethod
    public void discardPendingHistory(PluginCall call) {
        WorkManager.getInstance(getContext().getApplicationContext()).cancelUniqueWork(BankingSmsWorker.UNIQUE_NAME);
        BankingSmsStorage storage = storage();
        int removed = storage.discardPendingHistory();
        if (storage.pendingCount() > 0) BankingSmsWorker.schedule(getContext());
        JSObject data = new JSObject();
        data.put("removed", removed);
        call.resolve(data);
    }

    private BankingSmsStorage storage() {
        return BankingSmsStorage.getInstance(getContext().getApplicationContext());
    }

    private void permissionResponse(PluginCall call, String alias) {
        PermissionState state = getPermissionState(alias);
        JSObject data = new JSObject();
        data.put("granted", state == PermissionState.GRANTED);
        data.put("permission", state.toString());
        call.resolve(data);
    }

    private static String[] withExtra(String[] args, String extra) {
        String[] result = new String[args.length + 1];
        System.arraycopy(args, 0, result, 0, args.length);
        result[args.length] = extra;
        return result;
    }

    private static long dayStart(String value) {
        LocalDate date = parseDate(value);
        return date == null ? 0 : date.atStartOfDay(ZoneId.systemDefault()).toInstant().toEpochMilli();
    }

    private static long dayEnd(String value) {
        LocalDate date = parseDate(value);
        return date == null ? 0 : date.plusDays(1).atStartOfDay(ZoneId.systemDefault()).toInstant().toEpochMilli() - 1;
    }

    private static LocalDate parseDate(String value) {
        if (isBlank(value)) return null;
        try {
            return LocalDate.parse(value.trim());
        } catch (DateTimeParseException error) {
            return null;
        }
    }

    private static boolean isBlank(String value) {
        return value == null || value.trim().isEmpty();
    }
}
