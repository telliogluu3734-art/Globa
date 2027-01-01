package com.globa.app;

import android.content.Context;

final class BuildVersion {
    static String name(Context context) {
        try {
            return context.getPackageManager().getPackageInfo(context.getPackageName(), 0).versionName;
        } catch (Exception e) {
            return "0";
        }
    }
}
