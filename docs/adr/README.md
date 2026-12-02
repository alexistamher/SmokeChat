# Decisiones de arquitectura (ADR)

Cada ADR recoge una decisión, su motivo y lo que cuesta. Para cambiar una decisión aceptada se escribe un ADR nuevo que la sustituye; el antiguo se conserva con estado **Sustituido**.

Estados:
- **Aceptado**: decidido por el autor del proyecto.
- **Propuesto**: redactado por la IA para cubrir un hueco del diseño; falta la revisión del autor.

| ADR | Decisión | Estado |
|---|---|---|
| [0001](0001-server-autoalojado.md) | Un server autoalojado por grupo, sin federación | Aceptado |
| [0002](0002-rust-actix-postgresql.md) | Rust, Actix y PostgreSQL como único almacén de datos | Aceptado |
| [0003](0003-protocolo-propio.md) | Protocolo propio con Protobuf sobre WebSocket | Aceptado |
| [0004](0004-log-por-conversacion.md) | Log de eventos numerado por conversación | Propuesto |
| [0005](0005-kmp-compose-multiplatform.md) | Cliente con Kotlin Multiplatform y Compose Multiplatform | Aceptado |
| [0006](0006-notificaciones-sin-relay.md) | Notificaciones en Android sin relay ni Firebase | Aceptado |
| [0007](0007-contenido-opaco-y-e2ee.md) | Contenido opaco en la v1 y E2EE posterior | Aceptado |
| [0008](0008-identidad-y-sesiones.md) | Cuentas por invitación y un dispositivo activo | Aceptado, con detalles propuestos |
| [0009](0009-retencion-y-archivo.md) | Retención, archivo y borrado para todos | Aceptado, con detalles propuestos |
| [0010](0010-monorepo-y-distribucion.md) | Monorepo, Apache-2.0 y compilaciones propias | Aceptado |

## Plantilla

```markdown
# NNNN. Título

- Estado: Propuesto | Aceptado | Sustituido por NNNN
- Fecha: AAAA-MM-DD

## Contexto
## Decisión
## Alternativas descartadas
## Consecuencias
```
