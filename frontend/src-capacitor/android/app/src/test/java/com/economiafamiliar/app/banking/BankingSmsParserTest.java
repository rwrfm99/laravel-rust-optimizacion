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
    public void ignoresReceivedMobileTopUpNotification() {
        assertNull(BankingSmsParser.parse("Usted ha recibido una recarga de saldo movil por un monto de 100 CUP del numero 12345678. Monto restante a recargar para el periodo: 0 CUP. Para conocer su saldo principal consultelo a traves del *222#"));
        assertNull(BankingSmsParser.parse("Usted ha recibido una recarga de saldo móvil por un monto de 100 CUP"));
    }

    @Test
    public void parsesFincimexClassicCardBalanceWithoutInventingAccountDigits() {
        var event = BankingSmsParser.parse("Fincimex: La consulta de saldo de su targeta clasica fue completa. Saldo disponible 14.09 USD");
        assertEquals("balance_snapshot", event.operation);
        assertEquals("FINCIMEX", event.bankCode);
        assertEquals("FINCIMEX", event.provider);
        assertEquals("14.09", event.balance);
        assertEquals("USD", event.currency);
        assertEquals("fincimex-1", event.templateVersion);
        assertNull(event.cardFirst6);
        assertNull(event.cardLast4);
        var actualFormat = BankingSmsParser.parse("FINCIMEX:  La consulta de saldo de su Tarjeta Clasica fue completada.\n Saldo Disponible: 0.09 USD");
        assertEquals("balance_snapshot", actualFormat.operation);
        assertEquals("0.09", actualFormat.balance);
    }

    @Test
    public void parsesMerchantPaymentUsingPaidAmount() {
        var event = BankingSmsParser.parse("Banco Metropolitano: Pago completado. Fecha: 31/10/2026 Entidad: Comercio: Area A Id Compra: 123456 Importe: 100.00 CUP Importe pagado: 95.00 CUP No. Transaccion: ABC123 Saldo disponible: CR 20.00 CUP");
        assertEquals("service_payment", event.operation);
        assertEquals("95.00", event.amount);
        assertEquals("20.00", event.balance);
        assertEquals("Comercio: Area A", event.smsDetail);
        assertEquals("ABC123", event.externalReference);
        assertEquals("2026-10-31", event.operationDate);
        assertEquals("metropolitano-1", event.templateVersion);
        assertNull(BankingSmsParser.parse("Banco Metropolitano: Pago completado. Fecha: 31/10/2026 Entidad: Comercio Id Compra: 123 Importe: 100.00 CUP Importe pagado: 95.00 CUP No. Transaccion: ABC Saldo disponible: CR 20.00 USD"));
    }

    @Test
    public void parsesMetropolitanMessagesWithoutExposingAccounts() {
        var purchase = BankingSmsParser.parse("Banco Metropolitano: La compra del Plan fue completado. Ha comprado Plan de Voz de 40 minutos x 250 CUP Telefono: 12345678. Importe: 250.00 Importe Pagado: 225.00 CUP Nro. Transaccion: ABC123 Saldo disponible: CR 5733.21 CUP.");
        assertEquals("mobile_plan_payment", purchase.operation);
        assertEquals("225.00", purchase.amount);
        assertNull(purchase.cardLast4);
        var sent = BankingSmsParser.parse("Banco Metropolitano: La Transferencia fue completada. Fecha: 10/11/2026 Beneficiario: 9227XXXXXXXX8188 Ordenante: CUP Monto: 1000.00 CUP Nro. Transaccion: ABC123 Saldo restante: CR 4652.21 CUP");
        assertEquals("transfer_sent", sent.operation);
        assertEquals("1000.00", sent.amount);
        var balance = BankingSmsParser.parse("Banco Metropolitano: La consulta de saldo fue completada. Saldo Contable: CR 3.32 CUP Saldo Disponible: CR 3.32 CUP");
        assertEquals("3.32", balance.balance);
        var received = BankingSmsParser.parse("El titular del telefono 12345678 le ha realizado una transferencia a la cuenta 1234567890123456 de 4000.00 CUP. Nro. Transaccion ABC123. Fecha: 11/12/2026.");
        assertEquals("transfer_received", received.operation);
        assertNull(received.cardLast4);
    }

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
        assertTrue(BankingSmsParser.isFromProvider("FINCIMEX"));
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
