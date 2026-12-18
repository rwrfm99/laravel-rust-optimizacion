package com.economiafamiliar.app.banking;

import static org.junit.Assert.assertEquals;
import static org.junit.Assert.assertNotEquals;

import org.junit.Test;

public class BankingSmsIdentityTest {
    @Test
    public void sameSmsHasSameIdentityAcrossCapturePaths() {
        String body = "SALDO DISPONIBLE: 100.00 CUP";
        assertEquals(BankingSmsIdentity.eventId("PAGOxMOVIL", body, 123456L, 0),
            BankingSmsIdentity.eventId(" pagoxmovil ", body, 123456L, 0));
        assertNotEquals(BankingSmsIdentity.eventId("PAGOxMOVIL", body, 123456L, 0),
            BankingSmsIdentity.eventId("PAGOxMOVIL", body, 123456L, 1));
        assertNotEquals(BankingSmsIdentity.eventId("PAGOxMOVIL", body, 123456L, 0),
            BankingSmsIdentity.eventId("PAGOxMOVIL", body, 123457L, 0));
    }
}
