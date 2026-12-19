FROM eclipse-temurin:21-jdk AS jdk
FROM node:22-bookworm AS build
COPY --from=jdk /opt/java/openjdk /opt/java/openjdk
ENV JAVA_HOME=/opt/java/openjdk
ENV PATH=${JAVA_HOME}/bin:${PATH}
RUN apt-get update && apt-get install -y --no-install-recommends wget unzip ca-certificates && rm -rf /var/lib/apt/lists/*
ENV ANDROID_HOME=/opt/android-sdk
ENV PATH=${ANDROID_HOME}/cmdline-tools/latest/bin:${ANDROID_HOME}/platform-tools:${PATH}
RUN mkdir -p ${ANDROID_HOME}/cmdline-tools && wget -q https://dl.google.com/android/repository/commandlinetools-linux-13114758_latest.zip -O /tmp/android.zip && unzip -q /tmp/android.zip -d ${ANDROID_HOME}/cmdline-tools && mv ${ANDROID_HOME}/cmdline-tools/cmdline-tools ${ANDROID_HOME}/cmdline-tools/latest && rm /tmp/android.zip
RUN yes | sdkmanager --licenses >/dev/null && sdkmanager 'platform-tools' 'platforms;android-36' 'build-tools;36.0.0'
WORKDIR /app
COPY package*.json ./
RUN npm ci
COPY . .
ARG VITE_API_BASE_URL
ENV VITE_API_BASE_URL=${VITE_API_BASE_URL}
RUN node -e "const fs=require('fs'); const u=new URL(process.env.VITE_API_BASE_URL); if(!['http:','https:'].includes(u.protocol)||u.username||u.password||u.pathname!=='/'||u.search||u.hash) throw Error('VITE_API_BASE_URL debe ser un origen HTTP(S)'); const p='capacitor.config.json'; const c=JSON.parse(fs.readFileSync(p)); c.server.hostname=u.hostname; c.server.androidScheme=u.protocol.slice(0,-1); fs.writeFileSync(p,JSON.stringify(c,null,2))"
RUN npm run build && npx cap sync android
RUN --mount=type=cache,target=/root/.gradle,sharing=locked \
    cd src-capacitor/android && sed -i 's/\r$//' gradlew && chmod +x gradlew \
    && sed -i 's/^networkTimeout=.*/networkTimeout=120000/' gradle/wrapper/gradle-wrapper.properties \
    && ./gradlew --no-daemon assembleDebug
RUN cp src-capacitor/android/app/build/outputs/apk/debug/app-debug.apk public/nomia-familiar-android.apk && cp public/nomia-familiar-android.apk dist/nomia-familiar-android.apk

FROM nginx:alpine
COPY nginx.conf /etc/nginx/conf.d/default.conf
COPY --from=build /app/dist /usr/share/nginx/html
COPY docker-entrypoint-apk.sh /docker-entrypoint.d/40-copy-apk.sh
RUN sed -i 's/\r$//' /docker-entrypoint.d/40-copy-apk.sh && chmod +x /docker-entrypoint.d/40-copy-apk.sh
