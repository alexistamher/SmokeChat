# 01. Producto

## Qué es

SmokeChat (nombre de trabajo) es una app de mensajería cuyo server aloja cada grupo de usuarios. La app es la misma para todos y se conecta al server que indique la invitación.

Es un proyecto de portafolio sobre **desarrollo asistido por IA**. Prioriza pocas funciones muy fiables, con decisiones y verificación documentadas.

## Personas

| Quién | Qué hace |
|---|---|
| **Operador** | Instala el server y tiene acceso a su línea de comandos |
| **Administrador** | Cuenta responsable de la comunidad; suele ser el operador. Desde la iteración 2 recibe los reportes |
| **Miembro** | Chatea, crea grupos y gestiona los que ha creado |

## Iteración 1

### Cuenta y servers
- Unirse con un enlace o QR de invitación, y elegir usuario, nombre visible y contraseña.
- Iniciar y cerrar sesión. Entrar en otro móvil cierra la sesión anterior.
- Usar varios servers en la misma app, con sus datos separados.

### Conversaciones
- Ver el directorio de miembros del server y abrir un chat 1 a 1 con cualquiera. Solo existe un chat por pareja.
- Crear grupos. Quien lo crea puede renombrarlo, añadir y quitar miembros.
- Salir de un grupo. Si sale el creador, la gestión pasa al miembro más antiguo.
- Quien entra a un grupo solo ve lo enviado desde su ingreso. Si sale y vuelve, cuenta el último ingreso.

### Mensajes
- Enviar texto e imágenes, con texto opcional en la imagen.
- Responder a un mensaje concreto.
- Ver el estado de cada mensaje propio:

| Estado | Significado |
|---|---|
| Pendiente | Guardado en el móvil, sin confirmar por el server |
| Enviado | Guardado en el server |
| Entregado | Guardado en el móvil de todos los destinatarios |
| Leído | Visto por todos los destinatarios |
| Fallido | El server lo rechazó; se puede reintentar o descartar |

- En grupos cuentan los miembros actuales que podían ver el mensaje.
- Borrar para todos un mensaje propio, sin límite de tiempo.
- Leer el historial descargado y escribir sin conexión. Lo pendiente se envía al reconectar.

### Notificaciones
- Con la app abierta, siempre.
- Con la app cerrada, solo en Android y si el usuario activa la conexión persistente.

## Iteración 2

Son requisitos para publicar en Google Play:
- Bloquear a un usuario ([política de contenido generado por usuarios](https://support.google.com/googleplay/android-developer/answer/9876937?hl=en)).
- Reportar mensajes y usuarios al administrador.
- Aceptar las normas de uso antes de publicar contenido.
- Eliminar la cuenta [desde la app y desde una web](https://support.google.com/googleplay/android-developer/answer/13327111?hl=en).
- Server demo para los revisores.

**Por decidir antes de la iteración 2:**
- Qué pasa con los mensajes de una cuenta eliminada. Propuesta: borrar su contenido y dejar la marca, igual que "borrar para todos".
- Qué ve cada parte en los grupos que comparten tras un bloqueo.
- Quién modera el server demo y atiende los reportes.

## Fuera de la v1

Llamadas, estados, notas de voz, vídeo, otros archivos, reacciones, edición, reenvío, "en línea" y "escribiendo", búsqueda, varios dispositivos, cliente web, panel de administración, E2EE y funciones de IA.

## Después

1. iOS, con relay para APNs.
2. E2EE, según las condiciones de [0007](../adr/0007-contenido-opaco-y-e2ee.md).
