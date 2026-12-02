# 0009. Retención, archivo y borrado para todos

- Estado: Aceptado; los detalles marcados con (P) son propuestos
- Fecha: 2026-12-02

## Contexto

Cada grupo debe poder decidir cuánto guarda. El autor quiere poder recuperar lo eliminado por el autoborrado durante un tiempo limitado.

## Decisión

Son tres mecanismos distintos:

| Mecanismo | Qué hace | Por defecto |
|---|---|---|
| **Autoborrado** | Elimina mensajes e imágenes con más de 7, 30, 90 o 365 días, en todo el server y en los móviles | Desactivado (retención indefinida) |
| **Archivo** | Guarda en un fichero lo que el autoborrado va a eliminar | Hasta 30 archivos, con el TTL del autoborrado y un máximo de 30 días |
| **Borrar para todos** | Elimina al momento el contenido de un mensaje y deja una marca. **No se archiva** | Siempre disponible para el autor del mensaje |

- El administrador puede cambiar el número de archivos y su TTL, también por encima de 30 días.
- Las copias completas para recuperación ante desastres son independientes ([operación](../specs/08-operacion.md#copias-completas)).
- El autoborrado se ejecuta una vez al día y genera un archivo por ejecución, si hay algo que eliminar.
- (P) En la v1 el archivo se puede inspeccionar y exportar, pero no reinsertar en los chats.

## Alternativas descartadas

- **Archivar también "borrar para todos":** el usuario creería eliminado algo que el administrador puede recuperar.
- **TTL del archivo siempre igual al del autoborrado:** con 365 días, lo "borrado" podría durar dos años.
- **Un solo archivo por defecto:** era la idea inicial, pero cada purga diaria sustituiría al anterior y solo se podría recuperar lo eliminado el último día.
- **Plazos por conversación:** se deja para después de la v1.

## Consecuencias

- Con una purga diaria, 30 archivos cubren los 30 días del TTL por defecto. Ocupan más disco que uno solo, y el administrador puede reducirlos.
- Un mensaje borrado para todos puede seguir en una copia completa anterior hasta que esta se elimine. La documentación debe decirlo.
- El borrado en un móvil sin conexión se aplica cuando vuelve a conectarse. El autoborrado local puede aplicarse sin conexión.
