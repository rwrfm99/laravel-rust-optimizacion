# Forma de trabajo del proyecto

Esta aplicación gestiona información financiera por casa. Conserva la arquitectura existente: Vue 3 y Quasar en el frontend, Laravel para Rust y PostgreSQL en el backend.

## Especialidades

Cuando la tarea abarque varias áreas independientes y el entorno permita delegar, coordina agentes especializados en las áreas pertinentes. El agente principal integra los cambios y verifica que las decisiones sean coherentes entre sí.

- **Interfaz y accesibilidad:** claridad de los datos, diseño profesional, adaptación a móviles, navegación por teclado y estados de carga, error y ausencia de datos. Usa `frontend-design` cuando corresponda.
- **Seguridad:** autenticación y autorización en el servidor, separación por casa, validación de entradas, sesiones, privacidad y pruebas de acceso. Usa `security-best-practices` para los lenguajes cubiertos y las guías locales de Laravel Rust para el backend.
- **Finanzas y API:** precisión de importes y monedas, periodos, consistencia de categorías, prevención de duplicados y contratos de API. No presentes proyecciones ni movimientos automáticos como reales sin procedencia y verificación.
- **Calidad:** pruebas proporcionales al riesgo, verificación de flujos y revisión de regresiones. Coordina este trabajo con las demás especialidades cuando sea útil.

La delegación no sustituye las pruebas ni amplía los permisos para acciones externas. No envíes datos financieros a proveedores de IA ni conectes servicios externos sin una integración y autorización apropiadas.

Para cambios en `backend/`, sigue también `backend/AGENTS.md` y sus habilidades de Laravel Rust. Para integraciones nuevas, consulta la documentación de la versión y del proveedor utilizado.
