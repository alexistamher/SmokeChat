# 06. Seguridad y privacidad

## Qué protege la v1

| Frente a | Protección |
|---|---|
| Alguien que observa la red | HTTPS obligatorio, también en las compilaciones de usuarios |
| Alguien sin invitación | No puede registrarse ni ver el directorio |
| Un miembro curioso | Solo accede a sus conversaciones y a su tramo del historial |
| Robo de la base de datos | No contiene contraseñas, tokens ni códigos en claro. **Los mensajes sí se pueden leer** |
| Otra app del móvil | Aislamiento del sistema y token en el almacén seguro |

## Qué no protege

- **El operador del server puede leer mensajes e imágenes.** La app lo dice al unirse y en la información del server, y no usa el término "cifrado de extremo a extremo".
- Un móvil desbloqueado o comprometido.
- Capturas de pantalla y copias hechas por otros miembros.
- El operador ve siempre los metadatos: quién habla con quién y cuándo.

## Requisitos

### Cuentas
- Contraseñas con Argon2id y un mínimo de 10 caracteres.
- Códigos y tokens de al menos 128 bits aleatorios, guardados solo como hash.
- Límite de intentos de login por cuenta y por IP. Los errores no revelan si el usuario existe.
- Cambiar o restablecer la contraseña, y expulsar a un usuario, cierran sus sesiones y su WebSocket.

### Server
- Cada operación comprueba la pertenencia en el server, sin fiarse del cliente.
- Límites de tamaño y de frecuencia en HTTP y WebSocket, aplicados antes de reservar memoria.
- La IP del cliente solo se toma de la cabecera de Caddy, nunca de una enviada desde fuera.
- El contenedor no se ejecuta como root, y PostgreSQL no se expone a internet.
- Los logs no incluyen contenido, contraseñas, tokens ni códigos.

### Cliente
- Token en Keystore o Keychain.
- La base de datos local queda fuera de las copias automáticas del sistema.
- No se admiten certificados inválidos ni HTTP sin cifrar. Las compilaciones de desarrollo pueden permitirlo solo para direcciones locales.
- Las notificaciones pueden ocultar el contenido en la pantalla de bloqueo.

### Desarrollo
- CI revisa dependencias vulnerables y secretos en el repositorio.
- Autenticación, permisos y borrado requieren revisión humana línea a línea, además de pruebas.
