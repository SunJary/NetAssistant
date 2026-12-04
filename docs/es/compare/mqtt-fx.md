---
title: "Alternativa a MQTT.fx: cliente MQTT gratuito y ligero"
description: MQTT.fx 5.x es un cliente Java comercial de Softblade con prueba gratuita; NetAssistant es una alternativa gratuita y de código abierto a MQTT 3.1.1 / 5.0 con TLS y TCP/UDP.
head:
  - - script
    - type: application/ld+json
    - |
      {
        "@context": "https://schema.org",
        "@type": "FAQPage",
        "mainEntity": [
          {
            "@type": "Question",
            "name": "¿MQTT.fx es gratuito?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Hoy 5.x es un producto comercial con prueba gratuita y demostración; la antigua versión gratuita 1.x es heredada, con condiciones según el sitio oficial."
            }
          },
          {
            "@type": "Question",
            "name": "¿Puede NetAssistant sustituir a MQTT.fx?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Puede hacerlo en escenarios gratuitos y ligeros y en depuración mixta de TCP/UDP más MQTT; mantén MQTT.fx cuando dependas de la cadena de herramientas 5.0 completa, de scripting o de una licencia que ya tengas."
            }
          },
          {
            "@type": "Question",
            "name": "¿Cuál es la mayor diferencia entre ambos?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "MQTT.fx es un cliente Java comercial; NetAssistant es una aplicación nativa en Rust, gratuita y de código abierto, de unos 20 MB, que también incluye depuración TCP/UDP."
            }
          },
          {
            "@type": "Question",
            "name": "¿NetAssistant es compatible con MQTT 5.0?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Admite Clean Start, caducidad de sesión, receive maximum y códigos de motivo; las funciones avanzadas no están disponibles."
            }
          },
          {
            "@type": "Question",
            "name": "¿Es difícil migrar desde MQTT.fx?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "No. Introduce el mismo broker y la misma cuenta, configura TLS y suscríbete a tus temas originales; cuando ambos se conectan a la vez, los ID de cliente deben ser distintos."
            }
          }
        ]
      }
---

# Alternativa a MQTT.fx: gratuito, de código abierto o comercial

MQTT.fx es uno de los primeros clientes MQTT gráficos que probaron muchos desarrolladores de IoT; la versión 5.x se ofrece ahora comercialmente por Softblade con una prueba gratuita. NetAssistant no intenta igualarlo función por función. Sigue un camino distinto como alternativa gratuita y de código abierto a MQTT.fx: unos 20 MB de memoria, una aplicación de escritorio nativa y depuración TCP/UDP y MQTT en un solo lugar.

## Qué es MQTT.fx hoy

- **Producto comercial**: MQTT.fx 5.x requiere una licencia, y el sitio oficial ofrece prueba gratuita y sesiones de demostración; el plazo y el precio exactos los fija el sitio oficial
- **Cliente de escritorio Java**: multiplataforma, con perfiles de conexión, exploración de temas, edición de mensajes, QoS, retain y TLS
- **Funciones de MQTT 5**: la documentación oficial describe capacidades de MQTT 5, y su completitud depende de la documentación y la versión oficiales
- **Tutoriales antiguos**: muchos tutoriales de 1.x en línea se refieren a la versión gratuita anterior, cuyo modelo de licencia difiere del 5.x actual

## En qué se diferencia NetAssistant

- **Gratuito y de código abierto**: Apache-2.0, todas las funciones disponibles, sin periodo de prueba ni gestión de licencias
- **Rust nativo**: no es un envoltorio Java ni Electron, unos 20 MB de memoria y más ligero en máquinas de campo de bajas prestaciones y escritorios remotos
- **Alcance de protocolo más amplio**: cliente y servidor TCP/UDP, además de MQTT 3.1.1 / 5.0 sobre TCP, TLS y WebSocket
- **Control TLS más fino**: raíces del sistema / CA personalizada / verificación omitida, con un certificado de cliente para TLS mutuo
- **Límites claros**: sin scripting, sin cliente independiente de protocolo WebSocket y sin funciones avanzadas de 5.0; pensado para verificar funcionalidad más que para ser un banco de trabajo completo

## Tabla comparativa

| Dimensión | NetAssistant | MQTT.fx 5.x |
| ---- | ---- | ---- |
| Licencia y coste | Apache-2.0, gratuito | Licencia comercial con prueba |
| Stack | Rust nativo | Cliente de escritorio Java |
| Uso de recursos | Unos 20 MB de memoria | Depende de la instancia en ejecución |
| Alcance de protocolo | TCP/UDP + MQTT | MQTT |
| Versión de MQTT | 3.1.1 / 5.0 (básicos de 5.0) | 3.1.1 / 5.0 (según la documentación oficial) |
| TLS / TLS mutuo | Compatible | Compatible |
| Exploración de temas | Flujo de mensajes + etiquetas de tema + búsqueda | Navegador de temas + editor de mensajes |
| Scripting y 5.0 avanzado | No compatible | Según la versión oficial |
| Pruebas de carga MQTT | No compatible | Fuera del alcance de esta página |

## Cuándo quedarse con MQTT.fx

- Ya has comprado una licencia y el flujo de trabajo de tu equipo gira en torno a ella
- Necesitas una edición de propiedades de MQTT 5 más completa y herramientas avanzadas
- Necesitas scripting o procesamiento de mensajes más complejo
- Estás más acostumbrado a su navegador de temas y su editor de mensajes

## Cuándo cambiar a NetAssistant

- No quieres comprar una licencia para depuraciones puntuales, o necesitas una herramienta de código abierto que puedas distribuir libremente
- La máquina tiene poca memoria, o el cliente permanece abierto por escritorio remoto durante largos periodos
- En el mismo sitio conviven protocolos privados TCP/UDP y MQTT
- Necesitas mTLS, una CA personalizada o los códigos de motivo de MQTT 5 para una solución de problemas básica
- Solo necesitas verificar conexiones, suscripciones, publicación y contenido de mensajes

## Migrar desde MQTT.fx

1. Crea una conexión MQTT en NetAssistant e introduce el mismo broker, puerto y cuenta
2. Configura TLS según el origen del certificado; si el broker usa 8883, elige mqtts:// (8883)
3. Suscríbete a los temas o comodines que usabas en MQTT.fx
4. Reproduce una publicación en el área de envío, busca palabras clave en la vista de mensajes y exporta JSON cuando sea necesario
5. Cuando ambos clientes se conectan a la vez, los ID de cliente deben ser distintos

MQTT.fx es una marca registrada de Softblade GmbH. Esta página solo compara productos y no tiene ninguna afiliación con Softblade.

## Preguntas frecuentes

### ¿MQTT.fx es gratuito?

Hoy 5.x es un producto comercial con prueba gratuita y demostración; la antigua versión gratuita 1.x es heredada, con condiciones según el sitio oficial.

### ¿Puede NetAssistant sustituir a MQTT.fx?

Puede hacerlo en escenarios gratuitos y ligeros y en depuración mixta de TCP/UDP más MQTT; mantén MQTT.fx cuando dependas de la cadena de herramientas 5.0 completa, de scripting o de una licencia que ya tengas.

### ¿Cuál es la mayor diferencia entre ambos?

MQTT.fx es un cliente Java comercial; NetAssistant es una aplicación nativa en Rust, gratuita y de código abierto, de unos 20 MB, que también incluye depuración TCP/UDP.

### ¿NetAssistant es compatible con MQTT 5.0?

Admite Clean Start, caducidad de sesión, receive maximum y códigos de motivo; las funciones avanzadas no están disponibles.

### ¿Es difícil migrar desde MQTT.fx?

No. Introduce el mismo broker y la misma cuenta, configura TLS y suscríbete a tus temas originales; cuando ambos se conectan a la vez, los ID de cliente deben ser distintos.

## Páginas relacionadas

- Diferencias con MQTTX: [comparación como alternativa a MQTTX](/es/comparison-mqttx)
- Diferencias con MQTT Explorer: [comparación con MQTT Explorer](/es/compare/mqtt-explorer)
- Funciones y parámetros: [cliente MQTT](/es/mqtt-client)
- Colección de preguntas: [preguntas frecuentes sobre MQTT](/es/mqtt-faq)
- [Descargar NetAssistant](/es/download)
