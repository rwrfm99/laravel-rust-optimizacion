# Economía Familiar — APK Android con Quasar y Capacitor

**Especificación de implementación para Codex**  
**Objetivo:** generar una APK instalable a partir del frontend existente e incorporar la sincronización bancaria autorizada mediante SMS de PAGOxMOVIL.  
**Plataforma inicial:** Android. **Entorno de desarrollo:** Windows / PowerShell.

## 1. Instrucciones generales para Codex

Trabaja sobre el repositorio existente; no crees un proyecto paralelo ni reescribas la aplicación. Revisa primero `README`, `package.json`, lockfiles, `quasar.config.*`, rutas, servicios HTTP, autenticación, migraciones y modelos de cuentas y movimientos. Identifica la versión real de Quasar, Capacitor, Node, Laravel y las convenciones del proyecto. Si existen archivos nativos, consérvalos. Usa Vue 3 + Quasar + JavaScript (sin introducir TypeScript). El código nativo puede ser Kotlin o Java según la configuración Android; se prefiere Kotlin si ya está soportado. Reutiliza el backend Laravel y la base de datos existente; no migres el motor de base de datos ni introduzcas Rust como dependencia obligatoria.

Implementa por fases y verifica cada una. No inventes formatos reales de PAGOxMOVIL ni credenciales, dominios, cuentas o identificadores. Si faltan muestras, crea fixtures claramente sintéticos y marca los parsers correspondientes como pendientes de validación; no actives el registro automático en producción para plantillas sin validar. No borres cambios del usuario, no publiques en tiendas, no firmes con claves de terceros y no modifiques servicios de producción sin autorización.

### Resultado requerido

- La SPA existente continúa funcionando sin cambios de comportamiento.
- APK de depuración instalable en Android, con la interfaz de la aplicación actual y conexión al backend.
- Módulo Android opcional y consentido para recibir SMS bancarios nuevos y, si se autoriza por separado, importar historial.
- Sincronización diferida cuando no exista Internet, con conciliación y deduplicación en el servidor.
- Documentación de compilación, pruebas, configuración y limitaciones. Entregar la ruta real de la APK generada y reportar las pruebas ejecutadas y pendientes.

## 2. Fase 1 — Preparar y generar la APK base

### 2.1 Requisitos de desarrollo

Instalar Android Studio desde https://developer.android.com/studio, Android SDK, Platform-Tools y las plataformas que exija la versión instalada de Capacitor. Usar el JDK y Gradle compatibles con esa versión; preferir el JDK incluido en Android Studio cuando proceda. No actualizar a ciegas todas las dependencias. Mantener las versiones mayores de `@capacitor/core`, `@capacitor/cli` y `@capacitor/android` compatibles entre sí y con Quasar.

Desde la raíz del frontend (ajustar la ruta al repositorio real):

```powershell
cd frontend
node -v
npm -v
java -version
npm ls quasar @quasar/app-vite @quasar/app-webpack
npx quasar info
```

Instalar las dependencias con el gestor y lockfile existentes (`npm ci` si existe un `package-lock.json` válido). Si todavía no existe `src-capacitor`, añadir el modo una sola vez:

```powershell
npx quasar mode add capacitor
```

Nombre provisional: `Economía Familiar`. Identificador provisional: `com.economiafamiliar.app`. Si el proyecto ya tiene nombre o identificador definitivo, conservarlo. El ID debe fijarse antes de distribuir la aplicación, porque cambiarlo crea una aplicación diferente.

Comprobar la configuración generada (`src-capacitor/capacitor.config.*`). No fijar manualmente `webDir` si Quasar ya lo administra. No utilizar `server.url` de desarrollo en la compilación de producción.

### 2.2 Primera ejecución y compilación

Con un emulador iniciado o teléfono con depuración USB habilitada:

```powershell
adb devices
npx quasar dev -m capacitor -T android
```

Si `adb` no está en PATH, usar el ejecutable del directorio `platform-tools` del SDK. Para el desarrollo en un teléfono físico, permitir el acceso al servidor de desarrollo desde la red local; `localhost` en el teléfono no es el PC. El emulador Android estándar puede acceder al host mediante `10.0.2.2` cuando proceda.

Compilar los recursos web y abrir Android Studio:

```powershell
npx quasar build -m capacitor -T android --ide
```

Alternativamente, ejecutar `npx quasar build -m capacitor -T android` según el flujo de la versión instalada. Confirmar que existe el proyecto Android, que Gradle sincroniza y que los recursos web se copiaron antes de generar el APK debug:

```powershell
Push-Location src-capacitor/android
.\gradlew.bat assembleDebug
Pop-Location
```

Ruta habitual (puede variar por flavors):

```text
frontend/src-capacitor/android/app/build/outputs/apk/debug/app-debug.apk
```

Verificar e instalar:

```powershell
$apk = 'src-capacitor/android/app/build/outputs/apk/debug/app-debug.apk'
Get-Item $apk
Get-FileHash $apk -Algorithm SHA256
adb install -r $apk
```

Si el comando falla, revisar el error real de Gradle, SDK, JDK o firma; no desactivar comprobaciones de seguridad. No desinstalar automáticamente una APK existente si hay conflicto de firma, pues puede causar pérdida de datos.

### 2.3 Conexión al backend

- Configurar la URL base del API por entorno utilizando las convenciones del frontend existente. Usar HTTPS válido en producción y no deshabilitar la validación TLS.
- Verificar el origen real de la WebView y ajustar CORS solo para orígenes necesarios; no habilitar comodines con credenciales.
- Mantener autenticación y permisos actuales. Probar login, logout, selección de vivienda, cuentas y movimientos en teléfono físico.
- Si se requiere un token persistente nativo para el worker, usar una credencial de dispositivo independiente, cifrada mediante una clave del Android Keystore. No reutilizar un token administrador ni incrustar secretos en JavaScript o APK.
- Adaptar barras de sistema, teclado, botón Atrás, áreas seguras, iconos y pantalla de inicio sin rediseñar la aplicación.

## 3. Fase 2 — Diseño del lector de PAGOxMOVIL

La APK es una aplicación híbrida: Vue/Quasar mantiene la interfaz; el plugin nativo Android realiza la captura autorizada y la sincronización en segundo plano. No necesita MacroDroid ni API privada de Transfermóvil.

```mermaid
flowchart TD
  A[SMS recibido en Android] --> B[BroadcastReceiver]
  B --> C{Consentimiento activo y remitente permitido}
  C -- No --> X[Descartar]
  C -- Sí --> D[Parser local: plantillas permitidas]
  D --> E{Operación financiera válida}
  E -- No --> X
  E -- Sí --> F[Cola local cifrada]
  F --> G[WorkManager: HTTPS con red disponible]
  G --> H[Laravel: autorización e idempotencia]
  H --> I[Conciliación y saldo informado]
  I --> J[Interfaz Quasar]
```

### 3.1 Organización orientativa

```text
frontend/
  src/
    services/banking-sms.js
    pages/...                         # reutilizar rutas existentes
  src-capacitor/
    capacitor.config.*
    android/app/src/main/
      AndroidManifest.xml
      java/<paquete-real>/
        MainActivity.java             # o .kt, según proyecto
        BankingSmsPlugin.kt
        BankingSmsReceiver.kt
        BankingSmsParser.kt
        BankingSmsStorage.kt
        BankingSmsWorker.kt
```

Adaptar nombres y carpetas al proyecto. Para Kotlin, verificar que Gradle ya lo soporte o añadir su configuración compatible. Usar AndroidX WorkManager y almacenamiento transaccional local (Room/SQLite con cifrado de datos sensibles mediante AES-GCM y clave en Android Keystore, o una solución equivalente auditada). SQLite por sí solo no cifra datos. No agregar dependencias abandonadas ni plugins SMS genéricos que expongan todo el buzón a JavaScript.

### 3.2 Permisos y consentimiento

Declarar solamente los permisos necesarios para la variante que incluya sincronización SMS:

```xml
<uses-permission android:name="android.permission.INTERNET" />
<uses-permission android:name="android.permission.RECEIVE_SMS" />
<!-- Solo si se implementa historial y se solicita por separado -->
<uses-permission android:name="android.permission.READ_SMS" />
```

`RECEIVE_SMS` y `READ_SMS` son permisos sensibles y restringidos: la declaración no garantiza que Android o el instalador permitan concederlos. Solicitar en tiempo de ejecución tras una explicación clara de qué se leerá y para qué. La app debe funcionar normalmente si se deniegan. No exigir ser la aplicación de SMS predeterminada, no solicitar `SEND_SMS` ni interceptar códigos OTP. Si el instalador o la política no permiten SMS, mantener importación manual y no intentar eludir restricciones.

El usuario debe activar expresamente la lectura de nuevos SMS; la importación histórica requiere otra acción y permiso. La sincronización automática de operaciones reconocidas debe ser configurable y comenzar desactivada hasta validar plantillas y cuentas. Al revocar consentimiento o cerrar sesión, detener recepción lógica y workers asociados, revocar token y eliminar datos locales pendientes según una política explícita. No transferir pendientes entre usuarios al cambiar de sesión.

### 3.3 Captura nativa

Registrar un receiver de manifiesto que reciba `android.provider.Telephony.SMS_RECEIVED`. Restringir el envío al permiso de sistema apropiado, por ejemplo:

```xml
<receiver
    android:name=".BankingSmsReceiver"
    android:exported="true"
    android:permission="android.permission.BROADCAST_SMS">
    <intent-filter>
        <action android:name="android.provider.Telephony.SMS_RECEIVED" />
    </intent-filter>
</receiver>
```

Situar dentro de `<application>`. No implementar `SMS_DELIVER` ni sustituir la app de mensajería. Confirmar en Android real que la entrega funciona con la versión objetivo y permisos concedidos.

Usar `Telephony.Sms.Intents.getMessagesFromIntent(intent)` para recuperar y recomponer SMS multipartes, verificando la consistencia del remitente. Comprobar primero consentimiento activo, usuario/dispositivo vinculados y acción correcta. Comparar el remitente normalizado (trim + comparación sin distinción de mayúsculas) exactamente con `PAGOxMOVIL`; no usar `contains`. El remitente es un filtro, no una prueba criptográfica de autenticidad. Nunca leer ni transmitir mensajes de otros remitentes. No guardar el texto completo ni imprimirlo en logcat. Solo aceptar plantillas financieras validadas; descartar mensajes de autenticación, claves, PIN, OTP, tarjetas completas y formatos no reconocidos. Realizar únicamente trabajo breve en `onReceive`; para persistencia breve usar `goAsync()` con finalización garantizada y delegar la red a WorkManager.

### 3.4 Contrato del plugin Capacitor

Implementar un plugin local anotado `@CapacitorPlugin(name = "BankingSms", ...)`, declarar aliases de permisos y registrar la clase en `MainActivity` conforme a la versión instalada de Capacitor (registrar antes de `super.onCreate` cuando corresponda). Usar callbacks de permiso documentados y exponer datos de estado, no acceso arbitrario al buzón.

| Método JS | Responsabilidad |
|---|---|
| `getStatus()` | Disponibilidad, permisos, consentimiento, pendientes y última sincronización |
| `requestReceivePermission()` | Solicitar permiso para nuevos SMS |
| `requestHistoryPermission()` | Solicitar permiso de historial por separado |
| `configure()` | Registrar configuración autorizada y vinculación del dispositivo |
| `setEnabled({ enabled })` | Activar o desactivar captura y sincronización |
| `importHistory({ from, to, limit })` | Importar operaciones reconocidas dentro de rango acotado, previa autorización |
| `syncNow()` | Solicitar procesamiento de la cola existente |
| `disconnect()` | Cancelar trabajos, limpiar datos locales y desconectar |

Bridge de ejemplo (`src/services/banking-sms.js`; adaptar importación y dependencias a la estructura Quasar):

```javascript
import { Capacitor, registerPlugin } from '@capacitor/core'

const plugin = registerPlugin('BankingSms')
export const isBankingSmsAvailable = () =>
  Capacitor.getPlatform() === 'android' &&
  Capacitor.isPluginAvailable('BankingSms')

export async function getBankingSmsStatus () {
  if (!isBankingSmsAvailable()) return { available: false }
  return plugin.getStatus()
}
```

No llamar al plugin en SPA, PWA o iOS. Mostrar importación manual de texto como alternativa. Los eventos nativos pueden refrescar la vista mientras está abierta, pero no deben ser requisito para el procesamiento de fondo.

### 3.5 Historial y operación sin conexión

Solo después de consentimiento específico, usar `ContentResolver` y `Telephony.Sms.Inbox` con proyección mínima (`_ID`, `ADDRESS`, `BODY`, `DATE`), selección parametrizada por remitente y rango de fechas. Procesar por lotes acotados y no copiar el buzón. Tener en cuenta que `DATE` es recepción del SMS, no necesariamente fecha de la operación. Mostrar un resumen y permitir confirmar la importación histórica.

Persistir localmente únicamente eventos normalizados, cifrados y asociados al dispositivo/usuario correspondiente. Usar UUID persistente por evento. Para WorkManager, pasar solo identificadores internos, no SMS ni tokens como `inputData`. Configurar `NetworkType.CONNECTED`, reintento exponencial y trabajos únicos por dispositivo; incluir recuperación de pendientes al abrir la app y evitar perder eventos si llegan varios SMS mientras el worker corre. Procesar 429/5xx/errores transitorios con reintento; 401/403 requieren nueva autorización; 422 se conserva como error revisable sin reintento infinito. Eliminar payload local tras confirmación durable del servidor, aplicando política de retención a fallidos. No prometer entrega inmediata: Doze, falta de red, restricciones del fabricante o detención forzada pueden retrasar o impedir captura/sincronización.

## 4. Fase 3 — Motor de interpretación financiera

Obtener muestras anonimizadas reales de PAGOxMOVIL (sin PIN, OTP, teléfonos, referencias reales ni números completos de tarjeta). Identificar variantes de BANDEC, BPA, BANMET y monedas según mensajes disponibles. No asumir que todos los bancos o tarjetas envían los mismos datos.

| Operación | Tratamiento |
|---|---|
| Consulta de saldo | Guardar snapshot; no generar ingreso ni gasto |
| Transferencia recibida/enviada | Entrada/salida pendiente de clasificación; detectar cuenta propia |
| Pago de servicio o compra | Gasto candidato, con categoría cuando sea fiable |
| Últimas operaciones | Desglosar registros e identificar duplicados; revisar si faltan referencias/fechas |
| Extracción de efectivo | Transferencia a monedero de efectivo si está configurado |
| Devolución o reverso | Vincular a operación original o dejar pendiente |
| Operación rechazada, OTP, PIN, autenticación | Descartar; nunca transmitir |
| Formato desconocido | No enviar ni actualizar saldos; mostrar estado genérico de formato no compatible |

Reglas: plantillas ancladas y versionadas por banco/operación, parseo decimal con `BigDecimal` en Android y `DECIMAL`/cadenas en API; no usar `float` para dinero. Normalizar monedas ISO 4217 cuando correspondan; conservar distinción de producto bancario y moneda. No convertir MLC a USD por suposición ni tratar moneda desconocida como CUP. Diferenciar importe, saldo disponible y contable. Separar fecha de operación y fecha de recepción; si el dato no existe, dejar `null`, no inventarlo. No deducir un movimiento de la diferencia entre saldos. Identificar cuenta por banco, moneda, terminación y cuentas autorizadas; si hay ambigüedad, revisión manual. No enviar texto crudo a IA ni servicios de terceros.

## 5. Fase 4 — Contrato API Laravel

Reutilizar endpoints existentes cuando proceda; rutas propuestas, no obligatorias:

| Método | Ruta | Función |
|---|---|---|
| POST | `/api/v1/banking/devices` | Vinculación autorizada y emisión de token limitado |
| DELETE | `/api/v1/banking/devices/{id}` | Revocar dispositivo |
| POST | `/api/v1/banking/sms/events` | Recibir eventos normalizados |
| GET | `/api/v1/banking/sms/imports` | Historial y estado de importación |
| POST | `/api/v1/banking/sms/imports/{id}/confirm` | Confirmar evento pendiente |

El token de sincronización debe ser revocable, con caducidad y capacidad exclusiva de ingestión (p. ej. `banking:sms:write`), asociado a usuario, dispositivo y cuentas autorizadas. Autenticación según el sistema existente (Sanctum si ya se usa), rate limiting, autorización por vivienda y cuenta, validación estricta y TLS. No confiar en un `user_id` o `household_id` aportado por el cliente. No permitir al dispositivo registrar datos de otra vivienda. Evitar logs del cuerpo de la petición y tokens en errores o analítica.

### Ejemplo de evento sintético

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

Para consulta de saldo usar `operation: balance_snapshot`, `amount: null`. Si no hay saldo, omitirlo o usar `null`. Respuesta ilustrativa HTTP 202:

```json
{
  "event_id": "32a13636-53ef-49d0-878f-c36cd4d9626b",
  "status": "pending_review"
}
```

Definir estados `accepted`, `pending_review`, `duplicate`, `rejected` y confirmación durable. Una repetición exacta debe devolver resultado idempotente; un UUID reutilizado con contenido diferente se rechaza. Validar que la versión de plantilla esté aprobada antes de automatizar registros.

### Persistencia y conciliación

Inspeccionar esquema actual y añadir únicamente tablas/campos que falten: dispositivos vinculados, autorizaciones, eventos de importación, referencias de origen de movimientos, snapshots de saldo y auditoría mínima. Usar transacciones e índices únicos para idempotencia por dispositivo/evento; para duplicados entre SMS históricos, SMS nuevos, correo, API y movimientos manuales, preferir referencias bancarias sólidas y usar coincidencias de importe, moneda, fecha y cuenta como candidatos para revisión, no como equivalencia garantizada. Dos compras reales pueden tener el mismo importe. Mantener trazabilidad de la fuente sin guardar el SMS original.

Los snapshots antiguos no deben sobrescribir un saldo más reciente. Mostrar fecha, fuente y etiqueta **Último saldo informado**, no saldo bancario en tiempo real. Registrar saldo y movimiento de forma atómica cuando proceda. Si las dos cuentas de una transferencia son propias, contabilizarla como movimiento interno, sin inflar ingresos/gastos. Usar el ciclo mensual y zona horaria de la vivienda existentes para mostrar movimientos; no reemplazar fechas desconocidas por una fecha de operación inventada.

## 6. Fase 5 — Pantalla de configuración Quasar

Agregar al módulo de cuentas bancarias existente una sección `Sincronización PAGOxMOVIL` para cuentas cubanas compatibles (según país de la cuenta, no exclusivamente el de la vivienda). Incluir:

- Explicación del acceso local y consentimiento; solicitar permisos solo tras interacción explícita.
- Cuentas elegibles (banco, moneda, últimos cuatro dígitos), selección y autorización por titular.
- Activar/desactivar lectura de mensajes nuevos; importar historial por separado y escoger rango.
- Opción de sincronizar cuando vuelva Internet, estado de permisos y conexión, cantidad de pendientes, fecha de último envío y último saldo informado.
- Revisar movimientos ambiguos, corregir asignación, confirmar o descartar; activar automatización únicamente para formatos comprobados.
- Desvincular dispositivo, revocar credencial y gestionar datos locales. Para navegador/iOS mostrar importación manual sin solicitar SMS.

No mostrar números completos de tarjeta ni tokens. Diferenciar estados de permisos y de sincronización: conceder permiso no significa que se haya recibido un SMS válido.

## 7. Pruebas y criterios de aceptación

Ejecutar pruebas unitarias del parser y del backend con fixtures sintéticos; usar pruebas de integración de Android/emulador y validar en un teléfono Android real con SMS bancarios autorizados y anonimizados. No utilizar credenciales ni datos reales en CI.

- [ ] SPA funciona y compila sin importar módulos nativos incompatibles.
- [ ] APK debug se genera y se instala; inicia sesión y consulta cuentas.
- [ ] Permiso denegado: interfaz funcional y alternativa manual.
- [ ] Sin consentimiento o tras revocación: no hay captura ni transmisión.
- [ ] SMS ajeno, OTP, PIN, autenticación y formato desconocido: no se almacenan ni envían.
- [ ] SMS multipartes: se recompone una sola operación reconocida.
- [ ] Consulta de saldo: solo snapshot; no modifica ingresos/gastos.
- [ ] Transferencia y pago válidos: importación correcta tras confirmación/autorización.
- [ ] Historial y recepción simultánea: no duplican operaciones.
- [ ] Dos operaciones reales con igual importe: no se fusionan indebidamente.
- [ ] Cuenta ambigua, moneda desconocida o vivienda no autorizada: no se actualizan cuentas erróneas.
- [ ] SMS antiguo: no sobreescribe saldo más reciente.
- [ ] Sin Internet: evento reconocido persiste cifrado; al reconectar se sincroniza.
- [ ] Reinicio, cierre normal, restricción de batería y detención forzada: documentar comportamiento real y recuperación.
- [ ] Reintentos 429/5xx y fallo de credencial: sin bucles infinitos ni pérdida silenciosa.
- [ ] Cambio de usuario y revocación: no hay fuga de pendientes.
- [ ] No hay SMS crudos, códigos, claves ni tokens en logs, backups o APK.

## 8. Distribución y firma

La APK debug es solo para pruebas. Para distribución, usar Android Studio: **Build > Generate Signed Bundle / APK**, seleccionar APK para instalación directa o AAB para Google Play, crear/utilizar una clave propia y protegerla fuera del repositorio. No incluir keystore, contraseñas ni tokens en Git. Revisar `versionCode`, `versionName`, SDK objetivo y firma. Mantener el mismo ID y clave para actualizaciones.

Google Play restringe los permisos SMS y contempla la gestión financiera basada en SMS como posible excepción, sujeta a declaración y aprobación caso por caso. Antes de publicar, preparar política de privacidad, formulario de permisos y Data Safety coherentes con el tratamiento real. Si no hay aprobación o disponibilidad del permiso, mantener una variante sin SMS y con importación manual; no tratar la instalación directa como garantía de acceso.

## 9. Orden de trabajo y entregables de Codex

1. Inspección del repositorio y compatibilidad; informar versiones reales y cambios previstos.
2. Compilar e instalar APK base, con login y acceso al backend.
3. Implementar plugin y permisos; comprobar recepción local con fixtures.
4. Implementar parser, cola cifrada y WorkManager.
5. Integrar Laravel, conciliación y UI Quasar.
6. Ejecutar pruebas, generar APK debug final y documentar resultados.

Entregar al finalizar: lista de archivos modificados, migraciones e instrucciones de ejecución, comandos exactos, ruta de APK y hash SHA-256, pruebas que pasaron/fallaron/no se ejecutaron, limitaciones reales de permisos, y ejemplos sintéticos. Si no es posible compilar por falta de Android SDK/JDK/dispositivo o acceso al repositorio, indicar el bloqueo concreto sin afirmar que la APK existe. No activar producción hasta disponer de muestras bancarias validadas.

## 10. Documentación oficial

Referencias verificadas para preparar esta especificación (consultar la versión correspondiente al proyecto):

- Quasar: [Preparación para Capacitor](https://quasar.dev/quasar-cli-vite/developing-capacitor-apps/preparation/), [versiones compatibles](https://quasar.dev/quasar-cli-vite/developing-capacitor-apps/capacitor-version-support/), [compilación](https://quasar.dev/quasar-cli-vite/developing-capacitor-apps/build-commands/), [configuración](https://quasar.dev/quasar-cli-vite/developing-capacitor-apps/configuring-capacitor/), [firma y distribución](https://quasar.dev/quasar-cli-vite/developing-capacitor-apps/publishing-to-store/).
- Capacitor: [código nativo local Android](https://capacitorjs.com/docs/v8/android/custom-code), [implementación de plugins](https://capacitorjs.com/docs/v8/plugins/tutorial/android-implementation). Usar el selector de versión cuando corresponda.
- Android: [compilación por línea de comandos](https://developer.android.com/build/building-cmdline), [ADB](https://developer.android.com/tools/adb), [permisos](https://developer.android.com/reference/android/Manifest.permission), [BroadcastReceiver](https://developer.android.com/develop/background-work/background-tasks/broadcasts), [WorkManager](https://developer.android.com/develop/background-work/background-tasks/persistent/getting-started/define-work).
- Google Play: [política de permisos SMS](https://support.google.com/googleplay/android-developer/answer/10208820), [declaración de permisos](https://support.google.com/googleplay/android-developer/answer/9214102).

---

**Alcance de este archivo:** especificación lista para pasar a Codex, no una APK ya compilada. El nombre de paquete, endpoints y esquema de archivos son propuestas que deben contrastarse con el repositorio. Los ejemplos de SMS/eventos son ficticios. La compilación y las pruebas de recepción en Android están pendientes de ejecución en el entorno del proyecto.
