# Laravel Rust + Vue + Quasar + PostgreSQL

Aplicación de finanzas por casa con inicio de sesión y administración de usuarios y roles. El backend usa Laravel Rust; el frontend separado usa Vue 3, Quasar y Vite. PostgreSQL se configura en `backend/.env`.

Laravel Rust está en beta y puede introducir cambios incompatibles antes de la versión 1.0. Requiere Rust 1.99 o superior, Node.js y PostgreSQL.

## Ejecutar con Docker Compose

Instala Docker Desktop con Compose. Copia `.env.example` de la raíz a `.env` y configura:

- `PUBLIC_URL`: origen accesible desde el teléfono, por ejemplo `http://192.168.1.10:8080` con la IP LAN del equipo. No uses `localhost` ni `backend` para una APK instalada en otro dispositivo. El puerto debe coincidir con `WEB_PORT`. Para acceso público utiliza HTTPS con un proxy inverso y certificado válido.
- `POSTGRES_PASSWORD`: contraseña propia compuesta solo por letras y números, para que sea válida también en la URL de conexión. Cambiarla después de inicializar el volumen no cambia automáticamente la contraseña de PostgreSQL.
- `APP_KEY`: clave aleatoria y estable. En PowerShell puedes generar una con `$bytes = [byte[]]::new(32); [Security.Cryptography.RandomNumberGenerator]::Fill($bytes); 'base64:' + [Convert]::ToBase64String($bytes)` y copiar el resultado al `.env`. Consérvala entre reinicios y despliegues.
- `RUN_MIGRATIONS=1` ejecuta migraciones al arrancar el backend; `0` las omite. `RUN_SEEDERS=1` ejecuta el seeder predeterminado en cada arranque; `0` lo omite. En una base nueva activa las migraciones. El seeder actual crea un usuario de prueba y puede fallar o duplicar datos si se ejecuta repetidamente; déjalo en `0` salvo que lo necesites.

```powershell
Copy-Item .env.example .env
# Edita .env antes de continuar.
docker compose up --build -d
docker compose exec backend app admin:create
```

Abre la dirección `PUBLIC_URL` y usa el comando interactivo para crear el primer administrador. La web redirige `/api` al backend; la base de datos permanece en el volumen `postgres_data`.

Configura `BUILD_APK=true` en `.env` para compilar una APK **debug** junto con la web (es el valor predeterminado). La construcción descarga Android SDK y Gradle y puede tardar bastante. Al iniciar, el contenedor copia la APK a `frontend/public` y la ofrece desde la web. No está firmada para distribución de producción.

En Raspberry Pi u otro equipo donde no quieras compilar Android, configura `BUILD_APK=false` y ejecuta `docker compose up --build -d`. La web se compila sin Android SDK ni Gradle. Si quieres ofrecer una APK compilada en otro equipo, cópiala como `frontend/public/nomia-familiar-android.apk` y reinicia el frontend con `docker compose restart frontend`; si no existe, la descarga responderá con error 404. No uses `DOCKER_DEFAULT_PLATFORM=linux/amd64` para esta instalación ARM.

En la APK, la pantalla inicial solicita la dirección del servidor y la guarda en el dispositivo; se puede cambiar desde el botón **Servidor**. La API debe responder en `/api/session` y permitir el origen `http://localhost` de la app en CORS. Para servidores remotos, usa HTTPS y configura las cookies de sesión para solicitudes entre orígenes. En Docker, nginx reenvía `/api` al backend dentro de la red Docker, sin publicar el puerto 8000 en el host.

En Android, la app puede enviar un recordatorio local diario a las 20:00 para registrar gastos. Solicita permiso de notificaciones la primera vez; se puede activar o desactivar con el icono de campana. Al tocarlo, abre Movimientos. Android puede retrasar avisos durante restricciones de batería.

En **Bancos**, la APK incluye una consulta de saldo USSD de solo lectura. El usuario debe autenticar antes su banca móvil, conceder el permiso de llamada y usar como SIM predeterminada la línea registrada. La respuesta se muestra localmente y no se guarda ni se envía al backend.

Para detener los servicios usa `docker compose down`; el volumen de la base se conserva. `docker compose down -v` elimina también los datos y debe usarse solo si se desea borrar la base.

## Iniciar sin Docker

Antes de iniciar, aplica las migraciones y crea el primer administrador de forma interactiva:

```powershell
cd backend
cargo run -- migrate
cargo run -- admin:create
```

El comando solicita nombre, correo y contraseña sin mostrar la contraseña en pantalla. No hay una contraseña predeterminada. El comando solo crea el primer administrador; después, los administradores pueden crear cuentas desde el panel.

En una terminal:

```powershell
cd backend
cargo run
```

En otra terminal:

```powershell
cd frontend
npm.cmd install
npm.cmd run dev
```

El frontend estará en http://127.0.0.1:5173 y el backend en http://127.0.0.1:8000. Vite redirige las peticiones `/api` al backend. La ruta `/up` comprueba el estado del servidor.

En el menú superior derecho se puede iniciar y cerrar sesión. El rol `admin` da acceso a crear usuarios, crear roles y asignarlos; los demás roles sirven para identificar usuarios y no conceden permisos administrativos. Cada usuario tiene un solo rol. Un administrador no puede quitarse su propio rol desde el panel.

Una vez iniciada la sesión, un administrador puede crear casas eligiendo el país de residencia. Para España y Cuba la moneda local se determina automáticamente (EUR y CUP); para el resto se elige entre las monedas registradas en el nomenclador. En **Usuarios y roles → Acceso por casa** puede asignar o retirar usuarios de cada casa. Los administradores pueden ver todas las casas; los demás usuarios solo acceden a las asignadas. La comprobación se realiza en el servidor tanto para los movimientos como para los presupuestos.

Cada casa permite registrar ingresos y gastos manuales y establecer presupuestos mensuales por categoría. El balance y los presupuestos se expresan en la moneda base de la casa. Los importes se guardan en unidades mínimas enteras, con dos decimales.

En **Casas → Monedas y tasas de cambio**, un administrador puede habilitar el modo multimoneda y seleccionar entre las monedas registradas en el nomenclador. Introduce manualmente cada tasa con su fecha de vigencia como unidades de moneda base por una unidad extranjera, o pulsa **Consultar tasa de referencia** para obtener una sugerencia: elTOQUE (tasas referenciales del mercado informal, para casas en Cuba con base CUP y moneda secundaria USD o EUR) o Frankfurter (tasas de referencia para el resto de casas). La sugerencia muestra su fuente y fecha, y solo se guarda al confirmar; el uso de elTOQUE requiere configurar `ELTOQUE_API_KEY` en `backend/.env` (la clave se solicita en [tasas-token.eltoque.com](https://tasas-token.eltoque.com/)). Los movimientos conservan el importe original, su conversión a moneda base y las equivalencias disponibles al registrarlos. Cambiar una tasa no modifica los históricos; al editar un importe o fecha, la aplicación solicita confirmar el recálculo. Si falta una tasa histórica, no se muestra un total secundario incompleto. Los movimientos anteriores a esta función se consideran en la moneda base actual de su casa; no se inventan equivalencias históricas. Préstamos, deudas y financiamientos mantienen sus operaciones en la moneda base.

En **Presupuestos**, selecciona el mes del plan y pulsa **Añadir límite**. Puedes elegir cualquier categoría de gastos del catálogo o usar el botón junto a una categoría con gastos o conceptos previstos. La barra compara el gasto registrado en esa casa, mes y categoría con su límite. El lápiz permite actualizarlo. Cada categoría tiene un único límite mensual.

Al añadir o editar un concepto del plan, puedes elegir una categoría de ingresos o gastos según el tipo. El nombre sugerido se puede sustituir por un elemento del catálogo o por texto libre. La reserva de ahorro no lleva categoría. Los conceptos anteriores conservan su nombre y siguen sumando en el plan aunque no tengan categoría. Solo los gastos previstos con categoría aparecen en el desglose por categoría. Para guardar esta asociación en una instalación existente, aplica la migración con `cargo run -- migrate` desde `backend`.

El resumen incluye un plan familiar independiente de los movimientos reales. Para cada casa y mes se pueden registrar conceptos de ingresos, manutención, deuda, envíos, otros gastos y reserva de ahorro. El total previsto de gastos no incluye la reserva; el ingreso objetivo suma gastos y reserva; y el balance libre resta ambos de los ingresos previstos. El gráfico de destino mensual agrupa esos conceptos. El gráfico anual muestra cada mes guardado por separado; los meses sin plan no se consideran cero y el total de reservas solo incluye meses planificados. La reserva acumulada es prevista, no ahorro efectivo. Los límites existentes por categoría son independientes del plan y no se agregan de nuevo para evitar duplicidades. Los importes de la hoja de ejemplo no se importan automáticamente.

El menú lateral organiza resumen, movimientos, presupuestos, préstamos realizados, deudas, financiamientos y casas. Los administradores disponen además de usuarios y roles y del módulo de nomencladores. Las categorías, elementos, 249 países y 18 monedas de las más usadas se guardan en PostgreSQL. Desde Nomencladores se pueden añadir categorías, elementos y monedas, y corregir nombres de países y monedas. Para usar una moneda nueva en casas y tasas, añádela primero en **Nomencladores → Monedas**. Los nombres y claves de categorías y elementos existentes no se editan ni eliminan todavía para proteger el historial y los presupuestos; los códigos de países y monedas tampoco se cambian. La migración incorpora las categorías históricas al catálogo y los nuevos movimientos y presupuestos deben usar una categoría registrada.

**Deudas** muestra lo que la casa debe pagar. Para anotar un saldo pendiente anterior, usa **Registrar deuda**. Solo se registra el saldo inicial. Si acabas de recibir dinero prestado y quieres reflejar la entrada de dinero, elige **Movimientos → Registrar movimiento → Ingreso** y marca **Es un préstamo recibido**. Usa una sola de estas opciones para cada deuda.

Al registrar un abono desde Deudas, el saldo disminuye y se guarda un gasto en **Finanzas y obligaciones → Pago de deudas**. Evita registrar el mismo gasto por separado. La vista muestra el historial y avisa desde siete días antes del vencimiento mientras quede saldo. Puedes editar el acreedor, el vencimiento y las notas. Los movimientos vinculados quedan protegidos mientras se mantiene el seguimiento. Si eliminas la deuda, se elimina su historial de abonos y se conservan los movimientos, que vuelven a ser editables.

Para habilitar Deudas en otra instalación, ejecuta `cargo run -- migrate` desde `backend` antes de iniciar el servidor actualizado. La API usa `/api/houses/{house}/debts` para crear y consultar, `/api/houses/{house}/debts/{debt}` para editar y eliminar, y `/api/houses/{house}/debts/{debt}/payments` para registrar abonos.

En **Financiamientos** puedes registrar una compra o un servicio adquirido a crédito, su proveedor, categoría, elemento y total a pagar, incluidos los intereses y comisiones conocidos. El importe financiado representa una obligación pendiente y no crea un ingreso. Cuando registras una cuota pagada, se crea un único gasto real en la categoría y el elemento seleccionados y se reduce el saldo pendiente. La cuota mensual se incluye automáticamente como previsión en el presupuesto y el plan anual, sin generar pagos ni movimientos: se estima que comienza en el mes de adquisición y las cuotas futuras se ajustan al saldo realmente pendiente. Revisa si ya existe un concepto manual para la misma cuota y elimínalo para evitar duplicar la previsión. Evita registrar de nuevo el mismo pago en Movimientos. Los registros y pagos pertenecen a la casa seleccionada. Los pagos se pueden corregir o eliminar desde el propio financiamiento; para editar o eliminar un financiamiento primero deben eliminarse sus pagos.

Para habilitar este módulo, aplica las migraciones con `cargo run -- migrate` desde `backend` y reinicia el servidor actualizado. La API utiliza `/api/houses/{house}/financings` y `/api/houses/{house}/financings/{financing}/payments`; los pagos se gestionan en ese recurso y sus movimientos vinculados se protegen frente a cambios directos.

Un administrador puede editar los habitantes, el país, la localidad y, opcionalmente, un punto en el mapa de una casa. La geolocalización del dispositivo solo se solicita al pulsar el botón correspondiente y requiere permiso del navegador. Al abrir el mapa, el navegador solicita imágenes a OpenStreetMap y comparte con ese servicio la zona visualizada y su dirección IP. Las coordenadas de la casa solo se guardan al pulsar «Guardar datos». El servicio público de mapas se rige por la [política de uso de OpenStreetMap](https://operations.osmfoundation.org/policies/tiles/); para despliegues con tráfico considerable configura un proveedor apropiado. En producción la geolocalización requiere un contexto seguro, normalmente HTTPS.

El mapa permite buscar ciudades, calles y barrios al pulsar «Buscar». La consulta y la dirección IP se envían al proveedor de búsqueda: por defecto, [Photon de Komoot](https://github.com/komoot/photon#demo-server), un servicio de demostración para consultas muy ocasionales y sin garantía de disponibilidad. El punto también se puede seleccionar manualmente. Para configurar una instancia propia u otro servicio compatible con la API de Photon, define `VITE_GEOCODER_URL` con su URL HTTPS antes de iniciar o compilar el frontend; esa variable es pública y no debe contener credenciales. Para producción con más tráfico utiliza un servicio adecuado a su volumen.

Para casas en España con habitantes indicados, el panel ofrece una referencia mensual de electricidad: habitantes × 1.546 kWh/persona/año ÷ 12, a partir del [indicador residencial español del IDAE de 2024](https://idae.es/sites/default/files/estudios_informes_y_estadisticas/Ficha_sintesis_EE_2024_131126_accesibilidad_vf.pdf#page=5). Se trata de una extrapolación nacional simple, no de una medición ni de una estimación calibrada por ciudad, clima o vivienda. El usuario puede introducir el precio por kWh y otros cargos mensuales para obtener un coste orientativo en la moneda de la casa; impuestos, potencia, tramos y cargos no se calculan automáticamente. Esta referencia no registra gastos ni presupuestos.

En **Movimientos**, la descripción se completa con el tipo, la categoría y el elemento. Para un gasto, el formulario busca un único concepto previsto con el nombre del elemento en la misma casa, mes y categoría. Si no lo encuentra, sugiere el límite mensual de la categoría o, si falta ese límite, un concepto previsto único con el nombre de la categoría. Revisa el importe real antes de guardar. Puedes editar ambos campos y recuperar las sugerencias desde el formulario. Desde el historial puedes editar o eliminar movimientos de las casas a las que tienes acceso. La eliminación requiere confirmación.

Las rutas de la API bajo `/api/houses` requieren una sesión. Incluyen listado y creación de casas, asignaciones en `/api/houses/{house}/memberships`, movimientos en `/api/houses/{house}/transactions` y presupuestos en `/api/houses/{house}/budgets`. Para editar o eliminar un movimiento usa `PUT` o `DELETE` en `/api/houses/{house}/transactions/{transaction}`. La creación de casas y la administración de asignaciones están reservadas al administrador.

El catálogo se obtiene desde `GET /api/catalog`, los países desde `GET /api/countries` y los datos de una casa se actualizan con `PUT /api/houses/{house}/profile` (solo administradores). La creación de categorías y elementos y la edición de nombres de países también requieren rol administrador. Para comprobar la búsqueda y el cálculo orientativo ejecuta `node --test tests/*.test.js` desde `frontend`; para las pruebas de la API ejecuta `cargo test` desde `backend`.

Esta primera etapa todavía no incluye reconocimiento automático de pagos o comprobantes, integración con bancos, predicciones ni conexión con un servicio de IA. Antes de incorporar estos servicios hay que definir el proveedor, el mecanismo de autenticación y el alcance de los datos por casa. Tampoco dispone de recuperación de contraseña ni permisos personalizados por rol.

La aplicación usa cookies de sesión, protección CSRF y limitación de intentos de inicio de sesión. En producción, publica el frontend y las rutas `/api` bajo el mismo origen mediante un proxy inverso, configura `APP_URL` con HTTPS y conserva una `APP_KEY` segura y estable; las cookies de sesión deben viajar solo por HTTPS. Los roles adicionales no definen permisos personalizados.

`backend/.env` apunta a la base PostgreSQL `laravel_rust_framework`, creada para Laravel Rust. Sus migraciones iniciales ya están aplicadas. La base anterior y sus tablas se conservan por separado. Para otra instalación, configura una base nueva en `DATABASE_URL` y ejecuta `cargo run -- migrate` desde `backend`.

El backend responde con 404 en `/` porque no tiene páginas ni rutas de negocio; abre el frontend en el puerto 5173. Tras modificar `backend/.env`, reinicia el servidor Rust para que lea la nueva configuración.

## Salvas y restauración

Las salvas contienen información sensible de todas las casas. La restauración está desactivada por defecto; para habilitarla, configura `BACKUP_RESTORE_DEDICATED_DATABASE=true` en el entorno del backend únicamente si `DATABASE_URL` apunta a una base dedicada exclusivamente a esta aplicación. Con Docker Compose, define la variable en el archivo `.env` del despliegue y reconstruye el backend. El backend requiere las herramientas `pg_dump`, `pg_restore` y `psql` compatibles con la versión de PostgreSQL.

Restaurar elimina los datos actuales de todas las casas. Antes de hacerlo, detén las escrituras de todos los usuarios y servicios, guarda una salva actual y selecciona únicamente un archivo de confianza: PostgreSQL ejecuta instrucciones incluidas en la salva. Las sesiones pueden dejar de ser válidas. El límite del archivo es de 256 MiB; los demás proxies del despliegue también deben permitir ese tamaño y una operación prolongada.

## Aplicación Android

La SPA también se distribuye como app Android híbrida (Capacitor 8) con una sección **Bancos** para sincronizar operaciones reconocidas por SMS de PAGOxMOVIL, siempre pendientes de revisión manual. Aplica la migración con `cargo run -- migrate` y compila la APK con `npm.cmd run android:apk` desde `frontend`. Documentación de compilación, pruebas, configuración y limitaciones: [APK_ANDROID.md](APK_ANDROID.md).

Documentación: https://laravel.com/rust/docs
