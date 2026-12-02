# 09. Pruebas

## Criterio principal

Ante cortes de red, reinicios y reintentos en cualquier momento:
- **Nada se pierde:** un mensaje confirmado llega a todos los que pueden verlo.
- **Nada se duplica:** cada mensaje aparece una vez.
- **Nada se desordena:** todos ven los mensajes confirmados en el mismo orden.
- **Nada reaparece:** un mensaje borrado no vuelve a mostrarse.
- **Nada se filtra:** nadie recibe eventos fuera de su tramo visible.

Se excluye lo posterior a una copia cuando se restaura un server.

## Niveles

| Nivel | Qué comprueba |
|---|---|
| **Motor de sincronización** | Pruebas basadas en propiedades: secuencias aleatorias de envíos, cortes, duplicados y reinicios contra un server simulado. Todo fallo guarda su semilla para repetirlo |
| **Server** | Integración con PostgreSQL real: concurrencia, permisos, idempotencia, purga y archivo |
| **Extremo a extremo** | Clientes sin interfaz contra el server real, cortando conexiones y matando el proceso en puntos elegidos |
| **Contrato** | Cambios del esquema incompatibles y tramas de referencia leídas en Rust y Kotlin |
| **Interfaz** | Pocos recorridos: unirse, enviar, responder, borrar y reconectar |
| **Operación** | Instalar desde cero, actualizar, copiar y restaurar |
| **Carga** | 500 conexiones y un grupo de 500 miembros en la máquina objetivo |

## Casos obligatorios

1. El server guarda un mensaje y cae antes de responder `SendAck`.
2. El evento propio llega antes que su `SendAck`, y al revés.
3. Llega un evento en vivo mientras se descarga un hueco.
4. El móvil se cierra entre recibir un evento y guardarlo.
5. Se borra un mensaje mientras otro usuario está sin conexión.
6. Un usuario sale de un grupo, hay mensajes y vuelve a entrar.
7. El autoborrado se interrumpe en cada uno de sus pasos.
8. Se borra para todos un mensaje durante la purga: no debe quedar en el archivo.
9. Se restaura una copia con clientes que tienen `seq` más altos.
10. Se inicia sesión en otro móvil con mensajes pendientes en el primero.
11. Alguien ajeno a la conversación pide sus eventos o imágenes.
12. Dos usuarios abren a la vez el mismo chat 1 a 1.

## CI

- En cada cambio: formato, análisis estático, pruebas, compatibilidad del esquema, compilación de Android y arranque en el simulador de iOS.
- Cada noche: más iteraciones aleatorias y pruebas de extremo a extremo con fallos.
- Cada regla de estas specs debe tener al menos una prueba que la mencione.

## Trabajo con IA

- Se parte de una spec. Si el código la contradice, se corrige uno de los dos de forma explícita.
- Las pruebas de las reglas críticas se revisan antes que la implementación.
- Se registra qué propuso la IA, qué se corrigió y qué error detectó cada prueba. Es la base del caso de estudio, y no se reconstruye de memoria al final.
