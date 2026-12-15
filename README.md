# Laravel Rust + Vue + Quasar + PostgreSQL

Aplicación de finanzas por casa con inicio de sesión y administración de usuarios y roles. El backend usa Laravel Rust; el frontend separado usa Vue 3, Quasar y Vite. PostgreSQL se configura en `backend/.env`.

Laravel Rust está en beta y puede introducir cambios incompatibles antes de la versión 1.0. Requiere Rust 1.99 o superior, Node.js y PostgreSQL.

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

Una vez iniciada la sesión, un administrador puede crear casas, definir su moneda mediante un código de tres letras y asignar o retirar usuarios. Los administradores pueden ver todas las casas; los demás usuarios solo acceden a las asignadas. La comprobación se realiza en el servidor tanto para los movimientos como para los presupuestos.

Cada casa permite registrar ingresos y gastos manuales y establecer presupuestos mensuales por categoría. El balance comprende todos los movimientos registrados en la moneda de la casa; no hace conversiones. El gasto de un presupuesto incluye los movimientos de ese mes cuya categoría coincide exactamente, incluidas mayúsculas y espacios. Para cambiar el límite, vuelve a guardar el mismo mes y categoría. Los importes se guardan en unidades mínimas enteras, con dos decimales.

Las rutas de la API bajo `/api/houses` requieren una sesión. Incluyen listado y creación de casas, asignaciones en `/api/houses/{house}/memberships`, movimientos en `/api/houses/{house}/transactions` y presupuestos en `/api/houses/{house}/budgets`. La creación de casas y la administración de asignaciones están reservadas al administrador.

Esta es una primera etapa: todavía no incluye reconocimiento automático de pagos o comprobantes, integración con bancos, predicciones ni conexión con un servicio de IA. Antes de incorporar estos servicios hay que definir el proveedor, el mecanismo de autenticación y el alcance de los datos por casa. Tampoco dispone de edición o eliminación de movimientos, recuperación de contraseña ni permisos personalizados por rol.

La aplicación usa cookies de sesión, protección CSRF y limitación de intentos de inicio de sesión. En producción, publica el frontend y las rutas `/api` bajo el mismo origen mediante un proxy inverso, configura `APP_URL` con HTTPS y conserva una `APP_KEY` segura y estable; las cookies de sesión deben viajar solo por HTTPS. Los roles adicionales no definen permisos personalizados.

`backend/.env` apunta a la base PostgreSQL `laravel_rust_framework`, creada para Laravel Rust. Sus migraciones iniciales ya están aplicadas. La base anterior y sus tablas se conservan por separado. Para otra instalación, configura una base nueva en `DATABASE_URL` y ejecuta `cargo run -- migrate` desde `backend`.

El backend responde con 404 en `/` porque no tiene páginas ni rutas de negocio; abre el frontend en el puerto 5173. Tras modificar `backend/.env`, reinicia el servidor Rust para que lea la nueva configuración.

Documentación: https://laravel.com/rust/docs
