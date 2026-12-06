# Prueba de notificaciones en Android

Comprueba si una conexión persistente entrega mensajes a tiempo con el móvil en reposo. Los criterios están en la [spec de notificaciones](../../docs/specs/07-notificaciones.md#prueba-de-la-semana-1). Es código desechable: no se reutiliza en el producto.

## Preparar

1. Conecta el móvil por USB con la depuración activada e instala la app:

   ```sh
   cd android
   ./gradlew :app:installDebug
   ```

2. Arranca el server en el Mac, que debe quedar **enchufado y con la tapa abierta** toda la noche:

   ```sh
   cd echo-server
   export SPIKE_TOKEN=$(openssl rand -hex 16); echo $SPIKE_TOKEN
   caffeinate -i cargo run --release
   ```

   No lo reinicies durante una medición: los resultados en curso están en memoria. El detalle queda en `events.csv`.

3. Averigua la IP del Mac con `ipconfig getifaddr en0` (o `en1`, según el Mac) y configura cada móvil, conectado a la misma wifi:

   ```sh
   adb -s <serie> shell am start -n dev.smokechat.spike/.MainActivity \
     --es url http://<IP>:8080 --es token <token> --es device pixel6
   ```

   Usa un nombre distinto por móvil, por ejemplo `pixel6` y `motoz2`.

4. Pulsa **Iniciar** y comprueba que pone "Servicio: conectado".

## Medir

1. Carga el móvil, **desconéctalo del cable** y empieza de cero:

   ```sh
   curl -X POST -H "Authorization: Bearer $SPIKE_TOKEN" http://localhost:8080/reset/pixel6
   ```

2. Apaga la pantalla y deja el móvil quieto 8 horas.
3. Antes de tocarlo o cargarlo, guarda el resultado:

   ```sh
   curl -H "Authorization: Bearer $SPIKE_TOKEN" http://localhost:8080/report
   ```

El retraso incluye la confirmación de vuelta, y los mensajes pendientes cuentan con su antigüedad actual. "Muestras en Doze" a 0 indica que el móvil no llegó al reposo profundo, y esa medición no responde a la pregunta.

## Mediciones

| Nº | Red | Exención de batería | Qué responde |
|---|---|---|---|
| 0 | Wifi | App detenida | Consumo normal del móvil, para comparar |
| 1 | Wifi | No | ¿Basta el servicio en primer plano? |
| 2 | Datos | No | ¿Corta el operador la conexión? Necesita un server accesible por HTTPS |
| 3 | La que falle | Sí | Solo si falla la 1 o la 2 |

En la medición 0, anota la batería al empezar y al acabar. Aparte, con la app conectada, prueba a cambiar de wifi a datos y a reiniciar el móvil.

El server envía un mensaje cada 1–15 minutos y un latido cada 4. Se cambia con `GAP_MIN_S`, `GAP_MAX_S` y `HEARTBEAT_S`.

## Resultados

### Emulador, Android 17 (2026-12-02)

Solo valida la herramienta, no responde a la pregunta.

| Caso | Resultado |
|---|---|
| Entrega normal | Todos los mensajes notificados y confirmados |
| Doze forzado, sin exención | Todos confirmados, sin retraso apreciable |
| 25 s en modo avión | Los pendientes llegaron al reconectar |
| Reinicio | El servicio arrancó solo y se reconectó |
| Detención forzada desde ajustes | Al volver a abrir la app, Android puede impedir el arranque automático. Hay que pulsar Iniciar |

### Móviles físicos, pruebas cortas (2026-12-02)

Pixel 6 con Android 17 y Moto Z2 Force con Android 9, por wifi, **conectados al cable** y sin exención de batería. Mensajes cada 5–12 s y latido cada 30 s. No sustituyen a la medición de 8 horas, porque con tráfico tan frecuente la conexión apenas descansa.

| Caso | Pixel 6 | Moto Z2 Force |
|---|---|---|
| 2 minutos con Doze forzado | 16 de 16, máximo 1,0 s | 15 de 15, máximo 0,2 s |
| 25 s sin wifi | Llegaron todos; máximo 19,7 s | Llegaron todos; máximo 28,7 s |

### Móviles físicos, 8 horas

Pendiente.
