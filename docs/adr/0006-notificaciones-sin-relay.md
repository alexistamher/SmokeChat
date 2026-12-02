# 0006. Notificaciones en Android sin relay ni Firebase

- Estado: Aceptado, sujeto a la prueba de la semana 1
- Fecha: 2026-12-02

## Contexto

Las push de Firebase o Apple usan credenciales ligadas a la app publicada. Con servers autoalojados, eso obliga a operar un relay central. El autor prefiere que la app reciba los avisos directamente de su server.

## Decisión

- En Android, el usuario puede activar una **conexión persistente**: un servicio en primer plano mantiene los WebSocket y la app crea notificaciones locales.
- Sin esa opción, la app solo recibe mensajes mientras está abierta.
- No hay relay ni Firebase en la v1.
- El aviso de mensajes nuevos queda tras una interfaz, para poder añadir otros mecanismos sin tocar la sincronización.
- El relay se diseñará con la versión de iOS, porque allí el sistema suspende la app y [el WebSocket deja de funcionar](https://developer.apple.com/forums/thread/66157).

## Alternativas descartadas

- **Relay con FCM desde el inicio:** es lo más fiable y lo que menos batería gasta, pero añade un servicio central y complica las compilaciones propias.
- **Servicio de tipo `dataSync`:** Android 15 lo limita a [6 horas al día](https://developer.android.com/develop/background-work/services/fgs/timeout).

## Consecuencias

- Hay una notificación fija y más consumo de batería, y algunos fabricantes pueden cerrar el servicio.
- Google restringe la [exención de ahorro de batería](https://developer.android.com/training/monitoring-device-state/doze-standby) y puede rechazar el tipo de servicio elegido. Es el mayor riesgo para publicar.
- Si la prueba falla o Play lo rechaza, se añadirá FCM con un relay que envíe solo "hay novedades". La prueba y sus criterios están en [notificaciones](../specs/07-notificaciones.md).
