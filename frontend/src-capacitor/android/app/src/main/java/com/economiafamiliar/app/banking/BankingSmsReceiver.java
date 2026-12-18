package com.economiafamiliar.app.banking;

import android.Manifest;
import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.provider.Telephony;
import android.telephony.SmsMessage;
import android.text.TextUtils;

import androidx.core.content.ContextCompat;

/**
 * Recibe los SMS nuevos y los procesa solo con consentimiento activo. El
 * trabajo es breve; la red se delega a {@link BankingSmsWorker}. No se guarda
 * ni se registra el texto completo del SMS.
 */
public class BankingSmsReceiver extends BroadcastReceiver {

    @Override
    public void onReceive(Context context, Intent intent) {
        if (intent == null || !Telephony.Sms.Intents.SMS_RECEIVED_ACTION.equals(intent.getAction())) {
            return;
        }
        if (ContextCompat.checkSelfPermission(context, Manifest.permission.RECEIVE_SMS)
            != PackageManager.PERMISSION_GRANTED) {
            return;
        }
        BroadcastReceiver.PendingResult pendingResult = goAsync();
        try {
            process(context.getApplicationContext(), intent);
        } catch (RuntimeException error) {
            // Sin registro del contenido del SMS: solo la clase del fallo.
            android.util.Log.w("BankingSms", "Fallo al procesar un SMS: " + error.getClass().getSimpleName());
        } finally {
            pendingResult.finish();
        }
    }

    private void process(Context context, Intent intent) {
        BankingSmsStorage storage = BankingSmsStorage.getInstance(context);
        if (!storage.isCaptureEnabled()) {
            return;
        }
        SmsMessage[] messages = Telephony.Sms.Intents.getMessagesFromIntent(intent);
        if (messages == null || messages.length == 0) {
            return;
        }
        String sender = messages[0].getOriginatingAddress();
        StringBuilder body = new StringBuilder();
        for (SmsMessage message : messages) {
            if (!TextUtils.equals(sender, message.getOriginatingAddress())) {
                return;
            }
            body.append(message.getMessageBody());
        }
        if (!BankingSmsParser.isFromProvider(sender)) {
            return;
        }
        java.util.List<BankingSmsParser.ParsedEvent> events = BankingAccountBalances.parse(body.toString());
        if (events.isEmpty()) {
            BankingSmsParser.ParsedEvent event = BankingSmsParser.parse(body.toString());
            if (event != null) events.add(event);
        }
        if (events.isEmpty()) {
            return;
        }
        for (int index = 0; index < events.size(); index++) {
            BankingSmsParser.ParsedEvent event = events.get(index);
            String eventUuid = BankingSmsIdentity.eventId(sender, body.toString(), messages[0].getTimestampMillis(), index);
            String payload = BankingSmsEventJson.build(event, "android_sms", messages[0].getTimestampMillis(), eventUuid);
            storage.enqueue(eventUuid, payload);
        }
        BankingSmsWorker.schedule(context);
    }
}
