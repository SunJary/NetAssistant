---
title: "Pruebas de carga TCP/UDP - QPS y latencia p99"
description: "Pruebas de carga TCP/UDP con modos Ping-Pong y de throughput, conexiones cortas/largas, plantillas de payload, QPS en tiempo real, latencia p50/p95/p99 y exportación CSV."
head:
  - - script
    - type: application/ld+json
    - |
      {
        "@context": "https://schema.org",
        "@graph": [
          {
            "@type": "SoftwareApplication",
            "name": "NetAssistant",
            "applicationCategory": "DeveloperApplication",
            "operatingSystem": "Windows 10+, macOS 10.15+, Linux",
            "description": "Una herramienta de depuración de red con un motor de carga TCP/UDP integrado, modos Ping-Pong y de throughput, QPS en tiempo real, latencia p50/p95/p99 y exportación CSV.",
            "url": "https://netassistant.trydo.top/es/tcp-stress-test",
            "downloadUrl": "https://github.com/SunJary/NetAssistant/releases",
            "license": "https://www.apache.org/licenses/LICENSE-2.0",
            "offers": { "@type": "Offer", "price": "0", "priceCurrency": "USD" }
          },
          {
            "@type": "FAQPage",
            "mainEntity": [
              {
                "@type": "Question",
                "name": "¿Cómo hago una prueba de carga a un servidor TCP?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Abre la página de carga, introduce el destino, la concurrencia, la tasa de envío y el payload, elige el modo y el tipo de conexión, y luego inicia."
                }
              },
              {
                "@type": "Question",
                "name": "¿Debo fijarme en el QPS o en la latencia p99?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "En ambos. El QPS muestra el throughput; el p99 muestra la latencia de cola. Mirar solo uno puede llevar a una conclusión errónea."
                }
              },
              {
                "@type": "Question",
                "name": "¿Admite pruebas de carga UDP?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Sí, tanto TCP como UDP admiten los modos Ping-Pong y de throughput."
                }
              },
              {
                "@type": "Question",
                "name": "¿Admite conexiones cortas?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Sí. Las conexiones cortas crean una conexión nueva por solicitud; las conexiones largas las reutilizan."
                }
              },
              {
                "@type": "Question",
                "name": "¿Puedo exportar un informe?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Sí, exporta un CSV con el QPS, los percentiles de latencia y los motivos de fallo."
                }
              },
              {
                "@type": "Question",
                "name": "¿En qué se diferencia de JMeter o wrk?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "JMeter y wrk son mejores para scripting, pruebas distribuidas y CI. NetAssistant es mejor para la validación gráfica de TCP/UDP sin procesar."
                }
              }
            ]
          }
        ]
      }
---

# Pruebas de carga TCP/UDP: QPS, latencia p99 y desglose de fallos

No puedes juzgar si un servidor soporta la concurrencia por intuición. NetAssistant incluye un motor de carga TCP/UDP integrado: introduce el destino, la concurrencia y el payload, y observa el QPS, la latencia p50/p95/p99 y los motivos de fallo sin instalar JMeter, wrk ni escribir un script.

El motor se ejecuta de forma independiente, usa un token bucket para controlar la tasa de envío y admite modos Ping-Pong y de throughput con conexiones cortas o largas.

> [Descargar NetAssistant](/es/download) · [Guía de pruebas de carga](/es/guide/stress) · [Todas las funciones](/es/features)

![Configuración de la prueba de carga](../../assets/screenshots/en/screenshot_udp_stress_dark.png)

## Cuándo usarlo

- **Tu propio servidor TCP/UDP**: validar el throughput y la latencia bajo concurrencia
- **Concurrencia de dispositivos**: simular muchos clientes que se conectan, envían heartbeats y se reconectan
- **Pruebas de resistencia (soak)**: enviar tráfico durante mucho tiempo y observar fallos, desconexiones y uso de recursos
- **Comparación antes/después**: comparar QPS y p99 con la misma configuración

## Dos modos

| Modo | Comportamiento | Métricas | Ideal para |
| ---- | ---- | ---- | ---- |
| Ping-Pong | Enviar y esperar una respuesta | RTT, p50/p95/p99, latencia media/máx. | Protocolos de petición-respuesta y rendimiento de API |
| Throughput | Enviar sin esperar | QPS, tasa de éxito, tráfico | Throughput máximo y push unidireccional |

Las conexiones pueden ser **de corta duración** (conexión nueva por solicitud) o **de larga duración** (reutilizar conexiones). Las conexiones cortas capturan el coste de establecimiento; las largas son mejores para un throughput sostenido.

## Pasos de configuración

1. Abre la pestaña **Carga**
2. Introduce la dirección de destino, el puerto, los clientes concurrentes, la tasa de envío y el payload
3. Usa plantillas de payload para que las solicitudes no sean todas idénticas
4. Define opcionalmente un fin de línea (heredar / ninguno / LF / CRLF)
5. Elige el modo de carga y el modo de conexión
6. Inicia la prueba; la configuración se guarda y se restaura la próxima vez

## Plantillas de payload

| Plantilla | Significado |
| ---- | ------- |
| `${seq}` | Número de secuencia global |
| `${worker_id}` | ID del worker |
| `${counter}` | Contador local |
| `${timestamp}` | Marca de tiempo |
| `${uuid}` | UUID aleatorio |
| `${random:min:max}` | Entero aleatorio |

Las plantillas ayudan a evitar la deduplicación, el almacenamiento en caché o la coalescencia del lado del servidor que podrían sesgar los resultados.

## Métricas en tiempo real

- **QPS**: actual y máximo
- **Estadísticas de envío**: total / éxito / fallo
- **Estadísticas de conexión**: activas (actual/máximo), desconexiones/reconexiones
- **Tráfico**: bytes enviados y recibidos
- **Percentiles de latencia**: p50 / p95 / p99 / media / máx. (solo Ping-Pong)
- **Desglose de fallos**: fallo de conexión / fallo de envío / tiempo de espera de recepción / cierre por el interlocutor / fallo de checksum

![Resultados de la prueba de carga](../../assets/screenshots/en/screenshot_stress.png)

El desglose de fallos es más útil que un simple recuento: los fallos de conexión suelen indicar problemas de puerto, firewall o backlog; los tiempos de espera de recepción sugieren un servidor lento; los errores de cierre por el interlocutor apuntan a desconexiones del lado del servidor.

## Informes CSV

Exporta un informe CSV tras la prueba con el QPS, los percentiles de latencia, los recuentos de éxito/fallo y los motivos de fallo. Puedes detener una prueba en curso en cualquier momento.

## NetAssistant frente a JMeter y wrk

| Dimensión | NetAssistant | JMeter / wrk |
| ---- | ---- | ---- |
| Forma | GUI, lista para usar | Basado en scripts/configuración |
| Protocolo | TCP/UDP sin procesar | Mayormente HTTP; TCP mediante plugins o scripts |
| Curva de aprendizaje | Baja, rellenar parámetros | Mayor, requiere escenarios y scripts |
| Pruebas distribuidas | No | Sí |
| Integración con CI | No adecuada | Adecuada |
| Mejor fase | Desarrollo, validación rápida | Programas completos de pruebas de carga y regresiones |

NetAssistant es para **pruebas de carga rápidas durante el desarrollo**, no un sustituto de JMeter o wrk. Usa una plataforma de pruebas de carga dedicada para pruebas distribuidas, con scripting y regresiones a largo plazo.

## Consejos prácticos

- Haz un calentamiento con poca carga antes de aumentar la concurrencia
- Mantén el generador de carga y el destino en el mismo segmento de red cuando sea posible
- Vigila la CPU, la memoria, el número de conexiones y los registros de errores del servidor durante la prueba
- Usa conexiones largas para el throughput y cortas para el coste de establecimiento
- Nunca hagas pruebas de carga a servicios para los que no tengas permiso

## Preguntas frecuentes

### ¿Cómo hago una prueba de carga a un servidor TCP?

Abre la página de carga, introduce el destino, la concurrencia, la tasa de envío y el payload, elige el modo y el tipo de conexión, y luego inicia.

### ¿Debo fijarme en el QPS o en la latencia p99?

En ambos. El QPS muestra el throughput; el p99 muestra la latencia de cola. Mirar solo uno puede llevar a una conclusión errónea.

### ¿Admite pruebas de carga UDP?

Sí, tanto TCP como UDP admiten los modos Ping-Pong y de throughput.

### ¿Admite conexiones cortas?

Sí. Las conexiones cortas crean una conexión nueva por solicitud; las conexiones largas las reutilizan.

### ¿Puedo exportar un informe?

Sí, exporta un CSV con el QPS, los percentiles de latencia y los motivos de fallo.

### ¿En qué se diferencia de JMeter o wrk?

JMeter y wrk son mejores para scripting, pruebas distribuidas y CI. NetAssistant es mejor para la validación gráfica de TCP/UDP sin procesar.

## Páginas relacionadas

- [Guía de pruebas de carga](/es/guide/stress)
- [Herramienta de depuración TCP](/es/tcp-debug-tool)
- [Paquetes pegados en TCP](/es/tcp-sticky-packet)
- [Todas las funciones](/es/features)
- [Descargar NetAssistant](/es/download)
