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
    private static final Pattern MET_PURCHASE = Pattern.compile(
        "^Banco Metropolitano: La compra del Plan fue completado\\. Ha comprado .+? Telefono: [0-9]+\\. Importe: " + AMOUNT + " Importe Pagado: (" + AMOUNT + ") (" + CURRENCY + ") Nro\\. Transaccion: [A-Za-z0-9]+ Saldo disponible: CR (" + AMOUNT + ") (" + CURRENCY + ")\\.?$", Pattern.CASE_INSENSITIVE);
    private static final Pattern MET_MERCHANT_PAYMENT = Pattern.compile(
        "^Banco Metropolitano: Pago completado\\. Fecha: \\d{2}/\\d{2}/\\d{4} Entidad: .+? Id Compra: [A-Za-z0-9]+ Importe: " + AMOUNT + " [A-Z]{3} Importe pagado: (" + AMOUNT + ") (" + CURRENCY + ") No\\. Transaccion: [A-Za-z0-9]+ Saldo disponible: CR (" + AMOUNT + ") (" + CURRENCY + ")\\.?$", Pattern.CASE_INSENSITIVE);
    private static final Pattern MET_SENT = Pattern.compile(
        "^Banco Metropolitano: La Transferencia fue completada\\. Fecha: \\d{2}/\\d{2}/\\d{4} Beneficiario: [A-Za-z0-9]+ Ordenante: [A-Z]{3} Monto: (" + AMOUNT + ") (" + CURRENCY + ") Nro\\. Transaccion: [A-Za-z0-9]+ Saldo restante: CR (" + AMOUNT + ") (" + CURRENCY + ")\\.?$", Pattern.CASE_INSENSITIVE);
    private static final Pattern MET_BALANCE = Pattern.compile(
        "^Banco Metropolitano: La consulta de saldo fue completada\\. Saldo Contable: CR " + AMOUNT + " [A-Z]{3} Saldo Disponible: CR (" + AMOUNT + ") (" + CURRENCY + ")\\.?$", Pattern.CASE_INSENSITIVE);
    private static final Pattern MET_RECEIVED = Pattern.compile(
        "^El titular del telefono [0-9]+ le ha realizado una transferencia a la cuenta [0-9]+ de (" + AMOUNT + ") (" + CURRENCY + ")\\. Nro\\. Transaccion [A-Za-z0-9]+\\. Fecha: \\d{2}/\\d{2}/\\d{4}\\.?$", Pattern.CASE_INSENSITIVE);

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
        public final String templateVersion;
        public String cardFirst6;
        public String accountName;

        ParsedEvent(String operation, String bankCode, String cardLast4, String currency, String amount, String balance) {
            this(operation, bankCode, cardLast4, currency, amount, balance, TEMPLATE_VERSION);
        }

        ParsedEvent(String operation, String bankCode, String cardLast4, String currency, String amount, String balance, String templateVersion) {
            this.operation = operation;
            this.bankCode = bankCode;
            this.cardLast4 = cardLast4;
            this.currency = currency;
            this.amount = amount;
            this.balance = balance;
            this.templateVersion = templateVersion;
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

        Matcher real = MET_PURCHASE.matcher(text);
        if (real.matches()) return realOperation("service_payment", real);
        real = MET_MERCHANT_PAYMENT.matcher(text);
        if (real.matches()) return realOperation("service_payment", real);
        real = MET_SENT.matcher(text);
        if (real.matches()) return realOperation("transfer_sent", real);
        real = MET_BALANCE.matcher(text);
        if (real.matches()) {
            BigDecimal balance = decimal(real.group(1));
            return balance == null ? null : new ParsedEvent("balance_snapshot", "BANMET", null, real.group(2).toUpperCase(Locale.ROOT), null, plain(balance), "metropolitano-1");
        }
        real = MET_RECEIVED.matcher(text);
        if (real.matches()) {
            BigDecimal amount = decimal(real.group(1));
            return amount == null || amount.signum() <= 0 ? null : new ParsedEvent("transfer_received", "UNKNOWN", null, real.group(2).toUpperCase(Locale.ROOT), plain(amount), null, "metropolitano-1");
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

    private static ParsedEvent realOperation(String operation, Matcher matcher) {
        BigDecimal amount = decimal(matcher.group(1));
        BigDecimal balance = decimal(matcher.group(3));
        if (amount == null || amount.signum() <= 0 || balance == null || !matcher.group(2).equalsIgnoreCase(matcher.group(4))) return null;
        return new ParsedEvent(operation, "BANMET", null, matcher.group(2).toUpperCase(Locale.ROOT), plain(amount), plain(balance), "metropolitano-1");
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
