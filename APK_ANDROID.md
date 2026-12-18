# APK Android — Economía Familiar (Capacitor 8 + PAGOxMOVIL)

Documentación de compilación, pruebas, configuración y limitaciones de la app
Android híbrida. La especificación original está en
`GUIA_APK_CAPACITOR_PAGOXMOVIL.md`; este archivo describe lo implementado y
cómo reproducirlo.

## 1. Resumen de la implementación

- El frontend existente (Vue 3 + Quasar con Vite) **no se migró a Quasar CLI**
  porque el proyecto usa `@quasar/vite-plugin` con Vite directo. Capacitor se
  integró sobre la salida de `vite build` (`frontend/dist`), conservando la
  SPA web tal cual. El proyecto nativo vive en
  `frontend/src-capacitor/android` (ruta esperada por la guía).
- Identificador de app: `com.economiafamiliar.app`. Nombre: `Economía Familiar`.
  El ID queda fijado antes de distribuir: cambiarlo crea una aplicación distinta.
- Plugin nativo `BankingSms` (Java, el lenguaje de la plantilla generada):
  receiver de SMS, parser de plantillas, cola local cifrada (AES-GCM con clave
  del Android Keystore) y worker de sincronización (WorkManager).
- Backend Laravel Rust: dispositivos vinculados, ingesta de eventos SMS con
  idempotencia, snapshots de saldo informado, revisión (confirmar/descartar) y
  auditoría. Autenticación del worker con token de dispositivo (bearer) y
  límite de peticiones.
- Nueva sección **Bancos** en la navegación (revisión de eventos, saldos,
  vinculación de dispositivos desde Android).

### Archivos principales añadidos o modificados

```text
frontend/
  capacitor.config.json                  # Capacitor (webDir: dist, android.path)
  package.json                           # scripts android:sync / android:open / android:apk, dev:lan
  src/App.vue                            # sección Bancos, base de API opcional, limpieza al cerrar sesión
  src/Banking.vue                        # UI de Sincronización PAGOxMOVIL
  src/bankingFormat.js                   # helpers puros (etiquetas, importes, fechas)
  src/services/banking-sms.js            # puente al plugin nativo
  tests/bankingFormat.test.js            # pruebas unitarias (node --test)
  src-capacitor/android/                 # proyecto Android generado (versionado)
    app/src/main/AndroidManifest.xml     # permisos SMS, receiver, cleartext (debug)
    app/src/main/java/com/economiafamiliar/app/MainActivity.java
    app/src/main/java/com/economiafamiliar/app/banking/
      BankingSmsPlugin.java              # plugin Capacitor
      BankingSmsReceiver.java            # BroadcastReceiver de SMS_RECEIVED
      BankingSmsParser.java              # plantillas demo-1 (SINTÉTICAS)
      BankingSmsStorage.java             # cola SQLite cifrada
      BankingSmsCrypto.java              # AES-GCM + Android Keystore
      BankingSmsWorker.java              # WorkManager → API
      BankingSmsEventJson.java           # evento normalizado
    app/src/test/java/.../BankingSmsParserTest.java   # pruebas del parser (JVM)
    build.gradle                         # espejo de Google Maven (red restringida) + work-runtime
backend/
  Cargo.toml                             # sha2, hex
  database/migrations/2026_12_17_100000_create_banking_sms.rs
  src/models/banking.rs
  src/models/mod.rs
  src/http/guards.rs                     # RequestGuard de token de dispositivo
  src/http/mod.rs
  src/http/handlers/banking_devices.rs
  src/http/handlers/banking_sms_events.rs
  src/http/handlers/banking_event_reviews.rs
  src/http/handlers/banking_balances.rs
  src/http/handlers/mod.rs
  src/routes/web.rs
  tests/banking.rs                       # 12 pruebas de feature
```

## 2. Requisitos y entorno de esta máquina

| Herramienta | Versión / estado |
| --- | --- |
| Node.js | v24.20.0 (npm 12.0.2) |
| JDK Gradle | Temurin 21.0.13 en `C:\Users\pedrom\.jdks\temurin-21`, fijado en `~\.gradle\gradle.properties` (`org.gradle.java.home`). Capacitor 8 recomienda JDK 21; el JDK del sistema (17) sigue disponible para otras tareas. |
| Android SDK | `%LOCALAPPDATA%\Android\Sdk` (platform `android-36`, build-tools `36.0.0`, platform-tools). `src-capacitor/android/local.properties` apunta al SDK (no se commitea). |
| Gradle | 8.14.3 (wrapper del proyecto) + AGP 8.13.0 (plantilla Capacitor 8.7.1) |
| Rust | 1.100.1 (backend Laravel Rust 0.3) |
| Dispositivo de prueba | Samsung SM-A366U, Android 16 (API 36), depuración USB |

**Red restringida:** `dl.google.com`/`maven.google.com` devuelven 404 desde
esta red. Se configuró el espejo público `https://maven.aliyun.com/repository/google`
como *respaldo* (google() y mavenCentral() siguen siendo primarios) en
`frontend/src-capacitor/android/build.gradle` y en el script de inicialización
`~\.gradle\init.d\google-maven-mirror.gradle` (este último fija además
`buildToolsVersion = "36.0.0"`, la única revisión instalada). En una red con
acceso directo a Google Maven pueden eliminarse ambos.

## 3. Compilación

```powershell
# 1) Base de datos (aplica la migración bancaria, aditiva)
cd backend
cargo run -- migrate

# 2) APK debug (compila la SPA, sincroniza y construye)
cd ..\frontend
npm.cmd install
npm.cmd run android:apk
```

Equivalente manual:

```powershell
cd frontend
npm.cmd run build          # vite build → dist/
npx cap sync android       # copia dist al proyecto nativo
cd src-capacitor\android
.\gradlew.bat assembleDebug
```

Ruta de la APK (sin flavors):

```text
frontend\src-capacitor\android\app\build\outputs\apk\debug\app-debug.apk
```

APK debug generada y verificada el 2026-12-17 (reproducible con los comandos
de esta sección):

```text
SHA-256: 98D13EABBBFE28388E9D5893CD688295F66AEBA368D143ED1F22FD44553AB545
```

Verificación e instalación (teléfono con depuración USB o emulador):

```powershell
$apk = 'frontend\src-capacitor\android\app\build\outputs\apk\debug\app-debug.apk'
Get-FileHash $apk -Algorithm SHA256
adb install -r $apk
```

No se desinstala ninguna APK existente ante conflicto de firma (puede causar
pérdida de datos); revise el error real de Gradle/SDK/JDK/firma.

### Conexión al backend desde la APK

La app híbrida necesita saber a dónde llamar. Hay dos modos:

1. **Modo desarrollo (recomendado para la APK debug):** la WebView carga el
   servidor de desarrollo de Vite, de modo que `/api` es same-origin (proxy de
   Vite) y las cookies de sesión funcionan sin CORS.
   - En el PC: `npm.cmd run dev:lan` (expone Vite en la red local).
   - Añada temporalmente `server` a `frontend/capacitor.config.json` con la IP
     LAN del PC (no la commitea; cambia según la red):
     ```json
     "server": { "url": "http://IP-DE-SU-PC:5173" }
     ```
   - recompiles (`npm.cmd run android:apk`). El emulador estándar usa
     `http://10.0.2.2:5173`.
   - El worker nativo recibe esta misma URL (`window.location.origin`) al
     vincular el dispositivo.
2. **Modo independiente (frontend empaquetado):** quite `server.url` de
   `frontend/capacitor.config.json`; el build incluye el frontend y solo llama
   al backend. Configure `VITE_API_BASE_URL` con la URL de la API y
   `server.hostname` con el host de esa API. En una red local con HTTP, use el
   mismo host en ambos para que el navegador de Android comparta la sesión; el
   backend debe permitir el origen de la app en CORS. Para una API pública,
   use HTTPS válido. Si la app y la API están en sitios distintos, configure
   `SESSION_SAME_SITE=none` en el backend. El token CSRF se obtiene desde
   `/api/session`.

## 4. Sincronización PAGOxMOVIL

### Flujo

1. Inicie sesión y entre en **Bancos**. La vinculación solo se ofrece en la
   app Android.
2. **Vincular dispositivo**: elige casa y nombre; el backend emite un token
   limitado (`banking:sms:write`, caduca a los 90 días, revocable). El token se
   guarda cifrado en el dispositivo (Keystore) y nunca se muestra en pantalla.
3. Conceda el permiso **SMS nuevos** (tiempo de ejecución, tras la explicación
   de la UI). La lectura comienza **desactivada**: actívela con el interruptor
   «Leer mensajes nuevos».
4. Opcional e independiente: **Importar historial** (requiere el permiso
   `READ_SMS` solicitado aparte, rango de fechas y límite ≤ 500 mensajes).
5. Los SMS de PAGOxMOVIL reconocidos se normalizan, se encolan cifrados y se
   envían por HTTPS cuando hay red (WorkManager, `NetworkType.CONNECTED`,
   backoff exponencial). El servidor devuelve `202 pending_review`: **ninguna
   operación se registra automáticamente**; revísela en **Bancos** para
   confirmar (crea el movimiento) o descartar (queda auditado).
6. **Desconectar** revoca la credencial en el servidor, cancela los trabajos y
   borra la cola local. Cerrar sesión detiene la captura y limpia los
   pendientes locales (`disconnect`); la revocación de dispositivos queda en
   Bancos.

### Permisos y consentimiento

- `RECEIVE_SMS` y `READ_SMS` son sensibles y restringidos: declararlos no
  garantiza que el instalador o la política los concedan. Si se deniegan, la
  app funciona con importación manual (sección Movimientos).
- No se exige ser la app de SMS predeterminada, no se solicita `SEND_SMS` ni
  se interceptan OTP. Los mensajes con claves, PIN, OTP, tokens o tarjetas
  completas se descartan sin almacenar ni transmitir.
- Solo se procesa el remitente exacto `PAGOxMOVIL` (trim, sin distinción de
  mayúsculas); nunca se lee ni transmite el resto del buzón.
- La entrega del broadcast `SMS_RECEIVED` y la ejecución en segundo plano pueden
  verse limitadas por Doze, restricciones del fabricante o versiones de
  Android; la importación de historial es la alternativa cuando la captura
  automática no está disponible.

### Plantillas (estado: pendientes de validación)

Las plantillas `demo-1` del parser son **sintéticas**: no hay muestras reales
anonimizadas de PAGOxMOVIL todavía. El parser solo acepta plantillas ancladas
(versionadas) y descarta cualquier otro formato; el servidor rechaza versiones
de plantilla no reconocidas. Antes de producir: obtener muestras reales
anonimizadas (sin PIN/OTP/tarjetas completas), identificar variantes BANDEC,
BPA, BANMET y monedas, ampliar `BankingSmsParser` y `TEMPLATE_VERSIONS`, y
validar con pruebas en dispositivo real. Nunca activar registro automático con
plantillas sin validar.

Ejemplo de evento sintético (ingesta `POST /api/banking/sms/events`):

```json
{
  "event_id": "32a13636-53ef-49d0-878f-c36cd4d9626b",
  "provider": "PAGOxMOVIL",
  "source": "android_sms",
  "bank_code": "BANDEC",
  "card_last4": "4582",
  "currency": "CUP",
  "operation": "transfer_received",
  "amount": "5000.00",
  "available_balance": "28500.00",
  "external_reference": null,
  "occurred_at": null,
  "sms_received_at": "2026-12-17T13:00:00-05:00",
  "template_version": "demo-1"
}
```

Respuesta `202`: `{ "event_id": "...", "status": "pending_review" }`.
Estados: `accepted` (snapshot guardado), `pending_review` (espera revisión),
`duplicate` (repetición exacta idempotente), `rejected` (UUID reutilizado con
contenido distinto). Un UUID reutilizado con contenido diferente se rechaza.
Operaciones distintas con importe/moneda/banco iguales dentro de 48 h se marcan
«Posible operación duplicada» para revisión, sin fusionarse nunca.

### API (rutas adaptadas al prefijo existente `/api`)

| Método | Ruta | Función | Auth |
| --- | --- | --- | --- |
| GET/POST | `/api/banking/devices` | Listar / vincular dispositivos | sesión |
| DELETE | `/api/banking/devices/{id}` | Revocar dispositivo | sesión |
| GET | `/api/banking/sms/events` | Eventos a revisar | sesión |
| GET | `/api/banking/sms/balances` | Último saldo informado | sesión |
| POST | `/api/banking/sms/events/{id}/confirm` | Confirmar → crea movimiento | sesión |
| POST | `/api/banking/sms/events/{id}/dismiss` | Descartar (audita) | sesión |
| POST | `/api/banking/sms/events` | Ingesta de eventos | token de dispositivo (bearer), 60/min |

El token de dispositivo se emite una sola vez, se guarda como hash SHA-256,
caduca y solo permite ingestión (`banking:sms:write`). El dispositivo solo
puede registrar eventos de la casa autorizada al vincularse; no confía en
`user_id`/`house_id` del cliente. Los importes viajan como cadenas decimales y
se guardan en unidades mínimas enteras (sin flotantes). Los snapshots antiguos
no sobrescriben un saldo más reciente; se muestra «Último saldo informado» con
fecha y fuente, nunca como saldo bancario en tiempo real.

## 5. Pruebas

Ejecutadas en esta máquina (2026-12-17):

- **Backend (`cargo test`)**: 42 pruebas, todas pasan, incluidas 12 nuevas en
  `tests/banking.rs` (vinculación y acceso por casa, token revocado/caducado,
  ingesta idempotente, rechazo de UUID reutilizado, snapshots y saldo más
  reciente, monedas/plantillas/operaciones/importes inválidos, confirmación →
  movimiento en la casa correcta, descarte auditado, aislamiento entre usuarios,
  rate limit, posibles duplicados).
- **Frontend (`node --test tests/*.test.js`)**: 39 pruebas, todas pasan
  (incluidas 5 de `bankingFormat`).
- **Parser (`gradlew testDebugUnitTest`)**: 9 pruebas JVM con fixtures
  sintéticos (plantillas, OTP/PIN/claves descartados, remitente exacto,
  decimales, formato desconocido).
- **Compilación**: `vite build` correcto; `gradlew assembleDebug` correcto.
- **Instalación en dispositivo real** (Samsung SM-A366U, Android 16): la APK
  se instaló (`adb install -r`), arrancó sin fallos, la actividad quedó en
  primer plano, la UI renderizó y el logcat confirmó el registro del plugin
  (`Capacitor: Registering plugin instance: BankingSms`) sin errores de
  JavaScript ni de áreas seguras.
- **Flujo de desarrollo LAN**: backend en el PC + `vite --host 0.0.0.0`;
  `http://IP-LAN:5173/api/session` respondió `{"user":null}` a través del
  proxy de Vite (la ruta que usa la WebView con `server.url`).

Pendientes de ejecución (requieren muestras reales o intervención manual):

- Recepción real de SMS PAGOxMOVIL en teléfono (plantillas sintéticas: validar
  entrega del broadcast en Android 16 y restricciones del fabricante).
- Prueba end-to-end en dispositivo con backend alcanzable (login, cuentas,
  movimientos) y con `server.url`/`VITE_API_BASE_URL` configurados.
- Comportamiento bajo Doze, cierre de batería y detención forzada del proceso.
- Pruebas de accesibilidad/navegación por teclado en la nueva sección.

## 6. Instalación en el dispositivo de prueba

```powershell
$adb = "$env:LOCALAPPDATA\Android\Sdk\platform-tools\adb.exe"
$apk = 'frontend\src-capacitor\android\app\build\outputs\apk\debug\app-debug.apk'
& $adb install -r $apk
& $adb shell monkey -p com.economiafamiliar.app -c android.intent.category.LAUNCHER 1
& $adb logcat -d -s AndroidRuntime:E Capacitor/Bridge:* *:S
```

## 7. Distribución y firma (futuro)

La APK debug es solo para pruebas. Para distribuir: **Build > Generate Signed
Bundle / APK** en Android Studio (o `gradlew assembleRelease` con signing),
clave propia protegida fuera del repositorio (nunca commitear keystore ni
contraseñas), mismo ID y clave para actualizaciones. Google Play restringe los
permisos SMS y trata la gestión financiera basada en SMS como posible excepción
sujeta a aprobación caso por caso: prepare política de privacidad, formulario
de permisos y Data Safety coherentes con el tratamiento real; si no hay
aprobación, mantenga la variante sin SMS con importación manual.

## 8. Limitaciones conocidas

- Plantillas `demo-1` sintéticas, pendientes de validación con datos reales;
  no hay registro automático en producción.
- `READ_SMS`/`RECEIVE_SMS` pueden ser bloqueados por el instalador o la
  política; la app degrada a importación manual.
- La captura/sincronización puede retrasarse (Doze, fabricante, sin red); no se
  promete entrega inmediata.
- Eventos rechazados con 422 se conservan localmente como error revisable
  (contador `failedCount` en el estado del plugin) sin reintentos infinitos.
- Los dispositivos caducan a los 90 días; la UI permite volver a vincular.
- La APK debug permite cleartext HTTP para el backend local; la distribución
  exige HTTPS y retirar `usesCleartextTraffic`.
- El icono de la app es el predeterminado de Capacitor; sustitúyalo con el logo
  institucional antes de distribuir (`app/src/main/res/mipmap-*`).
- En modo recursos empaquetados con backend HTTP en LAN, las cookies de sesión
  del WebView no cruzan de origen: use el modo desarrollo (servidor same-origin)
  o backend HTTPS mismo origen/CORS explícito con credenciales.
nomia-familiar-android.apk