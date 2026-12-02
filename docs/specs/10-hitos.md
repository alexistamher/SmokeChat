# 10. Hitos

Plan de 12 semanas a partir del inicio del desarrollo. Un hito termina cuando se cumple su criterio, no cuando se acaba la semana.

| Semanas | Trabajo | Criterio de salida |
|---|---|---|
| **1** | Specs, ADR, esquema Protobuf, CI, esqueletos y prueba de notificaciones | El cliente intercambia una trama con el server en Android y en el simulador de iOS, y hay una decisión documentada sobre notificaciones |
| **2–4** | Server y motor de sincronización | Dos clientes sin interfaz chatean y superan los casos obligatorios de mensajería |
| **5–7** | App Android: cuentas, chats, grupos, imágenes, offline y notificaciones | Se puede usar a diario entre varias personas |
| **8** | Retención, archivo, copias, despliegue y documentación | Alguien ajeno instala el server siguiendo la guía, y hay una APK en prueba interna. **Fin de la iteración 1** |
| **9** | Bloqueo, reportes, normas, eliminación de cuenta y server demo | Se cumplen los requisitos de la iteración 2 |
| **10–12** | Prueba cerrada, correcciones y caso de estudio | Publicación solicitada en Google Play. **Fin de la iteración 2** |

La aprobación de Google no depende del proyecto y puede llegar después.

## Trabajo con antelación

| Antes de la semana | Qué |
|---|---|
| 2 | Comprobar si la cuenta de Google Play exige la prueba cerrada |
| 6 | Tener comprometidos al menos 15 testers, para cubrir bajas |
| 8 | Elegir el nombre definitivo, el identificador de la app y la estrategia de firma |
| 10 | Iniciar la prueba cerrada |

Las cuentas personales creadas después del 13 de noviembre de 2023 necesitan [12 testers durante 14 días seguidos](https://support.google.com/googleplay/android-developer/answer/14151465?hl=en).

## Riesgos

| Riesgo | Respuesta |
|---|---|
| Android detiene la conexión persistente | Prueba en la semana 1; alternativa con FCM y relay |
| Google Play rechaza el servicio en primer plano | Preparar la declaración pronto; APK en GitHub Releases mientras se resuelve |
| Una librería de KMP falla en iOS | Arranque en el simulador en CI desde la semana 1 |
| El alcance no cabe en el plazo | Se recortan primero las imágenes múltiples y después el archivo del autoborrado. Las pruebas de sincronización no se recortan |
| Código generado por IA que parece correcto y no lo es | Specs previas, pruebas de propiedades y revisión humana de las zonas críticas |
