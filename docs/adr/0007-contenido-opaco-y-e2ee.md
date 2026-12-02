# 0007. Contenido opaco en la v1 y E2EE posterior

- Estado: Aceptado
- Fecha: 2026-12-02

## Contexto

El cifrado de extremo a extremo (E2EE) complica grupos, historial y cambio de dispositivo, y no entra en la v1. Aun así, no queremos rehacer el protocolo cuando llegue.

El autor tiene una librería propia, [`rust-cipher-lib`](https://github.com/alexistamher/rust-cipher-lib) (ECDH P-256, SHA-256 y AES-256-GCM), y ha decidido usarla para esa fase.

## Decisión

- El contenido viaja en un sobre con versión, algoritmo y bytes. El server lo guarda y reenvía **sin interpretarlo**.
- En la v1 el algoritmo es `NONE` y la protección es solo TLS. La app lo dice claramente: quien administra el server puede leer los mensajes.
- El E2EE se añadirá como un algoritmo nuevo basado en `rust-cipher-lib`, integrado con Gobley.

## Condiciones para llamarlo E2EE

Hoy la librería acuerda la clave entre cliente y server, así que el server puede descifrar. Antes de anunciar E2EE habrá que resolver, con su propio ADR:

1. Acuerdo de claves entre dispositivos de usuarios, sin que el server conozca las privadas.
2. Verificación de identidad, para que el server no pueda sustituir claves.
3. Renovación de claves, para que filtrar una no exponga toda la conversación.
4. Claves de grupo y su cambio cuando alguien entra o sale.
5. Envío a destinatarios sin conexión e historial al cambiar de móvil.
6. Vinculación del cifrado con el remitente, la conversación y el ID del mensaje (datos asociados de AES-GCM).
7. Revisión externa del diseño.

## Alternativas descartadas

- **E2EE en la v1:** pone en riesgo el plazo de 12 semanas.
- **MLS o Signal mediante librerías existentes:** era la recomendación técnica, porque sus protocolos ya resuelven los puntos 1 a 5 casi por completo. El autor prefiere evolucionar su librería. El campo de algoritmo permite revisar esta decisión sin cambiar el protocolo.

## Consecuencias

- El server no puede buscar en los mensajes ni generar miniaturas o vistas previas. La búsqueda, si llega, será local.
- Los datos que el server necesita para funcionar van fuera del sobre: remitente, conversación, hora e IDs de las imágenes adjuntas. Seguirán visibles para él incluso con E2EE.
