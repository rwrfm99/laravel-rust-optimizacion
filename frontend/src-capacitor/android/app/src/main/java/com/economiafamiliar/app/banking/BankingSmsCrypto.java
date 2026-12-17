package com.economiafamiliar.app.banking;

import android.security.keystore.KeyGenParameterSpec;
import android.security.keystore.KeyProperties;
import android.util.Base64;

import java.security.GeneralSecurityException;
import java.security.SecureRandom;
import java.security.UnrecoverableKeyException;
import javax.crypto.Cipher;
import javax.crypto.KeyGenerator;
import javax.crypto.SecretKey;
import javax.crypto.spec.GCMParameterSpec;

/**
 * Cifrado AES-GCM de los datos locales sensibles (eventos en cola y token del
 * dispositivo) con una clave no extraíble generada en el Android Keystore.
 * SQLite por sí solo no cifra; cada valor sensible se guarda cifrado.
 */
public final class BankingSmsCrypto {

    private static final String KEY_ALIAS = "banking_sms_key_v1";
    private static final String ANDROID_KEYSTORE = "AndroidKeyStore";
    private static final int GCM_TAG_BITS = 128;
    private static final int IV_LENGTH_BYTES = 12;

    private BankingSmsCrypto() {}

    public static String encrypt(String plain) throws GeneralSecurityException {
        try {
            byte[] iv = new byte[IV_LENGTH_BYTES];
            new SecureRandom().nextBytes(iv);
            Cipher cipher = Cipher.getInstance(KeyProperties.KEY_ALGORITHM_AES + "/GCM/NoPadding");
            cipher.init(Cipher.ENCRYPT_MODE, key(), new GCMParameterSpec(GCM_TAG_BITS, iv));
            byte[] encrypted = cipher.doFinal(plain.getBytes("UTF-8"));
            byte[] output = new byte[iv.length + encrypted.length];
            System.arraycopy(iv, 0, output, 0, iv.length);
            System.arraycopy(encrypted, 0, output, iv.length, encrypted.length);
            return Base64.encodeToString(output, Base64.NO_WRAP);
        } catch (java.io.UnsupportedEncodingException error) {
            throw new GeneralSecurityException(error);
        }
    }

    public static String decrypt(String encoded) throws GeneralSecurityException {
        try {
            byte[] input = Base64.decode(encoded, Base64.NO_WRAP);
            if (input.length <= IV_LENGTH_BYTES) throw new GeneralSecurityException("Datos cifrados inválidos");
            byte[] iv = new byte[IV_LENGTH_BYTES];
            System.arraycopy(input, 0, iv, 0, IV_LENGTH_BYTES);
            Cipher cipher = Cipher.getInstance(KeyProperties.KEY_ALGORITHM_AES + "/GCM/NoPadding");
            cipher.init(Cipher.DECRYPT_MODE, key(), new GCMParameterSpec(GCM_TAG_BITS, iv));
            byte[] plain = cipher.doFinal(input, IV_LENGTH_BYTES, input.length - IV_LENGTH_BYTES);
            return new String(plain, "UTF-8");
        } catch (java.io.UnsupportedEncodingException error) {
            throw new GeneralSecurityException(error);
        }
    }

    private static SecretKey key() throws GeneralSecurityException {
        java.security.KeyStore keyStore;
        try {
            keyStore = java.security.KeyStore.getInstance(ANDROID_KEYSTORE);
            keyStore.load(null);
        } catch (java.io.IOException error) {
            throw new GeneralSecurityException("No se pudo cargar el Android Keystore", error);
        }
        try {
            java.security.KeyStore.Entry entry = keyStore.getEntry(KEY_ALIAS, null);
            if (entry instanceof java.security.KeyStore.SecretKeyEntry) {
                return ((java.security.KeyStore.SecretKeyEntry) entry).getSecretKey();
            }
        } catch (UnrecoverableKeyException ignored) {
            // La clave existe pero no es recuperable: se regenera abajo.
        }
        KeyGenerator generator = KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, ANDROID_KEYSTORE);
        generator.init(new KeyGenParameterSpec.Builder(KEY_ALIAS, KeyProperties.PURPOSE_ENCRYPT | KeyProperties.PURPOSE_DECRYPT)
            .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
            .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
            .setKeySize(256)
            .build());
        return generator.generateKey();
    }
}
