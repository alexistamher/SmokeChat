# 0002. Rust, Actix y PostgreSQL como único almacén de datos

- Estado: Aceptado
- Fecha: 2026-12-02

## Contexto

La idea inicial era Rust + Valkey + PostgreSQL + ScyllaDB. Pero cada server atiende a unos 500 usuarios y lo instala gente sin equipo de operaciones ([0001](0001-server-autoalojado.md)).

## Decisión

Un solo binario en Rust con Actix, y PostgreSQL para todos los datos. Las conexiones abiertas y la difusión de eventos viven en la memoria del proceso. Las imágenes se guardan en disco local.

## Alternativas descartadas

- **ScyllaDB:** resuelve volúmenes de escritura repartidos en varios nodos, algo que aquí no existe. Además, separar mensajes y usuarios en dos bases impediría confirmarlos en una misma transacción.
- **Valkey:** serviría para difundir eventos entre varios procesos, y aquí solo hay uno.

## Consecuencias

- Se instalan menos piezas y hay un solo sistema que respaldar.
- El server no escala horizontalmente y se interrumpe al reiniciarse. Los clientes se reconectan y sincronizan solos.
- Si algún día hicieran falta varios procesos, habría que añadir difusión entre ellos (por ejemplo, `LISTEN/NOTIFY`) con un ADR nuevo.
