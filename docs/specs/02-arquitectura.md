# 02. Arquitectura

```mermaid
flowchart LR
  subgraph Móvil
    UI[Compose Multiplatform] --> DB[(Base de datos local)]
    Sync[Motor de sincronización] --> DB
  end
  subgraph Server del grupo
    Caddy --> API[Server Rust + Actix]
    API --> PG[(PostgreSQL)]
    API --> FS[(Imágenes en disco)]
    CLI[smokechatctl] --> PG
    CLI --> FS
  end
  Sync -->|WebSocket + HTTPS| Caddy
```

## Reglas

1. **PostgreSQL es la fuente de verdad.** Un evento solo se anuncia después de confirmarse en la base de datos.
2. **El envío en vivo se puede perder** sin consecuencias, porque el cliente recupera los huecos del log.
3. **La interfaz solo lee de la base de datos local.** La red escribe en ella, nunca directamente en la pantalla.
4. **El server no interpreta el contenido** de los mensajes.
5. **El motor de sincronización no hace red ni disco.** Recibe entradas y devuelve acciones, para poder probarlo con cualquier orden de fallos.

## Estructura del repositorio

```text
proto/                 Esquema Protobuf, única definición del protocolo
server/
  crates/server/       API HTTP, WebSocket y tareas periódicas
  crates/ctl/          smokechatctl, la herramienta del operador
  crates/core/         Reglas de negocio y acceso a datos, usado por los dos anteriores
  migrations/          Migraciones SQL
client/
  shared/              Código común: sincronización, datos e interfaz
  androidApp/          Entrada de Android, servicio en primer plano y notificaciones
  iosApp/              Entrada de iOS
deploy/                Docker Compose y Caddyfile
docs/                  Specs, ADR y caso de estudio
```

El relay se añadirá cuando se diseñe la versión de iOS.

## Server

- Cada WebSocket tiene una cola de salida limitada. Si un cliente lento la llena, el server cierra la conexión y el cliente se sincroniza al volver.
- El registro de conexiones en memoria asocia cada dispositivo con su WebSocket.
- `smokechatctl` es otro proceso. Cuando cambia algo que afecta a una conexión abierta, como expulsar a un usuario, avisa al server con `LISTEN/NOTIFY` de PostgreSQL. Como el aviso puede perderse, el server también revisa periódicamente que las sesiones abiertas sigan siendo válidas.

## Cliente

| Capa | Responsabilidad |
|---|---|
| Interfaz | Pantallas y estado de pantalla |
| Datos | Repositorios y base de datos local, separados por cuenta |
| Sincronización | Reglas puras: huecos, orden, duplicados y reintentos |
| Transporte | WebSocket, HTTP y subida de imágenes |
| Plataforma | Credenciales, cámara, permisos y notificaciones |
