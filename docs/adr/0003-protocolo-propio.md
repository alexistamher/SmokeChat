# 0003. Protocolo propio con Protobuf sobre WebSocket

- Estado: Aceptado
- Fecha: 2026-12-02

## Contexto

Mostrar mensajería en tiempo real fiable es parte del objetivo del portafolio. Había interés en XMPP, que es un protocolo y puede usar WebSocket como transporte.

## Decisión

- Protocolo propio, con mensajes Protobuf en tramas binarias de WebSocket para el chat.
- HTTP para lo que no es tiempo real: registro, login y archivos.
- Un único esquema `.proto` genera los tipos del server y del cliente.
- De XMPP se toman tres ideas: acuses de recibo, recuperación tras un corte y archivo de mensajes en el server.

## Alternativas descartadas

- **XMPP:** aporta interoperabilidad, que no se necesita, a cambio de XML y de elegir e implementar muchas extensiones.
- **Matrix:** está pensado para la federación, y su lógica de sincronización ya viene resuelta.
- **JSON:** es más fácil de inspeccionar, pero no obliga a que server y cliente compartan tipos. Para depurar habrá una herramienta que muestre las tramas en texto, sin contenido.

## Consecuencias

- Solo funcionan clientes hechos para este server.
- La compatibilidad entre versiones es responsabilidad nuestra: CI rechazará los cambios incompatibles del esquema.
