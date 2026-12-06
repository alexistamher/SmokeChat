# 07. Notificaciones en Android

Decisión en [0006](../adr/0006-notificaciones-sin-relay.md).

## Comportamiento

- Al terminar el registro, la app explica la conexión persistente, su notificación fija y su consumo, y pregunta si se activa.
- Un solo servicio en primer plano mantiene los WebSocket de todas las cuentas.
- Al llegar un evento, primero se guarda en la base de datos local y luego se notifica.
- Cada conversación tiene una notificación agrupada, que desaparece al leerla.
- No se notifican los mensajes propios ni los de la conversación abierta en pantalla.
- Un mensaje borrado para todos se retira de su notificación.
- Tras reiniciar el móvil, el servicio vuelve a arrancar si estaba activado y el sistema lo permite.
- Si el sistema detiene el servicio, la app lo indica al abrirse.

## Prueba de la semana 1

Se hace antes de construir el resto, con una app mínima y un server de eco.

**Preguntas:**
1. ¿Funciona el servicio con el tipo `specialUse`? Google reserva `remoteMessaging` para [pasar textos de un dispositivo a otro](https://support.google.com/googleplay/android-developer/answer/13392821?hl=en), que no es este caso. Para cualquiera de los dos, Play pide describir el uso y un vídeo.
2. ¿Sobrevive la conexión al modo Doze sin exención de batería? ¿Y con ella?
3. ¿Qué intervalo de latido mantiene viva la conexión con menos consumo? La prueba usa un latido iniciado por el server, porque un paquete entrante puede despertar el móvil y un temporizador de la app no. Si se confirma, hay que cambiar el [latido del protocolo](03-protocolo.md#latido-y-reconexión), que ahora inicia el cliente.
4. ¿Se recupera al cambiar entre wifi y datos, y tras reiniciar?

**Condiciones:** al menos dos móviles de fabricantes distintos, uno con Android 15 o posterior, durante 8 horas con la pantalla apagada, con wifi y con datos. Un emulador no sirve.

**Móviles disponibles:** Pixel 6 con Android 17 y Moto Z2 Force con Android 9. Ninguno tiene SIM activa, así que la medición con datos necesita una.

El código y las instrucciones están en [`spikes/android-notifications`](../../spikes/android-notifications/README.md).

**Criterios para seguir sin relay** *(propuestos)*:

| Medida | Objetivo |
|---|---|
| Mensajes notificados | 100 % |
| Retraso en el 95 % de los casos | Menos de 60 segundos |
| Retraso máximo | Menos de 15 minutos |
| Batería adicional en 8 horas | 4 puntos o menos |

El resultado se documenta con los datos medidos. Si no se cumplen, se decide entre aceptar la limitación o añadir FCM con relay, y se escribe un ADR.

Pasar esta prueba **no garantiza la aprobación de Google Play**. Para saberlo cuanto antes, la declaración del servicio se prepara en la iteración 1.
