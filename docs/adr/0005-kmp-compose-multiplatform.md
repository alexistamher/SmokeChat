# 0005. Cliente con Kotlin Multiplatform y Compose Multiplatform

- Estado: Aceptado
- Fecha: 2026-12-02

## Contexto

El primer plan era una app nativa por plataforma, con un núcleo de sincronización en Rust para no escribir esa lógica dos veces. El autor tiene experiencia de producción en Android y Rust, pero no en interfaces de iOS, y quiere evitar reescribir el cliente.

## Decisión

- Lógica, base de datos, red e interfaz en código común con KMP y Compose Multiplatform.
- La sincronización se escribe en Kotlin, sin dependencias de red ni de base de datos, para probarla de forma aislada. No hay núcleo en Rust.
- Android se publica primero. La app arranca en el simulador de iOS desde la semana 1, y CI lo comprueba.
- El punto de entrada de Android es un módulo separado del código común, como exige [AGP 9](https://kotlinlang.org/docs/multiplatform/multiplatform-project-agp-9-migration.html).

Librerías previstas, por validar en Android y en el simulador de iOS durante la semana 1:

| Necesidad | Candidata |
|---|---|
| HTTP y WebSocket | Ktor Client |
| Base de datos | [Room para KMP](https://developer.android.com/kotlin/multiplatform/room) |
| Protobuf | Wire |
| Inyección de dependencias | Manual, por constructor (Hilt no cubre iOS) |

Estado a 2026-12-02: Ktor y Wire funcionan en los dos móviles Android y compilan para el simulador de iOS, pero falta ejecutarlos allí. Room está sin probar.

## Alternativas descartadas

- **Dos apps nativas:** mejor integración con cada sistema, pero duplica la interfaz y su mantenimiento.
- **KMP solo para la lógica, con SwiftUI en iOS:** sigue exigiendo escribir la interfaz dos veces.
- **Núcleo en Rust con Gobley:** al compartir ya el código en Kotlin, solo añadiría bindings y compilación cruzada. Gobley entrará con el cifrado ([0007](0007-contenido-opaco-y-e2ee.md)).

## Consecuencias

- En iOS habrá que cuidar gestos, teclado, accesibilidad y tamaño de la app.
- Siguen siendo propios de cada plataforma el almacén seguro de credenciales, los permisos, la cámara, la firma y las notificaciones.
- Compilar para iOS requiere macOS, también en CI.
