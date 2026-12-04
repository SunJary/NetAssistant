---
title: "Pruebas de carga - QPS y percentiles de latencia"
description: "Guía de pruebas de carga TCP/UDP de NetAssistant: modos Ping-Pong y de throughput, plantillas con variables, QPS en tiempo real, latencia p50/p95/p99 y exportación de informes CSV."
---

# Pruebas de carga

NetAssistant incluye un motor de pruebas de carga TCP/UDP de alta concurrencia para evaluar el throughput concurrente, la distribución de latencia y la estabilidad de un servidor. El motor es una capa de lógica independiente sin dependencia de GPUI y usa un token bucket para un control preciso de la tasa de envío.

Para conocer la capacidad general, en qué se diferencia de JMeter/wrk y cuándo usarlo, consulta [Pruebas de carga TCP/UDP](/es/tcp-stress-test).

## Configurar una prueba

1. Cambia a la página de pruebas de carga mediante la entrada «Carga» de la barra de pestañas
2. Rellena la dirección de destino, el puerto, el número de clientes concurrentes, la tasa de envío y el contenido del mensaje
3. El contenido del mensaje admite plantillas con variables (ver más abajo)
4. Opcionalmente define el «Trailer» (Heredar / Ninguno / LF / CRLF), que se añade a cada paquete al enviar; «Heredar» sigue el ajuste de sufijo del panel de mensajes
5. Elige el modo de prueba y el modo de conexión
6. Haz clic en iniciar; la configuración de la prueba de carga se guarda automáticamente y se restaura la próxima vez que la abras

![Configuración de una prueba de carga (modo oscuro)](../../../assets/screenshots/en/screenshot_udp_stress_dark.png)

## Modos de prueba

| Modo | Descripción | Caso de uso |
| ---- | ----------- | -------- |
| Ping-Pong (ida y vuelta) | Espera una respuesta tras cada envío y recopila la latencia RTT (p50/p95/p99/media/máx.) | Pruebas de rendimiento de API |
| Throughput | Solo envía, sin esperar respuestas, sin estadísticas de latencia | Pruebas de throughput máximo |

Modos de conexión: **conexión corta** (una nueva conexión por solicitud) y **conexión larga**.

## Plantillas con variables

El contenido del mensaje admite las siguientes plantillas con variables, que se sustituyen dinámicamente en cada envío:

| Plantilla | Significado |
| -------- | ------- |
| `${seq}` | Número de secuencia global |
| `${worker_id}` | ID del hilo de trabajo |
| `${counter}` | Contador local |
| `${timestamp}` | Marca de tiempo |
| `${uuid}` | UUID aleatorio |
| `${random:min:max}` | Entero aleatorio |

## Métricas en tiempo real

Mientras la prueba se ejecuta, el panel de carga muestra en tiempo real:

- **QPS**: valor actual y máximo
- **Estadísticas de envío**: total enviado / correcto / fallido
- **Estadísticas de conexión**: conexiones activas (actual/máximo), desconexiones/reconexiones
- **Estadísticas de tráfico**: bytes enviados y recibidos
- **Percentiles de latencia**: p50 / p95 / p99 / media / máx. (solo modo Ping-Pong)
- **Desglose de fallos**: fallo de conexión / fallo de envío / tiempo de espera de recepción / cierre por el interlocutor / fallo de verificación, para localizar cuellos de botella rápidamente

![Resultados de la prueba de carga](../../../assets/screenshots/en/screenshot_stress.png)

## Exportación de informes

Una vez terminada la prueba, puedes exportar un informe detallado de estadísticas en formato CSV; haz clic en el botón de detención en cualquier momento para terminar una prueba en curso.

## Páginas relacionadas

- [Pruebas de carga TCP/UDP: capacidades y modos](/es/tcp-stress-test)
- [Tutorial de depuración TCP/UDP](/es/guide/tcp-udp)
- [Primeros pasos](/es/guide/)
- [Todas las funciones](/es/features)
