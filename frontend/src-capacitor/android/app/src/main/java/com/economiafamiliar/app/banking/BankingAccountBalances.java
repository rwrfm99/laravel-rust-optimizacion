package com.economiafamiliar.app.banking;

import java.math.BigDecimal;
import java.util.ArrayList;
import java.util.List;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

final class BankingAccountBalances {
    private static final Pattern HEADER = Pattern.compile("^Banco Metropolitano:?\\s+La consulta de saldo fue completada\\.\\s+Nombre Cuenta;\\s*Nro Cuenta;\\s*Saldo Disponible;\\s*Moneda\\s+", Pattern.CASE_INSENSITIVE);
    private static final Pattern ROW = Pattern.compile("\\s*([^;]{1,80});\\s*([0-9]{4,8})X{4,}([0-9]{4})\\s*;\\s*(\\d+(?:[.,]\\d{1,2})?)\\s*;\\s*([A-Z]{3})\\s*", Pattern.CASE_INSENSITIVE);

    static List<BankingSmsParser.ParsedEvent> parse(String body) {
        List<BankingSmsParser.ParsedEvent> events = new ArrayList<>();
        if (body == null) return events;
        String text = body.trim().replaceAll("\\s+", " ");
        Matcher header = HEADER.matcher(text);
        if (!header.find()) return events;
        Matcher row = ROW.matcher(text);
        int offset = header.end();
        while (offset < text.length()) {
            row.region(offset, text.length());
            if (!row.lookingAt()) return new ArrayList<>();
            String amount = new BigDecimal(row.group(4).replace(',', '.')).toPlainString();
            BankingSmsParser.ParsedEvent event = new BankingSmsParser.ParsedEvent("balance_snapshot", "BANMET", row.group(3), row.group(5).toUpperCase(java.util.Locale.ROOT), null, amount, "metropolitano-1");
            if (row.group(2).length() >= 6 && row.group(1).trim().matches("[\\p{L} ._-]{1,80}")) {
                event.cardFirst6 = row.group(2).substring(0, 6);
                event.accountName = row.group(1).trim();
            }
            events.add(event);
            offset = row.end();
        }
        return events;
    }
}
