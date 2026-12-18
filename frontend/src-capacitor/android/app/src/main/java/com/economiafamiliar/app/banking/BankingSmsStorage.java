package com.economiafamiliar.app.banking;

import android.content.ContentValues;
import android.content.Context;
import android.database.Cursor;
import android.database.sqlite.SQLiteDatabase;
import android.database.sqlite.SQLiteOpenHelper;

import java.security.GeneralSecurityException;
import java.util.ArrayList;
import java.util.List;

/**
 * Cola local cifrada de eventos pendientes y configuración del dispositivo
 * vinculado. Solo se persisten eventos normalizados (nunca el texto crudo del
 * SMS); los payloads y el token se cifran con AES-GCM y clave del Keystore.
 */
public final class BankingSmsStorage {

    public static final class Config {
        public final String apiBaseUrl;
        public final long deviceId;
        public final String token;
        public final boolean enabled;
        public final boolean needsReauth;
        public final long lastSyncAt;
        public final String lastError;

        Config(String apiBaseUrl, long deviceId, String token, boolean enabled, boolean needsReauth, long lastSyncAt, String lastError) {
            this.apiBaseUrl = apiBaseUrl;
            this.deviceId = deviceId;
            this.token = token;
            this.enabled = enabled;
            this.needsReauth = needsReauth;
            this.lastSyncAt = lastSyncAt;
            this.lastError = lastError;
        }
    }

    public static final class PendingEvent {
        public final long id;
        public final String payload;

        PendingEvent(long id, String payload) {
            this.id = id;
            this.payload = payload;
        }
    }

    private static BankingSmsStorage instance;

    private final Helper helper;

    private static final class Helper extends SQLiteOpenHelper {
        Helper(Context context) {
            super(context.getApplicationContext(), "banking_sms.db", null, 1);
        }

        @Override
        public void onCreate(SQLiteDatabase database) {
            database.execSQL(
                "CREATE TABLE device_config (" +
                "id INTEGER PRIMARY KEY CHECK (id = 1), " +
                "api_base_url TEXT NOT NULL, " +
                "device_id INTEGER NOT NULL, " +
                "token_enc TEXT NOT NULL, " +
                "enabled INTEGER NOT NULL DEFAULT 0, " +
                "needs_reauth INTEGER NOT NULL DEFAULT 0, " +
                "last_sync_at INTEGER NOT NULL DEFAULT 0, " +
                "last_error TEXT)"
            );
            database.execSQL(
                "CREATE TABLE pending_events (" +
                "id INTEGER PRIMARY KEY AUTOINCREMENT, " +
                "event_uuid TEXT NOT NULL UNIQUE, " +
                "payload_enc TEXT NOT NULL, " +
                "status TEXT NOT NULL DEFAULT 'pending', " +
                "attempts INTEGER NOT NULL DEFAULT 0, " +
                "last_error TEXT, " +
                "created_at INTEGER NOT NULL)"
            );
            database.execSQL("CREATE INDEX pending_events_status ON pending_events (status, id)");
        }

        @Override
        public void onUpgrade(SQLiteDatabase database, int oldVersion, int newVersion) {
            // La cola es transitoria: ante un cambio de esquema se descartan los pendientes.
            database.execSQL("DROP TABLE IF EXISTS pending_events");
            database.execSQL("DROP TABLE IF EXISTS device_config");
            onCreate(database);
        }
    }

    public static synchronized BankingSmsStorage getInstance(Context context) {
        if (instance == null) {
            instance = new BankingSmsStorage(context);
        }
        return instance;
    }

    private BankingSmsStorage(Context context) {
        helper = new Helper(context);
    }

    public void configure(String apiBaseUrl, long deviceId, String token) {
        try {
            ContentValues values = new ContentValues();
            values.put("api_base_url", apiBaseUrl);
            values.put("device_id", deviceId);
            values.put("token_enc", BankingSmsCrypto.encrypt(token));
            values.put("enabled", 0);
            values.put("needs_reauth", 0);
            values.put("last_sync_at", 0);
            values.putNull("last_error");
            SQLiteDatabase database = helper.getWritableDatabase();
            database.beginTransaction();
            try {
                database.delete("device_config", null, null);
                database.delete("pending_events", null, null);
                values.put("id", 1);
                database.insertWithOnConflict("device_config", null, values, SQLiteDatabase.CONFLICT_REPLACE);
                database.setTransactionSuccessful();
            } finally {
                database.endTransaction();
            }
        } catch (GeneralSecurityException error) {
            throw new IllegalStateException("No se pudo cifrar la configuración del dispositivo", error);
        }
    }

    public Config getConfig() {
        Cursor cursor = helper.getReadableDatabase().query(
            "device_config",
            new String[] { "api_base_url", "device_id", "token_enc", "enabled", "needs_reauth", "last_sync_at", "last_error" },
            "id = 1", null, null, null, null
        );
        try {
            if (!cursor.moveToFirst()) return null;
            String apiBaseUrl = cursor.getString(0);
            long deviceId = cursor.getLong(1);
            boolean enabled = cursor.getInt(3) == 1;
            boolean needsReauth = cursor.getInt(4) == 1;
            long lastSyncAt = cursor.getLong(5);
            String lastError = cursor.isNull(6) ? null : cursor.getString(6);
            String token;
            try {
                token = BankingSmsCrypto.decrypt(cursor.getString(2));
            } catch (GeneralSecurityException error) {
                return null;
            }
            return new Config(apiBaseUrl, deviceId, token, enabled, needsReauth, lastSyncAt, lastError);
        } finally {
            cursor.close();
        }
    }

    public boolean isCaptureEnabled() {
        Config config = getConfig();
        return config != null && config.enabled && !config.needsReauth;
    }

    public void setEnabled(boolean enabled) {
        ContentValues values = new ContentValues();
        values.put("enabled", enabled ? 1 : 0);
        if (enabled) values.put("needs_reauth", 0);
        helper.getWritableDatabase().update("device_config", values, "id = 1", null);
    }

    public void setNeedsReauth(boolean needsReauth) {
        ContentValues values = new ContentValues();
        values.put("needs_reauth", needsReauth ? 1 : 0);
        helper.getWritableDatabase().update("device_config", values, "id = 1", null);
    }

    public void setLastError(String lastError) {
        ContentValues values = new ContentValues();
        if (lastError == null) values.putNull("last_error");
        else values.put("last_error", lastError);
        helper.getWritableDatabase().update("device_config", values, "id = 1", null);
    }

    public void setLastSync(long timestamp) {
        ContentValues values = new ContentValues();
        values.put("last_sync_at", timestamp);
        helper.getWritableDatabase().update("device_config", values, "id = 1", null);
    }

    /** Encola un evento normalizado ya serializado; devuelve false si el UUID ya existía. */
    public boolean enqueue(String eventUuid, String payloadJson) {
        try {
            ContentValues values = new ContentValues();
            values.put("event_uuid", eventUuid);
            values.put("payload_enc", BankingSmsCrypto.encrypt(payloadJson));
            values.put("status", "pending");
            values.put("created_at", System.currentTimeMillis());
            long inserted = helper.getWritableDatabase().insertWithOnConflict(
                "pending_events", null, values, SQLiteDatabase.CONFLICT_IGNORE
            );
            return inserted != -1;
        } catch (GeneralSecurityException error) {
            throw new IllegalStateException("No se pudo cifrar el evento", error);
        }
    }

    public List<PendingEvent> pendingEvents(int limit) {
        List<PendingEvent> events = new ArrayList<>();
        Cursor cursor = helper.getReadableDatabase().query(
            "pending_events",
            new String[] { "id", "payload_enc" },
            "status = 'pending'", null, null, null, "id ASC", String.valueOf(limit)
        );
        try {
            while (cursor.moveToNext()) {
                try {
                    events.add(new PendingEvent(cursor.getLong(0), BankingSmsCrypto.decrypt(cursor.getString(1))));
                } catch (GeneralSecurityException error) {
                    // Un payload ilegible no puede reintentarse: se marca como error.
                    ContentValues values = new ContentValues();
                    values.put("status", "error");
                    values.put("last_error", "Datos locales ilegibles");
                    helper.getWritableDatabase().update("pending_events", values, "id = ?", new String[] { String.valueOf(cursor.getLong(0)) });
                }
            }
        } finally {
            cursor.close();
        }
        return events;
    }

    public int pendingCount() {
        return countWhere("status = 'pending'");
    }

    public int failedCount() {
        return countWhere("status = 'error'");
    }

    public String latestFailureReason() {
        Cursor cursor = helper.getReadableDatabase().query(
            "pending_events", new String[] { "last_error" }, "status = 'error'",
            null, null, null, "id DESC", "1"
        );
        try {
            return cursor.moveToFirst() ? cursor.getString(0) : null;
        } finally {
            cursor.close();
        }
    }

    private int countWhere(String where) {
        Cursor cursor = helper.getReadableDatabase().rawQuery("SELECT COUNT(*) FROM pending_events WHERE " + where, null);
        try {
            return cursor.moveToFirst() ? cursor.getInt(0) : 0;
        } finally {
            cursor.close();
        }
    }

    public void deleteEvent(long id) {
        helper.getWritableDatabase().delete("pending_events", "id = ?", new String[] { String.valueOf(id) });
    }

    public int discardPendingHistory() {
        int removed = 0;
        for (PendingEvent event : pendingEvents(Integer.MAX_VALUE)) {
            try {
                if ("android_sms_history".equals(new org.json.JSONObject(event.payload).optString("source"))) {
                    deleteEvent(event.id);
                    removed++;
                }
            } catch (org.json.JSONException ignored) {
                // Un evento ilegible permanece para revisión.
            }
        }
        return removed;
    }

    public int incrementAttempts(long id) {
        helper.getWritableDatabase().execSQL(
            "UPDATE pending_events SET attempts = attempts + 1 WHERE id = ?", new Object[] { id }
        );
        Cursor cursor = helper.getReadableDatabase().rawQuery("SELECT attempts FROM pending_events WHERE id = ?", new String[] { String.valueOf(id) });
        try {
            return cursor.moveToFirst() ? cursor.getInt(0) : 0;
        } finally {
            cursor.close();
        }
    }

    public void markEventError(long id, String error) {
        ContentValues values = new ContentValues();
        values.put("status", "error");
        values.put("last_error", error);
        helper.getWritableDatabase().update("pending_events", values, "id = ?", new String[] { String.valueOf(id) });
    }

    public int retryFailedEvents() {
        ContentValues values = new ContentValues();
        values.put("status", "pending");
        values.putNull("last_error");
        values.put("attempts", 0);
        return helper.getWritableDatabase().update("pending_events", values, "status = 'error'", null);
    }

    /** Elimina todos los datos locales (cola y configuración del dispositivo). */
    public void clearAll() {
        SQLiteDatabase database = helper.getWritableDatabase();
        database.beginTransaction();
        try {
            database.delete("pending_events", null, null);
            database.delete("device_config", null, null);
            database.setTransactionSuccessful();
        } finally {
            database.endTransaction();
        }
    }

}
