# 05. Sincronización del cliente

## Estado local

Todo se guarda por cuenta (server y usuario):
- **Época** del server.
- **Conversaciones**, con los datos recibidos del server.
- **Ventana** de cada conversación: un tramo continuo de eventos guardados, de `low` a `high`.
- **Eventos** de esa ventana.
- **Bandeja de salida**: mensajes, borrados y marcas sin confirmar.

El motor es una función: recibe un estado y una entrada (trama, cambio de red, acción del usuario o temporizador), y devuelve el estado nuevo y las acciones que ejecutar.

## Recibir eventos

Al llegar un evento con número `seq`:

| Caso | Acción |
|---|---|
| `seq <= high` | Ya se conoce; se ignora |
| `seq = high + 1` | Se guarda y `high` avanza |
| `seq > high + 1` | Hay un hueco; se pide desde `high + 1` |

- El evento, sus efectos y el avance de `high` se guardan en **una sola transacción** local.
- La marca de entregado solo se envía después de esa transacción.
- Un borrado cuyo mensaje no está en la ventana no tiene efecto. Si ese mensaje se descarga después, ya llega borrado.

## Historial

- En un móvil nuevo se descarga la última página de cada conversación. Al desplazarse hacia arriba se piden las anteriores y `low` retrocede.
- Si el primer `seq` visible sube, se elimina lo anterior y se ajusta la ventana. Si quedó vacía, se empieza por la última página.
- Si el usuario vuelve a un grupo, la ventana anterior se sustituye por la del nuevo ingreso.
- Si lo expulsan o sale, conserva en ese móvil lo que ya podía ver, en modo lectura.

## Enviar

1. Al pulsar enviar, el mensaje se guarda en la bandeja con su ID definitivo y aparece como pendiente.
2. Cada conversación envía de uno en uno y en orden. Las demás no esperan.
3. `SendAck`, o el propio evento recibido del server, confirma el mensaje. Cualquiera puede llegar antes, y el segundo no tiene efecto.
4. Un corte, un tiempo de espera agotado o un error reintentable repiten el envío con el **mismo ID**.
5. Un error definitivo lo marca como fallido y deja pasar a los siguientes.

La confirmación no hace avanzar `high` por sí sola: los eventos anteriores de otros usuarios pueden faltar aún. El mensaje se muestra como enviado y entra en la ventana cuando esta llega a su `seq`.

En pantalla, los mensajes confirmados se ordenan por `seq` y los pendientes van al final, en orden de escritura.

### Borrar mensajes sin confirmar

Si el mensaje nunca salió del móvil, se descarta. Si se intentó enviar, puede estar en el server: se espera a confirmarlo y después se borra.

## Marcas

- Las de entregado y leído se agrupan, y solo se conserva la más avanzada.
- "Leído" avanza hasta el último mensaje mostrado con la conversación abierta y la app en primer plano.

## Autoborrado local

El cliente aplica el plazo del server también sin conexión, usando la hora del server guardada en cada evento. Un reloj del móvil adelantado podría borrar de más en local. Lo que siga en el server se recupera al reconectar.

## Restauración del server

Restaurar una copia hace retroceder los `seq` y cambia la **época**. Si el cliente recibe una época distinta:
1. Conserva la bandeja de salida.
2. Elimina los eventos confirmados y sus ventanas.
3. Descarga todo de nuevo y reenvía lo pendiente con los mismos IDs.

Lo posterior a la copia se pierde también en los móviles. La app avisa de que el server se ha restaurado.

## Cambio de cuenta o de móvil

- Si la sesión se abre en otro móvil, el anterior deja de sincronizar y conserva sus datos en modo lectura.
- Cerrar sesión elimina los datos locales de esa cuenta, con aviso si hay mensajes pendientes.
- Los pendientes de un móvil no pasan a otro.
