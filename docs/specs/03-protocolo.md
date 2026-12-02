# 03. Protocolo

Este documento define el comportamiento. Los campos exactos están en [`proto/`](../../proto/smokechat/v1).

## Convenciones

- Los IDs son UUID. Los de mensajes, imágenes y grupos los genera el cliente; el resto, el server. El de grupo evita que un reintento de `CreateGroup` cree otro. *(Propuesto)*
- Las horas las pone el server, en UTC. El reloj del móvil no se usa para ordenar.
- `seq` es un entero de 64 bits, consecutivo dentro de cada conversación y que empieza en 1.

## HTTP

| Método y ruta | Uso |
|---|---|
| `GET /v1/server` | Nombre del server, versiones admitidas y límites |
| `POST /v1/register` | Crear cuenta con una invitación e iniciar sesión |
| `POST /v1/login` | Iniciar sesión; cierra la del dispositivo anterior |
| `POST /v1/logout` | Cerrar la sesión actual |
| `POST /v1/password` | Cambiar la contraseña, con la actual o con un código temporal |
| `PUT /v1/blobs/{id}` | Subir una imagen |
| `GET /v1/blobs/{id}` | Descargar una imagen |
| `GET /v1/ws` | Abrir el WebSocket |
| `GET /join` | Página de invitación |

Los cuerpos son Protobuf, con tipo `application/x-protobuf`, salvo las imágenes y la página de invitación. Los errores llevan un `Error`. *(Propuesto)*

Las rutas con sesión llevan el token en `Authorization: Bearer`, también al abrir el WebSocket. El token nunca va en la URL.

## Invitaciones

- El enlace es `https://<server>/join#<código>`. El código va tras `#` para que no llegue a los logs del server ni del proxy.
- El QR contiene ese mismo enlace y se puede leer desde la app.
- La página lanza la app con `smokechat://join?server=<host>&code=<código>`. Antes de registrarse, la app muestra el dominio y pide confirmación.

## Conexión

1. El cliente abre el WebSocket y envía `Hello` con su versión del protocolo.
2. El server **registra primero la conexión** para recibir eventos en vivo y después lee el estado. Así no se pierde lo que ocurra entre ambos pasos.
3. El server responde `Welcome` con la época del server, la política de retención, los límites y el intervalo de latido.
4. El server envía el estado de todas las conversaciones del usuario: tipo, miembros, primer `seq` visible, último `seq` y marcas de entregado y leído. Termina con `InitialStateComplete`, para que el cliente sepa qué conversaciones ya no están. *(Propuesto)*
5. El cliente pide los eventos que le faltan y reenvía lo pendiente.

## Tramas

Cada trama es un mensaje Protobuf en una trama binaria. Las peticiones llevan un `request_id`, que la respuesta repite.

| Cliente → server | Respuesta |
|---|---|
| `SendMessage` | `SendAck` con el `seq` y la hora |
| `DeleteMessage` | `SendAck` con el `seq` del borrado |
| `FetchEvents` (conversación, desde, dirección, límite) | `EventPage` |
| `UpdateReceipt` (entregado o leído hasta `seq`) | `Ok` |
| `OpenDirect`, `CreateGroup`, `RenameGroup`, `AddMembers`, `RemoveMember`, `LeaveGroup` | `ConversationState` |
| `ListMembers` | `MemberPage` |
| `Ping` | `Pong` |

| Server → cliente, sin petición | Cuándo |
|---|---|
| `InitialStateComplete` | Ya se envió el estado de todas las conversaciones |
| `Event` | Hay un evento nuevo en una conversación |
| `ReceiptUpdated` | Avanza una marca de otro usuario |
| `ConversationState` | El usuario entra o sale, o cambia el grupo |
| `PolicyUpdated` | Cambia la retención |
| `SessionClosed` | La sesión se abrió en otro móvil, se revocó o caducó |

## Eventos

Cada evento tiene conversación, `seq`, hora, autor y uno de estos tipos:
- **Mensaje:** ID, sobre e IDs de las imágenes adjuntas.
- **Mensaje borrado:** ID del mensaje afectado.
- **Cambio de grupo:** creación, nombre, entrada, salida o nuevo gestor.

### Sobre

El sobre contiene `version`, `algorithm` (`NONE` en la v1) y `payload`. El `payload` solo lo interpretan los clientes e incluye:
- El texto.
- El ID del mensaje al que responde, **sin copiar su texto**, para que borrarlo también lo quite de las respuestas.
- Los datos de cada imagen, como su tamaño y una miniatura pequeña.

Un cliente que no conoce la versión o el algoritmo muestra "actualiza la app para ver este mensaje" y conserva los bytes.

## Envío

En una sola transacción, el server:
1. Comprueba que el autor es miembro de la conversación.
2. Busca el ID del mensaje. Si ya existe con el mismo autor, conversación y contenido, devuelve el `seq` original. Si algo difiere, responde `ID_CONFLICT`.
3. Comprueba que las imágenes son del autor y no están en otro mensaje.
4. Reserva el siguiente `seq`, bloqueando la fila de la conversación, y guarda el evento.

Solo después de confirmar responde `SendAck` y difunde el evento. Para reconocer reintentos de mensajes ya borrados o purgados, el server conserva el ID, el `seq` y una huella del contenido calculada con una clave propia del server. *(Propuesto)*

Garantía: cada mensaje se envía **al menos una vez** y se guarda **exactamente una**.

## Imágenes

1. El cliente la reduce, elimina los metadatos (ubicación incluida) y elige un ID.
2. La sube con `PUT`. Repetir la subida con los mismos bytes no tiene efecto; con otros devuelve `409`.
3. Envía el mensaje que la referencia.

- Solo la puede descargar quien puede ver el mensaje. Antes de enviarlo, solo su autor.
- El server elimina las imágenes sin mensaje pasadas 24 horas. Si un envío pendiente encuentra su imagen eliminada, el cliente la vuelve a subir.
- El server la entrega como bytes genéricos y como descarga, sin confiar en el tipo declarado.

## Latido y reconexión

- El cliente envía `Ping` con el intervalo indicado en `Welcome`. El server cierra la conexión tras dos intervalos sin tráfico.
- El cliente se reconecta con esperas crecientes y aleatorias, de 1 segundo a 5 minutos. Reintenta al momento cuando vuelve la red o se abre la app.
- No reintenta automáticamente si la sesión se cerró o su versión no es compatible.

## Límites iniciales

| Límite | Valor |
|---|---|
| Sobre | 64 KiB |
| Imagen | 10 MiB |
| Imágenes por mensaje | 10 |
| Eventos por página | 200, o menos si la página ocupa demasiado |
| Miembros por grupo | 500 |

Son valores propuestos y el server los comunica al cliente.

## Errores

Cada error lleva un código estable, si se puede reintentar y, si procede, cuánto esperar. El texto para el usuario lo pone la app.

Códigos iniciales: `UNAUTHENTICATED`, `FORBIDDEN`, `NOT_FOUND`, `INVALID`, `TOO_LARGE`, `ID_CONFLICT`, `RATE_LIMITED`, `CLIENT_TOO_OLD`, `SERVER_TOO_OLD`, `INTERNAL`.

Quien no es miembro de una conversación recibe `NOT_FOUND`, para no revelar que existe.

## Versiones

- Dentro de una versión mayor solo se añaden campos y tipos. Los números de campo no se reutilizan.
- Un cliente que recibe un tipo de evento desconocido guarda su `seq` y sigue, sin tratarlo como un hueco.
- La app admite la versión mayor actual y la anterior, porque cada server se actualiza a su ritmo.
- Si no hay versión común, la app indica qué lado hay que actualizar.
