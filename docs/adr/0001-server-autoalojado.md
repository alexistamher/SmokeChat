# 0001. Un server autoalojado por grupo, sin federación

- Estado: Aceptado
- Fecha: 2026-12-02

## Contexto

Cada grupo de usuarios (familia, equipo, comunidad) debe tener un server privado y alojarlo donde quiera.

## Decisión

Cada grupo despliega su propia instancia, pensada para unos 500 usuarios. Los servers no se comunican entre sí. La app puede estar conectada a varios servers a la vez, con una cuenta independiente en cada uno.

## Alternativas descartadas

- **Un server central multi-tenant:** más fácil de operar, pero los datos de todos los grupos quedarían en manos del autor.
- **Una instancia por grupo operada por el autor:** traslada al autor el coste y el mantenimiento.
- **Federación:** exige identidad global, confianza entre servers y moderación cruzada. No aporta nada al objetivo.

## Consecuencias

- Instalar y actualizar el server debe ser sencillo para alguien con un VPS barato.
- El autor no controla cuándo se actualiza cada server, así que app y server de versiones distintas deben entenderse ([protocolo](../specs/03-protocolo.md#versiones)).
- Toda la base de datos local del cliente se separa por cuenta y server.
- No hay recuperación central de cuentas: cada administrador responde de su server.
