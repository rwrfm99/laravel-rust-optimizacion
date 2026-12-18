package com.economiafamiliar.app.banking;

import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.security.NoSuchAlgorithmException;
import java.util.Locale;
import java.util.UUID;

/** Stable identity shared by live reception and history import. Raw SMS data is never stored. */
final class BankingSmsIdentity {
    private BankingSmsIdentity() {}

    static String eventId(String sender, String body, long receivedAtMillis, int eventIndex) {
        try {
            MessageDigest digest = MessageDigest.getInstance("SHA-256");
            String normalizedSender = sender.trim().toUpperCase(Locale.ROOT);
            String input = "banking-sms-v1\n" + normalizedSender.length() + ":" + normalizedSender
                + body.length() + ":" + body + receivedAtMillis + ":" + eventIndex;
            byte[] hash = digest.digest(input.getBytes(StandardCharsets.UTF_8));
            return UUID.nameUUIDFromBytes(hash).toString();
        } catch (NoSuchAlgorithmException error) {
            throw new IllegalStateException(error);
        }
    }
}
