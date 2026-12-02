# 0008. Cuentas por invitación y un dispositivo activo

- Estado: Aceptado; los detalles marcados con (P) son propuestos
- Fecha: 2026-12-02

## Contexto

Pedir teléfono o correo obligaría a cada grupo a pagar SMS o configurar un servidor de correo.

## Decisión

- El administrador genera una invitación, que se comparte como enlace o QR e incluye la dirección del server.
- El invitado elige usuario y contraseña. La cuenta solo existe en ese server.
- El administrador restablece contraseñas con un código temporal.
- Hay dos roles, administrador y miembro. La gestión se hace por línea de comandos.
- Solo hay un dispositivo activo por cuenta: iniciar sesión en otro cierra la sesión anterior. El esquema registra dispositivos, para admitir varios en el futuro.
- (P) Las invitaciones son de un solo uso y caducan a los 7 días por defecto.
- (P) Las contraseñas se guardan con Argon2id.
- (P) La sesión es un token aleatorio, del que el server guarda solo un hash. Caduca tras 90 días sin uso.

## Alternativas descartadas

- **Teléfono o correo:** añaden coste, configuración y datos personales.
- **JWT:** evita consultar la base de datos, pero complica revocar una sesión al instante, que aquí es imprescindible.

## Consecuencias

- Quien olvida su contraseña depende de su administrador.
- Cada server tiene su propio dominio, así que Android no puede verificarlos todos como enlaces de la app publicada. El enlace abre una página del server con un botón que lanza la app, y el QR se puede leer desde la propia app.
