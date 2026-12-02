# 0004. Log de eventos numerado por conversación

- Estado: Propuesto
- Fecha: 2026-12-02

## Contexto

El criterio de calidad acordado es no perder, duplicar ni desordenar mensajes ante cortes de red y reinicios. Los relojes de los móviles no sirven para ordenar, y un WebSocket no confirma que el otro lado haya guardado nada.

## Decisión

1. Cada conversación tiene un **log de eventos** en PostgreSQL. El server asigna a cada evento un número consecutivo, `seq`, dentro de la transacción que lo guarda.
2. Mensajes, borrados y cambios de grupo son eventos del mismo log.
3. El **log es la fuente de verdad**. El envío en vivo por WebSocket es solo una optimización: si se pierde, el cliente detecta el hueco y pide lo que falta.
4. El cliente genera el ID de cada mensaje. Reenviar el mismo ID devuelve el `seq` original sin crear otro evento.
5. Entregado y leído se guardan como **marcas de avance** por usuario y conversación ("leído hasta el 120"), no como un registro por mensaje.

## Alternativas descartadas

- **Ordenar por fecha:** hay empates y saltos de reloj, y no permite detectar huecos.
- **Una cola de pendientes por dispositivo:** duplica cada mensaje por destinatario y obliga a otro mecanismo para el historial.
- **Un contador global del server:** los miembros de una conversación verían huecos causados por otras, sin poder distinguirlos de pérdidas.
- **CRDT:** resuelve la edición concurrente sin autoridad central, y aquí el server es esa autoridad.

## Consecuencias

- Las escrituras en una misma conversación se hacen de una en una. Para 500 usuarios es aceptable.
- El orden visible es el de llegada al server, no el de escritura en cada móvil.
- Restaurar un backup hace retroceder los `seq`, así que hace falta una marca de época para que los clientes lo detecten ([sincronización](../specs/05-sincronizacion.md#restauración-del-server)).
