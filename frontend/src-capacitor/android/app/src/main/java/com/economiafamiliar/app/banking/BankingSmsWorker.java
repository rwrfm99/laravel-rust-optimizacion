package com.economiafamiliar.app.banking;

import android.content.Context;

import androidx.annotation.NonNull;
import androidx.work.BackoffPolicy;
import androidx.work.Constraints;
import androidx.work.ExistingWorkPolicy;
import androidx.work.NetworkType;
import androidx.work.OneTimeWorkRequest;
import androidx.work.WorkManager;
import androidx.work.Worker;
import androidx.work.WorkerParameters;

import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.net.HttpURLConnection;
import java.net.URL;
import java.nio.charset.StandardCharsets;
import java.util.List;
import java.util.concurrent.TimeUnit;

/**
 * Envía la cola local cifrada al API Laravel cuando hay red. Solo recibe
 * identificadores internos; el token y los payloads se leen del almacenamiento
 * cifrado, nunca viajan como inputData de WorkManager.
 *
 * 200/202: el servidor confirmó el evento y se elimina localmente.
 * 401/403: la credencial ya no es válida; se detiene la sincronización hasta
 * volver a vincular el dispositivo.
 * 422: el evento se conserva como error revisable, sin reintentos.
 * 429/5xx/red: reintento con backoff exponencial sin descartar el evento.
 */
public class BankingSmsWorker extends Worker {

    public static final String UNIQUE_NAME = "banking-sms-sync";
    private static final int BATCH_SIZE = 50;

    public static void schedule(Context context) {
        OneTimeWorkRequest request = new OneTimeWorkRequest.Builder(BankingSmsWorker.class)
            .setConstraints(new Constraints.Builder()
                .setRequiredNetworkType(NetworkType.CONNECTED)
                .build())
            .setBackoffCriteria(BackoffPolicy.EXPONENTIAL, 30_000L, TimeUnit.MILLISECONDS)
            .addTag("banking-sms")
            .build();
        WorkManager.getInstance(context.getApplicationContext())
            .enqueueUniqueWork(UNIQUE_NAME, ExistingWorkPolicy.KEEP, request);
    }

    public BankingSmsWorker(@NonNull Context context, @NonNull WorkerParameters params) {
        super(context, params);
    }

    @NonNull
    @Override
    public Result doWork() {
        BankingSmsStorage storage = BankingSmsStorage.getInstance(getApplicationContext());
        BankingSmsStorage.Config config = storage.getConfig();
        if (config == null || !config.enabled || config.needsReauth) {
            return Result.success();
        }
        List<BankingSmsStorage.PendingEvent> pending = storage.pendingEvents(BATCH_SIZE);
        if (pending.isEmpty()) {
            storage.setLastSync(System.currentTimeMillis());
            storage.setLastError(null);
            return Result.success();
        }
        while (!pending.isEmpty()) {
        for (BankingSmsStorage.PendingEvent event : pending) {
            try {
                int code = post(config, event.payload);
                if (code == HttpURLConnection.HTTP_OK || code == HttpURLConnection.HTTP_ACCEPTED) {
                    storage.deleteEvent(event.id);
                } else if (code == HttpURLConnection.HTTP_UNAUTHORIZED || code == HttpURLConnection.HTTP_FORBIDDEN) {
                    storage.setNeedsReauth(true);
                    storage.setLastError("El servidor rechazó la credencial del dispositivo.");
                    return Result.success();
                } else if (code == 422) {
                    storage.markEventError(event.id, "El servidor rechazó el evento (422).");
                } else if (code == 429) {
                    storage.setLastError("El servidor ha limitado temporalmente los envíos; se reintentará.");
                    return Result.retry();
                } else {
                    return retry(storage, event, "El servidor respondió con el código " + code + "; se reintentará.");
                }
            } catch (IOException | RuntimeException error) {
                return retry(storage, event, "No se pudo conectar con el servidor; se reintentará.");
            }
        }
        pending = storage.pendingEvents(BATCH_SIZE);
        }
        storage.setLastSync(System.currentTimeMillis());
        storage.setLastError(null);
        return Result.success();
    }

    private Result retry(BankingSmsStorage storage, BankingSmsStorage.PendingEvent event, String message) {
        storage.incrementAttempts(event.id);
        storage.setLastError(message);
        return Result.retry();
    }

    private int post(BankingSmsStorage.Config config, String payload) throws IOException {
        URL url = new URL(config.apiBaseUrl + "/api/banking/sms/events");
        HttpURLConnection connection = (HttpURLConnection) url.openConnection();
        try {
            connection.setRequestMethod("POST");
            connection.setConnectTimeout(15000);
            connection.setReadTimeout(30000);
            connection.setDoOutput(true);
            connection.setRequestProperty("Content-Type", "application/json");
            connection.setRequestProperty("Accept", "application/json");
            connection.setRequestProperty("Authorization", "Bearer " + config.token);
            OutputStream output = connection.getOutputStream();
            try {
                output.write(payload.getBytes(StandardCharsets.UTF_8));
                output.flush();
            } finally {
                output.close();
            }
            int code = connection.getResponseCode();
            drain(code >= 400 ? connection.getErrorStream() : connection.getInputStream());
            return code;
        } finally {
            connection.disconnect();
        }
    }

    private void drain(InputStream stream) {
        if (stream == null) return;
        try {
            byte[] buffer = new byte[1024];
            while (stream.read(buffer) != -1) {
                // Se descarta el cuerpo: no se registra ni se conserva.
            }
            stream.close();
        } catch (IOException ignored) {
            // El cuerpo ya no es necesario.
        }
    }
}
