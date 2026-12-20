ARG COMPILE_PLATFORM=linux/amd64
FROM --platform=${COMPILE_PLATFORM} ubuntu:24.04 AS build
ARG BUILD_APK=true
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates curl xz-utils \
    && if [ "$BUILD_APK" = true ]; then apt-get install -y --no-install-recommends openjdk-21-jdk-headless wget unzip; fi \
    && rm -rf /var/lib/apt/lists/*
RUN case "$(dpkg --print-architecture)" in amd64) arch=x64 ;; arm64) arch=arm64 ;; *) exit 1 ;; esac \
    && curl -fsSL "https://nodejs.org/dist/v22.16.0/node-v22.16.0-linux-${arch}.tar.xz" | tar -xJ -C /usr/local --strip-components=1
RUN case "$BUILD_APK" in true|false) ;; *) echo 'BUILD_APK debe ser true o false' >&2; exit 1 ;; esac \
    && if [ "$BUILD_APK" = true ]; then test "$(dpkg --print-architecture)" = amd64 || { echo 'La compilación del APK requiere una etapa AMD64' >&2; exit 1; }; fi
ENV ANDROID_HOME=/opt/android-sdk
ENV PATH=${ANDROID_HOME}/cmdline-tools/latest/bin:${ANDROID_HOME}/platform-tools:${PATH}
RUN if [ "$BUILD_APK" = true ]; then mkdir -p ${ANDROID_HOME}/cmdline-tools && wget -q https://dl.google.com/android/repository/commandlinetools-linux-13114758_latest.zip -O /tmp/android.zip && unzip -q /tmp/android.zip -d ${ANDROID_HOME}/cmdline-tools && mv ${ANDROID_HOME}/cmdline-tools/cmdline-tools ${ANDROID_HOME}/cmdline-tools/latest && rm /tmp/android.zip; fi
RUN if [ "$BUILD_APK" = true ]; then \
    export JAVA_TOOL_OPTIONS="-Xint -XX:ErrorFile=/tmp/hs_err_pid%p.log"; \
    if ! (yes | sdkmanager --licenses && sdkmanager 'platform-tools' 'platforms;android-36' 'build-tools;36.0.0'); then \
        for log in /tmp/hs_err_pid*.log; do if [ -f "$log" ]; then cat "$log"; fi; done; \
        exit 1; \
    fi; \
    fi
WORKDIR /app
COPY package*.json ./
RUN npm ci
COPY . .
ARG VITE_API_BASE_URL
ENV VITE_API_BASE_URL=${VITE_API_BASE_URL}
RUN node -e "const fs=require('fs'); const u=new URL(process.env.VITE_API_BASE_URL); if(!['http:','https:'].includes(u.protocol)||u.username||u.password||u.pathname!=='/'||u.search||u.hash) throw Error('VITE_API_BASE_URL debe ser un origen HTTP(S)'); const p='capacitor.config.json'; const c=JSON.parse(fs.readFileSync(p)); c.server.hostname=u.hostname; c.server.androidScheme=u.protocol.slice(0,-1); fs.writeFileSync(p,JSON.stringify(c,null,2))"
RUN npm run build && if [ "$BUILD_APK" = true ]; then npx cap sync android; fi
RUN --mount=type=cache,target=/root/.gradle,sharing=locked \
    if [ "$BUILD_APK" = true ]; then cd src-capacitor/android && sed -i 's/\r$//' gradlew && chmod +x gradlew \
    && sed -i 's/^networkTimeout=.*/networkTimeout=120000/' gradle/wrapper/gradle-wrapper.properties \
    && ./gradlew --no-daemon assembleDebug; fi
RUN if [ "$BUILD_APK" = true ]; then cp src-capacitor/android/app/build/outputs/apk/debug/app-debug.apk dist/nomia-familiar-android.apk; fi

FROM ubuntu:24.04
RUN apt-get update && apt-get install -y --no-install-recommends nginx ca-certificates && rm -rf /var/lib/apt/lists/* /etc/nginx/sites-enabled/default
COPY nginx.conf /etc/nginx/conf.d/default.conf
COPY --from=build /app/dist /usr/share/nginx/html
COPY docker-entrypoint-apk.sh /usr/local/bin/docker-entrypoint-apk.sh
RUN sed -i 's/\r$//' /usr/local/bin/docker-entrypoint-apk.sh && chmod +x /usr/local/bin/docker-entrypoint-apk.sh
EXPOSE 80
CMD ["/bin/sh", "-c", "/usr/local/bin/docker-entrypoint-apk.sh && exec nginx -g 'daemon off;'"]
