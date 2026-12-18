package com.economiafamiliar.app.banking;

import org.junit.Test;
import java.util.List;
import static org.junit.Assert.*;

public class BankingAccountBalancesTest {
    private static final String HEADER = "Banco Metropolitano La consulta de saldo fue completada. Nombre Cuenta;Nro Cuenta; Saldo Disponible; Moneda ";

    @Test public void parsesSeveralMaskedAccounts() {
        List<BankingSmsParser.ParsedEvent> rows = BankingAccountBalances.parse(HEADER + "Cta. MLC; 922595XXXXXX1111 ; 0.50; USD Nomina; 922795XXXXXX2222 ; 3.32; CUP Estimulo; 920295XXXXXX3333 ; 29.88; CUP");
        assertEquals(3, rows.size());
        assertEquals("1111", rows.get(0).cardLast4);
        assertEquals("922595", rows.get(0).cardFirst6);
        assertEquals("Cta. MLC", rows.get(0).accountName);
        assertEquals("USD", rows.get(0).currency);
        assertEquals("3.32", rows.get(1).balance);
        assertEquals("3333", rows.get(2).cardLast4);
        assertEquals("metropolitano-1", rows.get(2).templateVersion);
    }

    @Test public void rejectsIncompleteOrUnmaskedRows() {
        assertTrue(BankingAccountBalances.parse(HEADER + "Cuenta; 1234567890123456; 5.00; CUP").isEmpty());
        assertTrue(BankingAccountBalances.parse(HEADER + "Cuenta; 123456XXXXXX1234; 5.00; CUP texto adicional").isEmpty());
    }
}
