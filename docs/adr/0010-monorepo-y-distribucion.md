# 0010. Monorepo, Apache-2.0 y compilaciones propias

- Estado: Aceptado
- Fecha: 2026-12-02

## Contexto

Server y cliente comparten el esquema del protocolo. Además, si la app no llega a publicarse en una tienda, los usuarios deben poder instalarla igualmente.

## Decisión

- Un monorepo público con server, cliente, protocolo y documentación, bajo Apache-2.0.
- Cada versión publica en GitHub Releases una APK firmada, y la imagen Docker del server en un registro público.
- Cualquiera puede compilar su propia APK o IPA. El identificador, el nombre y la firma se configuran sin tocar el código.
- El nombre de trabajo es **SmokeChat**. El definitivo se elige antes de la prueba cerrada en Google Play, tras comprobar tiendas, dominios y marcas.

## Alternativas descartadas

- **Un repositorio por componente:** un cambio de protocolo exigiría coordinar varios repositorios y versiones.
- **AGPL:** obligaría a compartir las modificaciones del server, a cambio de frenar la reutilización. No es una prioridad del proyecto.

## Consecuencias

- Las claves de firma nunca entran en el repositorio.
- Una APK firmada con otra clave no actualiza la instalada: hay que desinstalarla, y se pierde lo que no esté en el server. Esto puede afectar a quien pase de GitHub a Google Play, así que la estrategia de firma se decide antes de la primera versión pública.
- En iOS, una compilación propia necesita una cuenta de Apple. Con una gratuita caduca a los pocos días y no puede usar push.
