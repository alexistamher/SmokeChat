# 04. Datos del server

## Modelo

| Tabla | Contenido principal |
|---|---|
| `server_state` | Época, política de retención y clave para las huellas de mensajes |
| `users` | Usuario único, nombre visible, hash de la contraseña, rol y estado |
| `devices` | Usuario, nombre y plataforma |
| `sessions` | Dispositivo, hash del token, último uso y revocación |
| `invites` | Hash del código, caducidad y usos restantes |
| `password_resets` | Usuario, hash del código y caducidad |
| `conversations` | Tipo, nombre, gestor, último `seq`, primer `seq` disponible y hora del último evento |
| `direct_pairs` | Las dos personas de un chat 1 a 1, con clave única |
| `memberships` | Conversación, usuario, `seq` de ingreso, `seq` de salida y marcas de entregado y leído |
| `events` | Conversación, `seq`, hora, autor, tipo y contenido |
| `message_ids` | ID del mensaje, autor, conversación, `seq` y huella |
| `blobs` | ID, propietario, mensaje, tamaño, hash y estado |

## Reglas

1. `(conversación, seq)` es único, y no hay huecos por encima del primer `seq` disponible.
2. La hora de un evento nunca es anterior a la del evento previo de su conversación, aunque retroceda el reloj del server.
3. Un miembro ve desde el mayor valor entre su `seq` de ingreso y el primer `seq` disponible, hasta su `seq` de salida, si lo tiene.
4. Las marcas de entregado y leído solo avanzan y no superan el último `seq` visible. Leído implica entregado.
5. Una imagen pertenece como máximo a un mensaje.
6. Hay como máximo una sesión activa por usuario.

## Borrar para todos

En una transacción, el server:
1. Comprueba que quien borra es el autor.
2. Vacía el sobre del mensaje original y lo marca como borrado.
3. Desvincula sus imágenes, que dejan de poder descargarse.
4. Añade al log el evento de borrado.

Los ficheros se eliminan del disco después. Borrar dos veces devuelve el primer resultado. Si el mensaje ya se purgó, responde `NOT_FOUND`.

## Autoborrado

Una tarea diaria, si está activado:
1. Elige en cada conversación los eventos más antiguos que el plazo. Por la regla 2, siempre son los primeros del log.
2. Escribe el archivo en un fichero temporal, lo sincroniza a disco y lo renombra.
3. En una transacción, elimina esos eventos y sube el primer `seq` disponible.
4. Elimina las imágenes del disco.
5. Elimina los archivos que superen el número o el TTL configurados.

El paso 5 va al final para que un fallo no elimine el archivo anterior antes de completar la purga. Si el proceso se corta, la siguiente ejecución repite el lote sin perder datos.

Un mensaje borrado para todos entre los pasos 2 y 3 no debe quedar en el archivo. Por eso la purga bloquea esas conversaciones desde que las lee hasta que confirma, y las procesa por lotes pequeños.

El estado del grupo está en `conversations` y `memberships`, así que purgar eventos no cambia quién pertenece a él.

### Cambios de política

- **Acortar el plazo** elimina más mensajes en la siguiente ejecución. `smokechatctl` muestra cuántos y pide confirmación.
- **Ampliarlo o desactivarlo** no recupera lo ya eliminado.

## Archivo

- Es un fichero comprimido con los eventos, los datos mínimos para entenderlos (usuarios y conversaciones) y las imágenes.
- Incluye un manifiesto con versión, fechas y hashes.
- No contiene contraseñas, sesiones ni mensajes borrados para todos.
- Con el número de archivos a 0, no se archiva nada.
- El TTL también se aplica aunque no haya nada nuevo que purgar.
