---
title: "Preguntas frecuentes sobre MQTT: cliente, puertos, TLS y suscripciones"
description: "Preguntas frecuentes del cliente MQTT: cómo elegir cliente, el puerto MQTT predeterminado (1883 o 8883), IDs de cliente, TLS, retain, QoS y por qué no llegan mensajes tras suscribirse."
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
            "name": "¿Qué es un cliente MQTT?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Un cliente MQTT es una herramienta que se conecta a un broker, se suscribe a temas, publica mensajes y muestra el tráfico. Úsalo para verificar los reportes de dispositivos y los comandos de plataforma durante la integración de dispositivos, o para reproducir un problema durante el desarrollo de la plataforma."
            }
          },
          {
            "@type": "Question",
            "name": "¿Qué cliente MQTT es el mejor?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Ninguna herramienta cubre todos los escenarios. Para publicar y suscribirse a diario, un cliente ligero ahorra recursos; la vista Temas de NetAssistant filtra el flujo por tema exacto o prefijo, mientras que mapear la estructura de mensajes retenidos de un broker sigue siendo más directo en MQTT Explorer."
            }
          },
          {
            "@type": "Question",
            "name": "¿NetAssistant es gratuito?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Sí, gratuito y de código abierto bajo Apache-2.0, sin periodo de prueba ni gestión de licencias."
            }
          },
          {
            "@type": "Question",
            "name": "¿Qué plataformas son compatibles?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Windows 10/11, Ubuntu 22.04 o posterior y macOS 10.15 o posterior, tanto en x64 como en ARM64."
            }
          },
          {
            "@type": "Question",
            "name": "¿Cuál es el puerto MQTT predeterminado?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "MQTT sin cifrar usa 1883 de forma predeterminada, TLS usa 8883 y WebSocket suele usar 8083/8084. NetAssistant admite los cuatro mediante mqtt://, mqtts://, ws:// y wss://, con una ruta WebSocket configurable (por defecto /mqtt)."
            }
          },
          {
            "@type": "Question",
            "name": "¿Se puede reutilizar un ID de cliente?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "No: un ID de cliente debe ser único en el mismo broker. Si se reutiliza, la conexión más reciente expulsa a la anterior; duplicar una conexión genera un nuevo ID automáticamente."
            }
          },
          {
            "@type": "Question",
            "name": "¿MQTT 3.1.1 o 5.0?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Usa 3.1.1 para dispositivos y brokers antiguos o para publicar y suscribirse de forma básica; usa 5.0 cuando necesites caducidad de sesión, receive maximum y códigos de motivo más específicos. NetAssistant usa 5.0 de forma predeterminada."
            }
          },
          {
            "@type": "Question",
            "name": "¿Cómo configuro TLS para MQTT?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Elige mqtts:// (8883) o wss:// (8084); después selecciona raíces del sistema para una CA pública, una CA personalizada para una privada, o verificación omitida solo para pruebas temporales con certificados autofirmados; añade un certificado de cliente y una clave privada cuando se requiera TLS mutuo."
            }
          },
          {
            "@type": "Question",
            "name": "¿Qué ocurre si se rechaza la conexión?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Primero confirma que el puerto es accesible y que la dirección, el tipo de conexión y el puerto coinciden, que el ID de cliente es único y que la cuenta tiene permisos; después usa el código de retorno CONNACK o el código de motivo de 5.0 para identificar la causa. Consulta la solución de problemas de MQTT."
            }
          },
          {
            "@type": "Question",
            "name": "¿Por qué no recibo mensajes después de suscribirme?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Una suscripción MQTT puede completarse correctamente y no entregar nada. Comprueba en orden: el conmutador de suscripción, si el tema de publicación coincide con el filtro, retain, QoS, la ACL del lado de publicación y la configuración de sesión; después haz una comprobación cruzada con mosquitto_sub u otro cliente."
            }
          },
          {
            "@type": "Question",
            "name": "¿Cómo borro un mensaje retenido?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Publica un payload vacío en el mismo tema con retain activado; el broker elimina entonces el mensaje retenido."
            }
          },
          {
            "@type": "Question",
            "name": "¿Por qué se duplican los mensajes QoS 1?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "QoS 1 es al menos una vez, así que la retransmisión o las reconexiones pueden entregar duplicados y la aplicación debe deduplicar; solo QoS 2 garantiza exactamente una vez."
            }
          },
          {
            "@type": "Question",
            "name": "¿Cuándo se envía el mensaje de última voluntad?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Solo en una desconexión anormal, por ejemplo una caída de red, un proceso terminado o un tiempo de espera de keep-alive; una desconexión intencionada no lo activa."
            }
          },
          {
            "@type": "Question",
            "name": "¿Cómo recibo mensajes sin conexión?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Usa un ID de cliente fijo y mantén una sesión persistente: desactiva la Sesión limpia para 3.1.1, o desactiva Clean Start con una caducidad de sesión mayor que 0 para 5.0, y el broker conserva los mensajes sin conexión."
            }
          },
          {
            "@type": "Question",
            "name": "¿NetAssistant admite pruebas de carga MQTT?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Todavía no. El motor de pruebas de carga de NetAssistant solo cubre TCP/UDP; usa MQTTX Bench o emqtt_bench para las pruebas de carga MQTT."
            }
          }
        ]
      }
---

# Preguntas frecuentes sobre MQTT: elección de cliente, conexiones y suscripciones

Esta página reúne las preguntas que más aparecen al elegir un cliente, conectarse y suscribirse o publicar, con una respuesta breve y un enlace a la página que lo explica en profundidad. Las instrucciones paso a paso están en las páginas temáticas; aquí no se repiten tutoriales largos.

## Elegir un cliente

### ¿Qué es un cliente MQTT?

Un cliente MQTT es una herramienta que se conecta a un broker, se suscribe a temas, publica mensajes y muestra el tráfico. Úsalo para verificar los reportes de dispositivos y los comandos de plataforma durante la integración de dispositivos, o para reproducir un problema durante el desarrollo de la plataforma.

### ¿Qué cliente MQTT es el mejor?

| Necesidad | Recomendación |
| ---- | ---- |
| Scripting, visualización de datos, 5.0 completo | MQTTX |
| Árbol de temas de todo el broker, limpieza de retenidos, gráficas numéricas | MQTT Explorer |
| Licencia comercial ya adquirida, cadena de herramientas 5.0 completa | MQTT.fx |
| Gratuito y de código abierto, ligero, flujo de mensajes + árbol de temas de la sesión, TCP/UDP y MQTT en una sola aplicación | NetAssistant |

Ninguna herramienta cubre todos los escenarios. Para publicar y suscribirse a diario, un cliente ligero ahorra recursos; la vista Temas de NetAssistant filtra el flujo por tema exacto o prefijo, mientras que mapear la estructura de mensajes retenidos de un broker sigue siendo más directo en MQTT Explorer.

### ¿NetAssistant es gratuito?

Sí, gratuito y de código abierto bajo Apache-2.0, sin periodo de prueba ni gestión de licencias.

### ¿Qué plataformas son compatibles?

Windows 10/11, Ubuntu 22.04 o posterior y macOS 10.15 o posterior, tanto en x64 como en ARM64.

## Preguntas de conexión

### ¿Cuál es el puerto MQTT predeterminado?

MQTT sin cifrar usa 1883 de forma predeterminada, TLS usa 8883 y WebSocket suele usar 8083/8084. NetAssistant admite los cuatro mediante mqtt://, mqtts://, ws:// y wss://, con una ruta WebSocket configurable (por defecto /mqtt).

### ¿Se puede reutilizar un ID de cliente?

No: un ID de cliente debe ser único en el mismo broker. Si se reutiliza, la conexión más reciente expulsa a la anterior; duplicar una conexión genera un nuevo ID automáticamente.

### ¿MQTT 3.1.1 o 5.0?

Usa 3.1.1 para dispositivos y brokers antiguos o para publicar y suscribirse de forma básica; usa 5.0 cuando necesites caducidad de sesión, receive maximum y códigos de motivo más específicos. NetAssistant usa 5.0 de forma predeterminada.

### ¿Cómo configuro TLS para MQTT?

Elige mqtts:// (8883) o wss:// (8084); después selecciona raíces del sistema para una CA pública, una CA personalizada para una privada, o verificación omitida solo para pruebas temporales con certificados autofirmados; añade un certificado de cliente y una clave privada cuando se requiera TLS mutuo.

### ¿Qué ocurre si se rechaza la conexión?

Primero confirma que el puerto es accesible y que la dirección, el tipo de conexión y el puerto coinciden, que el ID de cliente es único y que la cuenta tiene permisos; después usa el código de retorno CONNACK o el código de motivo de 5.0 para identificar la causa. Consulta la [solución de problemas de MQTT](/es/mqtt-troubleshooting).

## Suscribirse y publicar

### ¿Por qué no recibo mensajes después de suscribirme?

Una suscripción MQTT puede completarse correctamente y no entregar nada. Comprueba en orden: el conmutador de suscripción, si el tema de publicación coincide con el filtro, retain, QoS, la ACL del lado de publicación y la configuración de sesión; después haz una comprobación cruzada con `mosquitto_sub` u otro cliente.

### ¿Cómo borro un mensaje retenido?

Publica un payload vacío en el mismo tema con retain activado; el broker elimina entonces el mensaje retenido.

### ¿Por qué se duplican los mensajes QoS 1?

QoS 1 es al menos una vez, así que la retransmisión o las reconexiones pueden entregar duplicados y la aplicación debe deduplicar; solo QoS 2 garantiza exactamente una vez.

### ¿Cuándo se envía el mensaje de última voluntad?

Solo en una desconexión anormal, por ejemplo una caída de red, un proceso terminado o un tiempo de espera de keep-alive; una desconexión intencionada no lo activa.

### ¿Cómo recibo mensajes sin conexión?

Usa un ID de cliente fijo y mantén una sesión persistente: desactiva la Sesión limpia para 3.1.1, o desactiva Clean Start con una caducidad de sesión mayor que 0 para 5.0, y el broker conserva los mensajes sin conexión.

### ¿NetAssistant admite pruebas de carga MQTT?

Todavía no. El motor de pruebas de carga de NetAssistant solo cubre TCP/UDP; usa MQTTX Bench o `emqtt_bench` para las pruebas de carga MQTT.

## Siguientes pasos

- Conectarte a un broker desde cero: [tutorial de MQTT](/es/guide/mqtt)
- Capacidades y ajustes completos: [cliente MQTT](/es/mqtt-client)
- TLS y autenticación mutua: [MQTT TLS](/es/mqtt-tls)
- Sesiones y códigos de motivo de 5.0: [MQTT 5.0](/es/mqtt-5)
- Escenarios de prueba: [comprobaciones de QoS, retain y última voluntad](/es/mqtt-testing)
- Instalación por plataforma: [Windows](/es/download), [macOS](/es/download), [Linux](/es/download)
- Diferencias con MQTT.fx: [comparación con MQTT.fx](/es/compare/mqtt-fx)
- Todas las opciones: [comparativa de clientes MQTT](/es/compare/)
- [Descargar NetAssistant](/es/download)
