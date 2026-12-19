#!/bin/sh
set -eu
if [ -d /apk-output ] && [ -f /usr/share/nginx/html/nomia-familiar-android.apk ]; then
    cp /usr/share/nginx/html/nomia-familiar-android.apk /apk-output/nomia-familiar-android.apk
elif [ -f /apk-output/nomia-familiar-android.apk ]; then
    cp /apk-output/nomia-familiar-android.apk /usr/share/nginx/html/nomia-familiar-android.apk
fi
