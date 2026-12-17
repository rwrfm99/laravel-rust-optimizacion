package com.economiafamiliar.app.banking;

import static org.junit.Assert.assertEquals;
import static org.junit.Assert.assertFalse;
import static org.junit.Assert.assertNull;
import static org.junit.Assert.assertTrue;

import org.junit.Test;

/**
 * Pruebas del parser con fixtures SINTÉTICOS (plantilla demo-1). No usan
 * muestras reales ni datos de usuarios.
 */
public class BankingSmsParserTest {

    @Test
    public void parsesBalanceSnapshotWithoutAmount() {
        BankingSmsParser.ParsedEvent event = BankingSmsParser.parse("SALDO DISPONIBLE: 28500.00 CUP");
        assertEquals("balance_snapshot", event.operation);
        assertNull(event.amount);
        assertEquals("28500.00", event.balance);
        assertEquals("CUP", event.currency);
        assertEquals("UNKNOWN", event.bankCode);
        assertNull(event.cardLast4);
    }

    @Test
    public void parsesTransferReceivedWithBalance() {
        BankingSmsParser.ParsedEvent event =
            BankingSmsParser.parse("TRANSFERENCIA RECIBIDA: 5000.00 CUP. SALDO DISPONIBLE: 28500.00 CUP");
        assertEquals("transfer_received", event.operation);
        assertEquals("5000.00", event.amount);
        assertEquals("28500.00", event.balance);
        assertEquals("CUP", event.currency);
    }

    @Test
    public void parsesSentPaymentWithdrawalAndRefund() {
        assertEquals("transfer_sent", BankingSmsParser.parse("TRANSFERENCIA ENVIADA: 1500.00 CUP").operation);
        assertEquals("service_payment", BankingSmsParser.parse("PAGO REALIZADO: 350.75 CUP").operation);
        assertEquals("atm_withdrawal", BankingSmsParser.parse("RETIRO EN CAJERO: 2000.00 CUP").operation);
        assertEquals("refund", BankingSmsParser.parse("REVERSO: 500.00 CUP").operation);
    }

    @Test
    public void capturesBankPrefixAndCardSuffix() {
        BankingSmsParser.ParsedEvent event =
            BankingSmsParser.parse("BANDEC TRANSFERENCIA RECIBIDA: 5000.00 CUP. SALDO DISPONIBLE: 28500.00 CUP TARJETA 4582");
        assertEquals("BANDEC", event.bankCode);
        assertEquals("4582", event.cardLast4);
        assertEquals("transfer_received", event.operation);
    }

    @Test
    public void acceptsCommaDecimalsAndNormalizesToTwoPlaces() {
        BankingSmsParser.ParsedEvent event = BankingSmsParser.parse("SALDO DISPONIBLE: 28500,50 CUP");
        assertEquals("28500.50", event.balance);
        BankingSmsParser.ParsedEvent whole = BankingSmsParser.parse("PAGO REALIZADO: 350 CUP");
        assertEquals("350.00", whole.amount);
    }

    @Test
    public void discardsAuthenticationPinOtpAndAuthenticationMessages() {
        assertNull(BankingSmsParser.parse("SU CODIGO OTP ES 123456"));
        assertNull(BankingSmsParser.parse("Su clave PIN ha sido cambiada"));
        assertNull(BankingSmsParser.parse("VALIDA TU TOKEN: 999"));
        assertNull(BankingSmsParser.parse("CONTRASEÑA temporal: abc123"));
    }

    @Test
    public void discardsUnknownFormatsAndInvalidAmounts() {
        assertNull(BankingSmsParser.parse("MENSAJE PROMOCIONAL DE ALGÚN BANCO"));
        assertNull(BankingSmsParser.parse(""));
        assertNull(BankingSmsParser.parse(null));
        assertNull(BankingSmsParser.parse("SALDO DISPONIBLE: abc CUP"));
        assertNull(BankingSmsParser.parse("SALDO DISPONIBLE: 28500.005 CUP"));
        assertNull(BankingSmsParser.parse("SALDO DISPONIBLE: 28500 CUSD"));
        assertNull(BankingSmsParser.parse("PAGO REALIZADO: 0.00 CUP"));
        assertNull(BankingSmsParser.parse("TRANSFERENCIA RECIBIDA: 5000.00 CUP. SALDO DISPONIBLE: 28500.00 USD"));
    }

    @Test
    public void senderMustMatchProviderExactly() {
        assertTrue(BankingSmsParser.isFromProvider("PAGOxMOVIL"));
        assertTrue(BankingSmsParser.isFromProvider(" PAGOxMOVIL "));
        assertTrue(BankingSmsParser.isFromProvider("pagoxmovil"));
        assertFalse(BankingSmsParser.isFromProvider("PAGOxMOVIL-NOTIFICACION"));
        assertFalse(BankingSmsParser.isFromProvider("OTROBANCO"));
        assertFalse(BankingSmsParser.isFromProvider(null));
        assertFalse(BankingSmsParser.isFromProvider(""));
    }

    @Test
    public void ignoresExtraWhitespaceAndLineBreaks() {
        BankingSmsParser.ParsedEvent event =
            BankingSmsParser.parse("  BANMET\nPAGO REALIZADO:   350.75  CUP  ");
        assertEquals("BANMET", event.bankCode);
        assertEquals("service_payment", event.operation);
        assertEquals("350.75", event.amount);
    }
}
