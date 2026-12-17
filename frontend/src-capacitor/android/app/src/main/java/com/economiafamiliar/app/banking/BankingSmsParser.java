package com.economiafamiliar.app.banking;

import java.math.BigDecimal;
import java.math.RoundingMode;
import java.util.Locale;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/**
 * Convierte SMS de PAGOxMOVIL en eventos financieros normalizados.
 *
 * ADVERTENCIA: las plantillas "demo-1" de esta clase son SINTÉTICAS y están
 * pendientes de validación con muestras reales anonimizadas. Nunca actives el
 * registro automático en producción a partir de estas plantillas. Solo se
 * aceptan plantillas ancladas; los mensajes de autenticación, claves, PIN,
 * OTP, tarjetas completas y formatos no reconocidos se descartan siempre.
 */
public final class BankingSmsParser {

    public static final String PROVIDER = "PAGOxMOVIL";
    public static final String TEMPLATE_VERSION = "demo-1";

    private static final String[] SENSITIVE_WORDS = {
        "OTP", "PIN", "CLAVE", "CODIGO", "C\u00D3DIGO", "CONTRASE\u00D1A", "CONTRASENA",
        "CVV", "CVC", "TOKEN", "VERIFICACION", "VERIFICACI\u00D3N", "TARJETA COMPLETA"
    };

    private static final Pattern BANK_PREFIX = Pattern.compile("^(BANDEC|BPA|BANMET) ");
    private static final Pattern CARD_SUFFIX = Pattern.compile(" TARJETA (\\d{4})$");

    private static final String AMOUNT = "\\d+(?:[.,]\\d{1,2})?";
    private static final String CURRENCY = "[A-Z]{3}";

    private static final Pattern BALANCE =
        Pattern.compile("^SALDO DISPONIBLE: (" + AMOUNT + ") (" + CURRENCY + ")$");
    private static final Pattern TRANSFER_RECEIVED =
        Pattern.compile("^TRANSFERENCIA RECIBIDA: (" + AMOUNT + ") (" + CURRENCY + ")\\. SALDO DISPONIBLE: (" + AMOUNT + ") (" + CURRENCY + ")$");
    private static final Pattern TRANSFER_SENT =
        Pattern.compile("^TRANSFERENCIA ENVIADA: (" + AMOUNT + ") (" + CURRENCY + ")$");
    private static final Pattern PAYMENT =
        Pattern.compile("^PAGO REALIZADO: (" + AMOUNT + ") (" + CURRENCY + ")$");
    private static final Pattern ATM_WITHDRAWAL =
        Pattern.compile("^RETIRO EN CAJERO: (" + AMOUNT + ") (" + CURRENCY + ")$");
    private static final Pattern REFUND =
        Pattern.compile("^REVERSO: (" + AMOUNT + ") (" + CURRENCY + ")$");

    /** Evento financiero normalizado, sin el texto crudo del SMS. */
    public static final class ParsedEvent {
        public final String operation;
        public final String bankCode;
        public final String cardLast4;
        public final String currency;
        /** Importe decimal como cadena, o null en consultas de saldo. */
        public final String amount;
        /** Saldo disponible informado como cadena, o null. */
        public final String balance;

        ParsedEvent(String operation, String bankCode, String cardLast4, String currency, String amount, String balance) {
            this.operation = operation;
            this.bankCode = bankCode;
            this.cardLast4 = cardLast4;
            this.currency = currency;
            this.amount = amount;
            this.balance = balance;
        }
    }

    private BankingSmsParser() {}

    /** El remitente debe coincidir exactamente con PAGOxMOVIL (trim, sin mayúsculas). */
    public static boolean isFromProvider(String sender) {
        return sender != null && sender.trim().equalsIgnoreCase(PROVIDER);
    }

    /** Devuelve el evento normalizado o null si el mensaje no es una operación reconocida. */
    public static ParsedEvent parse(String body) {
        if (body == null) return null;
        String text = body.trim().replaceAll("\\s+", " ");
        if (text.isEmpty()) return null;

        String upper = text.toUpperCase(Locale.ROOT);
        for (String word : SENSITIVE_WORDS) {
            if (upper.contains(word)) return null;
        }

        Matcher card = CARD_SUFFIX.matcher(text);
        String cardLast4 = null;
        if (card.find()) {
            cardLast4 = card.group(1);
            text = text.substring(0, card.start()).trim();
        }
        String bank = "UNKNOWN";
        Matcher prefix = BANK_PREFIX.matcher(text);
        if (prefix.find()) {
            bank = prefix.group(1);
            text = text.substring(prefix.end()).trim();
        }

        Matcher matcher;
        if ((matcher = BALANCE.matcher(text)).matches()) {
            BigDecimal balance = decimal(matcher.group(1));
            if (balance == null) return null;
            return new ParsedEvent("balance_snapshot", bank, cardLast4, matcher.group(2), null, plain(balance));
        }
        if ((matcher = TRANSFER_RECEIVED.matcher(text)).matches()) {
            BigDecimal amount = decimal(matcher.group(1));
            BigDecimal balance = decimal(matcher.group(3));
            if (amount == null || balance == null || amount.signum() <= 0) return null;
            if (!matcher.group(2).equals(matcher.group(4))) return null;
            return new ParsedEvent("transfer_received", bank, cardLast4, matcher.group(2), plain(amount), plain(balance));
        }
        if ((matcher = TRANSFER_SENT.matcher(text)).matches()) {
            return withPositiveAmount("transfer_sent", bank, cardLast4, matcher);
        }
        if ((matcher = PAYMENT.matcher(text)).matches()) {
            return withPositiveAmount("service_payment", bank, cardLast4, matcher);
        }
        if ((matcher = ATM_WITHDRAWAL.matcher(text)).matches()) {
            return withPositiveAmount("atm_withdrawal", bank, cardLast4, matcher);
        }
        if ((matcher = REFUND.matcher(text)).matches()) {
            return withPositiveAmount("refund", bank, cardLast4, matcher);
        }
        return null;
    }

    private static ParsedEvent withPositiveAmount(String operation, String bank, String cardLast4, Matcher matcher) {
        BigDecimal amount = decimal(matcher.group(1));
        if (amount == null || amount.signum() <= 0) return null;
        return new ParsedEvent(operation, bank, cardLast4, matcher.group(2), plain(amount), null);
    }

    /** Acepta "5000.00" y "5000,00"; rechaza más de un separador o más de dos decimales. */
    private static BigDecimal decimal(String value) {
        String normalized = value.replace(',', '.');
        if (normalized.indexOf('.') != normalized.lastIndexOf('.')) return null;
        try {
            BigDecimal parsed = new BigDecimal(normalized);
            if (parsed.scale() > 2) return null;
            return parsed;
        } catch (NumberFormatException error) {
            return null;
        }
    }

    private static String plain(BigDecimal value) {
        return value.stripTrailingZeros().scale() <= 0
            ? value.setScale(2, RoundingMode.HALF_UP).toPlainString()
            : value.toPlainString();
    }
}
