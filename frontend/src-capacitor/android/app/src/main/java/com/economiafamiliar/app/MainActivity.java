package com.economiafamiliar.app;

import android.os.Bundle;

import com.economiafamiliar.app.banking.BankingSmsPlugin;
import com.getcapacitor.BridgeActivity;

public class MainActivity extends BridgeActivity {
    @Override
    public void onCreate(Bundle savedInstanceState) {
        registerPlugin(BankingSmsPlugin.class);
        super.onCreate(savedInstanceState);
    }
}
