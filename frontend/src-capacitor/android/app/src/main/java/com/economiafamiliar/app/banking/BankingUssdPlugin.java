package com.economiafamiliar.app.banking;

import android.Manifest;
import android.content.Intent;
import android.content.Context;
import android.content.pm.PackageManager;
import android.net.Uri;
import android.os.Build;
import android.os.Handler;
import android.os.Looper;
import android.telephony.SubscriptionManager;
import android.telephony.TelephonyManager;

import androidx.core.content.ContextCompat;

import com.getcapacitor.JSObject;
import com.getcapacitor.Plugin;
import com.getcapacitor.PluginCall;
import com.getcapacitor.PluginMethod;
import com.getcapacitor.annotation.CapacitorPlugin;
import com.getcapacitor.annotation.Permission;
import com.getcapacitor.annotation.PermissionCallback;

@CapacitorPlugin(name = "BankingUssd", permissions = {
    @Permission(strings = { Manifest.permission.CALL_PHONE }, alias = "banking-ussd")
})
public class BankingUssdPlugin extends Plugin {
    private static final String PERMISSION_ALIAS = "banking-ussd";
    private static final String BALANCE_CODE = "*444*58#";

    @PluginMethod
    public void authenticate(PluginCall call) {
        String bankCode = call.getString("bankCode");
        if (!("01".equals(bankCode) || "02".equals(bankCode) || "03".equals(bankCode))) {
            call.reject("Selecciona un banco válido para autenticarte.");
            return;
        }
        if (ContextCompat.checkSelfPermission(getContext(), Manifest.permission.CALL_PHONE) != PackageManager.PERMISSION_GRANTED) {
            call.reject("Concede el permiso de llamadas para autenticarte por USSD.");
            return;
        }
        try {
            String code = "*444*40*" + bankCode + "#";
            Intent intent = new Intent(Intent.ACTION_CALL, Uri.parse("tel:" + Uri.encode(code)));
            getActivity().startActivity(intent);
            JSObject result = new JSObject();
            result.put("started", true);
            call.resolve(result);
        } catch (SecurityException error) {
            call.reject("Android no autorizó la autenticación USSD.");
        } catch (RuntimeException error) {
            call.reject("No se pudo iniciar la autenticación USSD.");
        }
    }

    @PluginMethod
    public void requestPermission(PluginCall call) {
        if (ContextCompat.checkSelfPermission(getContext(), Manifest.permission.CALL_PHONE) == PackageManager.PERMISSION_GRANTED) {
            JSObject result = new JSObject();
            result.put("granted", true);
            call.resolve(result);
            return;
        }
        requestPermissionForAlias(PERMISSION_ALIAS, call, "permissionResponse");
    }

    @PermissionCallback
    private void permissionResponse(PluginCall call) {
        JSObject result = new JSObject();
        result.put("granted", ContextCompat.checkSelfPermission(getContext(), Manifest.permission.CALL_PHONE) == PackageManager.PERMISSION_GRANTED);
        call.resolve(result);
    }

    @PluginMethod
    public void queryBalance(PluginCall call) {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.O) {
            call.reject("La consulta USSD necesita Android 8 o posterior.");
            return;
        }
        if (ContextCompat.checkSelfPermission(getContext(), Manifest.permission.CALL_PHONE) != PackageManager.PERMISSION_GRANTED) {
            call.reject("Concede el permiso de llamadas para consultar por USSD.");
            return;
        }
        if (!getContext().getPackageManager().hasSystemFeature(PackageManager.FEATURE_TELEPHONY_RADIO_ACCESS)) {
            call.reject("Este dispositivo no tiene acceso a una red móvil para USSD.");
            return;
        }

        try {
            TelephonyManager telephony = (TelephonyManager) getContext().getSystemService(Context.TELEPHONY_SERVICE);
            int subscriptionId = SubscriptionManager.getDefaultVoiceSubscriptionId();
            if (telephony == null || subscriptionId == SubscriptionManager.INVALID_SUBSCRIPTION_ID) {
                call.reject("Selecciona como SIM de llamadas la línea Cubacel registrada en banca móvil.");
                return;
            }
            telephony.createForSubscriptionId(subscriptionId).sendUssdRequest(BALANCE_CODE, new TelephonyManager.UssdResponseCallback() {
                @Override
                public void onReceiveUssdResponse(TelephonyManager manager, String request, CharSequence response) {
                    JSObject result = new JSObject();
                    result.put("response", response == null ? "" : response.toString());
                    call.resolve(result);
                }

                @Override
                public void onReceiveUssdResponseFailed(TelephonyManager manager, String request, int failureCode) {
                    call.reject("La red no completó la consulta USSD (código " + failureCode + "). Verifica la señal, la SIM de llamadas y que la sesión bancaria esté autenticada.");
                }
            }, new Handler(Looper.getMainLooper()));
        } catch (SecurityException error) {
            call.reject("Android no autorizó la consulta USSD.");
        } catch (UnsupportedOperationException error) {
            call.reject("El operador o el dispositivo no admite consultas USSD desde aplicaciones.");
        } catch (RuntimeException error) {
            call.reject("No se pudo iniciar la consulta USSD.");
        }
    }
}
