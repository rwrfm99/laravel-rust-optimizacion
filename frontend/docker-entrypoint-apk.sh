#!/bin/sh
set -eu
if [ -d /apk-output ]; then
    cp /usr/share/nginx/html/nomia-familiar-android.apk /apk-output/nomia-familiar-android.apk
fi
