package com.economiafamiliar.app;

import android.os.Bundle;
import android.content.Intent;

import com.economiafamiliar.app.banking.BankingSmsPlugin;
import com.economiafamiliar.app.banking.BankingUssdPlugin;
import com.economiafamiliar.app.reminders.DailyReminderPlugin;
import com.getcapacitor.BridgeActivity;

public class MainActivity extends BridgeActivity {
    @Override
    public void onCreate(Bundle savedInstanceState) {
        registerPlugin(BankingSmsPlugin.class);
        registerPlugin(BankingUssdPlugin.class);
        registerPlugin(DailyReminderPlugin.class);
        registerPlugin(NativeApiPlugin.class);
        super.onCreate(savedInstanceState);
    }

    @Override
    protected void onNewIntent(Intent intent) {
        super.onNewIntent(intent);
        if (intent != null && intent.getData() != null && "nomia".equals(intent.getData().getScheme())
            && "movimientos".equals(intent.getData().getHost()) && getBridge() != null) {
            getBridge().getWebView().evaluateJavascript(
                "window.dispatchEvent(new CustomEvent('nomia-open-route',{detail:'movimientos'}))", null
            );
        }
    }
}
