# SmokeChat

Mensajería privada con un server que aloja cada grupo de usuarios. *SmokeChat* es un nombre de trabajo.

**Estado:** semana 1 de los [hitos](docs/specs/10-hitos.md). Hay:
- El [esquema del protocolo](proto/smokechat/v1).
- Un esqueleto del [server](server), que solo admite el saludo y el latido. Aún no tiene base de datos ni autenticación.
- Un esqueleto del [cliente](client) KMP, que saluda al server. Funciona en Android; en iOS compila el código común, pero la app aún no se ha ejecutado.
- Una [prueba de notificaciones en Android](spikes/android-notifications/README.md), que es desechable.

- **Server:** Rust, Actix y PostgreSQL.
- **Cliente:** Kotlin Multiplatform y Compose Multiplatform. Primero Android, después iOS.
- **Protocolo:** Protobuf sobre WebSocket.

> La v1 no tendrá cifrado de extremo a extremo: quien administra el server puede leer los mensajes.

## Desarrollo

```sh
cd server && cargo test          # no hace falta instalar protoc
cd server && cargo run           # escucha en 127.0.0.1:8080
cd proto && buf lint             # tras cambiar el esquema
cd client && ./gradlew :shared:testAndroidHostTest :androidApp:installDebug
```

Para probar la app en un móvil por USB con el server local, ejecuta `adb reverse tcp:8080 tcp:8080` y pulsa **Conectar**. Con `-PserverUrl=http://127.0.0.1:8080`, las pruebas del cliente también usan ese server.

La app de iOS necesita Xcode y [XcodeGen](https://github.com/yonaskolb/XcodeGen): ejecuta `xcodegen` en `client/iosApp` y abre el proyecto generado.

## Documentación

Las **specs** dicen qué debe hacer el sistema, y los **[ADR](docs/adr/README.md)**, por qué se diseñó así. Lo marcado como *propuesto* está pendiente de revisión por el autor.

1. [Producto](docs/specs/01-producto.md)
2. [Arquitectura](docs/specs/02-arquitectura.md)
3. [Protocolo](docs/specs/03-protocolo.md)
4. [Datos del server](docs/specs/04-datos-server.md)
5. [Sincronización del cliente](docs/specs/05-sincronizacion.md)
6. [Seguridad y privacidad](docs/specs/06-seguridad.md)
7. [Notificaciones en Android](docs/specs/07-notificaciones.md)
8. [Operación del server](docs/specs/08-operacion.md)
9. [Pruebas](docs/specs/09-pruebas.md)
10. [Hitos](docs/specs/10-hitos.md)
