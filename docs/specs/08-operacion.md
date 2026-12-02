# 08. Operación del server

## Requisitos

- Un dominio que apunte a la máquina, con los puertos 80 y 443 accesibles.
- Docker con Compose.
- Objetivo propuesto: funcionar con 1 vCPU y 1 GB de RAM para 500 usuarios. Se comprobará con una prueba de carga.

## Instalación

1. Descargar `compose.yaml` y copiar `.env.example` a `.env`.
2. Configurar el dominio y las contraseñas.
3. Ejecutar `docker compose up -d`.
4. Crear la primera invitación, con rol de administrador, mediante `smokechatctl`.

Objetivo: menos de 15 minutos para alguien que ya usa Docker.

## `smokechatctl`

| Comando | Uso |
|---|---|
| `invite create`, `list`, `revoke` | Invitaciones; muestra el enlace y el QR |
| `user list`, `disable`, `enable`, `set-role` | Cuentas |
| `user reset-password` | Genera un código temporal |
| `retention show`, `set` | Autoborrado |
| `archive list`, `inspect`, `export`, `delete`, `config` | Archivos del autoborrado |
| `backup create`, `verify`, `restore` | Copias completas |
| `status` | Versión, base de datos, disco y conexiones |

Los comandos que eliminan datos piden confirmación, salvo con `--yes`.

## Copias completas

- `backup create` guarda la base de datos, las imágenes y un manifiesto con hashes. No incluye `.env`, que se guarda aparte.
- Mientras se ejecuta, el server sigue funcionando, pero no elimina ficheros de imágenes. Así la copia contiene todas las que menciona su base de datos.
- `backup restore` exige el server parado, verifica la copia antes de tocar nada y **genera una época nueva** para que los clientes se sincronicen de cero. También cierra todas las sesiones, para no reactivar las que se hubieran revocado.
- Tras restaurar, hay que revisar las cuentas, invitaciones y permisos cambiados después de la copia.
- La copia contiene mensajes legibles, así que debe guardarse cifrada y fuera de la máquina.
- Puede conservar mensajes borrados después de crearla. El operador decide cuánto la guarda.

## Actualizaciones

- Las migraciones se aplican al arrancar. Si una falla, el server no arranca y lo explica.
- La documentación pide una copia completa antes de cada actualización. Volver a una versión anterior puede requerir restaurarla.

## Observabilidad

- `/healthz` indica que el proceso responde, y `/readyz`, que puede usar la base de datos y el disco.
- Logs estructurados en la salida estándar.
- Con poco espacio en disco, el server rechaza imágenes nuevas antes de quedarse sin sitio para los mensajes.
- No se envía telemetría al autor del proyecto.
