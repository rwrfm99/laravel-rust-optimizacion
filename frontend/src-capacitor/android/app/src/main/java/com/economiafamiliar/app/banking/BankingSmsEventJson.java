package com.economiafamiliar.app.banking;

import org.json.JSONObject;

import java.time.Instant;
import java.time.ZoneId;
import java.time.format.DateTimeFormatter;

/**
 * Construye el JSON del evento normalizado que consume la API Laravel.
 * Nunca incluye el texto crudo del SMS ni datos de autenticación.
 */
public final class BankingSmsEventJson {

    private BankingSmsEventJson() {}

    public static String build(BankingSmsParser.ParsedEvent event, String source, long receivedAtMillis, String eventUuid) {
        try {
            JSONObject json = new JSONObject();
            json.put("event_id", eventUuid);
            json.put("provider", event.provider);
            json.put("source", source);
            putOrNull(json, "bank_code", event.bankCode);
            putOrNull(json, "card_last4", event.cardLast4);
            if (event.cardFirst6 != null) json.put("card_first6", event.cardFirst6);
            if (event.accountName != null) json.put("account_name", event.accountName);
            putOrNull(json, "currency", event.currency);
            putOrNull(json, "operation", event.operation);
            putOrNull(json, "amount", event.amount);
            putOrNull(json, "available_balance", event.balance);
            if (event.externalReference != null) json.put("external_reference", event.externalReference);
            if (event.smsDetail != null) json.put("sms_detail", event.smsDetail);
            if (event.operationDate != null) json.put("operation_date", event.operationDate);
            // Las plantillas demo-1 no incluyen fecha de operación: no se inventa.
            json.put("occurred_at", JSONObject.NULL);
            json.put("sms_received_at", iso(receivedAtMillis));
            json.put("template_version", event.templateVersion);
            return json.toString();
        } catch (org.json.JSONException error) {
            throw new IllegalStateException("No se pudo construir el evento", error);
        }
    }

    private static void putOrNull(JSONObject json, String name, String value) throws org.json.JSONException {
        if (value == null) json.put(name, JSONObject.NULL);
        else json.put(name, value);
    }

    private static String iso(long epochMillis) {
        return Instant.ofEpochMilli(epochMillis)
            .atZone(ZoneId.systemDefault())
            .format(DateTimeFormatter.ISO_OFFSET_DATE_TIME);
    }
}
