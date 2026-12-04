---
title: "Herramienta de pruebas MQTT: QoS, retain, última voluntad y comodines"
description: Una herramienta de pruebas MQTT para QoS 0/1/2, retain y su borrado, última voluntad, suscripciones con comodines, comprobación de ACL y respuesta automática, con una nota clara de que las pruebas de carga MQTT no son compatibles.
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
            "name": "¿Cómo pruebo un mensaje de última voluntad en MQTT?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Configura el tema, el payload, el QoS y retain de la última voluntad en los ajustes adicionales, conéctate y luego suscríbete a ese tema desde otro cliente y fuerza la terminación del proceso o corta la red para romper la conexión de forma anormal; hacer clic en Desconectar es una desconexión normal y no activa la última voluntad."
            }
          },
          {
            "@type": "Question",
            "name": "¿Cómo borro un mensaje retenido?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Publica un payload vacío en el mismo tema con retain activado."
            }
          },
          {
            "@type": "Question",
            "name": "¿Por qué QoS 1 entrega mensajes duplicados?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "QoS 1 tiene semántica de al menos una vez; la retransmisión o las reconexiones pueden duplicar, así que deduplica en la aplicación."
            }
          },
          {
            "@type": "Question",
            "name": "¿Por qué no recibo mensajes con una suscripción con comodines?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Comprueba la coincidencia de niveles, la posición de `#`, si `+` ocupa un nivel completo y si los temas del sistema `$` se suscriben explícitamente."
            }
          },
          {
            "@type": "Question",
            "name": "¿Puedo hacer pruebas de carga MQTT?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "No. Las pruebas de carga solo se aplican a TCP/UDP; para pruebas de carga MQTT usa MQTTX Bench o emqtt_bench."
            }
          }
        ]
      }
---

# Herramienta de pruebas MQTT: verifica QoS, retain, última voluntad y comodines

Lo que realmente necesitas confirmar durante la integración rara vez es «¿puede conectarse?», sino «¿se perderán mensajes, se duplicarán, se podrán recuperar tras estar sin conexión y se aplican los permisos?». Los escenarios siguientes pueden hacerse con dos conexiones de NetAssistant (una suscrita y otra publicando), sin scripts adicionales.

## Antes de empezar

- Un broker que funcione; un Mosquitto local es suficiente. Para la configuración, consulta [el tutorial de MQTT](/es/guide/mqtt)
- Dos conexiones MQTT: una suscrita al tema objetivo y otra publicando
- Para observar el comportamiento sin conexión, usa un ID de cliente fijo y vigila Sesión limpia / Clean Start

## Verificar QoS 0/1/2

| QoS | Semántica | Qué observar |
| ---- | ---- | ---- |
| 0 | Como mucho una vez | El envío más rápido; los mensajes pueden perderse cuando la red es inestable, sin confirmación del broker |
| 1 | Al menos una vez | Los duplicados son posibles; desconectar y reconectar es una buena forma de observar la reentrega y los duplicados |
| 2 | Exactamente una vez | La mayor sobrecarga; no debería duplicar en condiciones normales |

Método de prueba: suscríbete a `test/qos/#`, publica el mismo payload con QoS 0/1/2 y compara el número de mensajes y los tiempos. Los duplicados en QoS 1 son un comportamiento que el protocolo permite, no un error del cliente; deduplica en el lado del negocio cuando sea necesario.

En 5.0, una publicación rechazada muestra el código de motivo en la notificación, por ejemplo `0x87` no autorizado o `0x97` cuota superada; en 3.1.1 solo ves un fallo de envío local y necesitas revisar los registros del broker.

## Probar retain

1. Publica un mensaje en `test/retain` con **retain** activado
2. Abre una conexión nueva y suscríbete a `test/retain`; el último mensaje retenido debería llegar de inmediato
3. Publica un payload vacío con retain activado para borrar el mensaje retenido de ese tema
4. Suscríbete de nuevo desde una conexión nueva y confirma que no llega nada

Nota: retain es un comportamiento del broker. Algunos brokers o plataformas en la nube lo desactivan, y una publicación puede devolver `0x9A` (retain no compatible).

## Probar la última voluntad

1. En los «Ajustes adicionales» de la conexión, activa la última voluntad y rellena tema, payload, QoS y retain
2. Suscríbete al tema de la última voluntad desde otra conexión
3. Tras conectar, fuerza la terminación del proceso de NetAssistant o corta la red y espera al tiempo de espera de keep-alive
4. El suscriptor debería recibir el mensaje de última voluntad

Hacer clic en «Desconectar» es una desconexión normal y no activa la última voluntad. NetAssistant no admite Will Delay de 5.0; la última voluntad se publica en cuanto el broker detecta la desconexión anormal. Si no llega, comprueba el permiso de publicación del tema de la última voluntad y el filtro de suscripción.

## Comodines y temas del sistema

| Filtro | Coincide con | No coincide con |
| ---- | ---- | ---- |
| `device/+/status` | `device/1/status` | `device/1/2/status`, `device/status` |
| `device/#` | `device`, `device/1/status` | Temas del sistema que empiezan por `$` |
| `$SYS/#` | `$SYS/broker/uptime` y similares | Temas de negocio normales |

`#` debe colocarse al final y `+` debe ocupar un nivel completo. Las suscripciones compartidas `$share/group/topic` no son compatibles y la suscripción falla.

## Probar ACL y permisos

Usa una cuenta restringida para verificar por separado la conexión, la suscripción y la publicación:

- Conexión rechazada: 5.0 devuelve `0x87`, 3.1.1 devuelve el código 5
- Suscripción rechazada: SUBACK `0x87` en 5.0; el conmutador de suscripción se desactiva automáticamente con un mensaje
- Publicación rechazada: PUBACK `0x87` en 5.0; la notificación de la esquina superior derecha muestra el tema y el motivo

Una ACL que permite suscribirse pero no publicar deja al suscriptor sin recibir nada; al solucionar problemas, confirma primero que el publicador tiene éxito.

## Mensajes sin conexión y sesiones

- 3.1.1: desactiva Sesión limpia, usa un ID de cliente fijo, suscríbete con QoS 1, desconecta, publica y vuelve a conectar para observar la reentrega
- 5.0: desactiva Clean Start, define una caducidad de sesión positiva (por ejemplo 300 segundos) y sigue los mismos pasos
- Con Sesión limpia / Clean Start activado, la sesión se borra al desconectar y los mensajes sin conexión no se reentregan

Los brokers tienen sus propios límites de longitud de cola sin conexión y política de caducidad; el resultado depende de la configuración del broker.

## Respuesta automática y envío periódico

- **Respuesta automática**: la respuesta se publica en el tema por el que llegó el mensaje, práctico para simular un dispositivo que responde a comandos de plataforma
- **Envío periódico**: envía en el tema de publicación actual con un intervalo, práctico para simular heartbeats o reportes periódicos

Ambas funciones reutilizan las capacidades de depuración existentes y no añaden scripting. Al probar la respuesta automática, evita un bucle en el que la respuesta vuelva a coincidir con la regla; acota la regla o baja la frecuencia si es necesario.

## Las pruebas de carga no son compatibles

Las pruebas de carga MQTT no son compatibles: el motor de carga solo se aplica a TCP/UDP, y el modo MQTT no ofrece pruebas de carga de número de conexiones, rendimiento ni latencia. Para pruebas de carga MQTT, usa MQTTX Bench, emqtt_bench o herramientas similares; esta herramienta está mejor orientada a la verificación funcional y a observar el comportamiento de una sola conexión.

## Preguntas frecuentes

### ¿Cómo pruebo un mensaje de última voluntad en MQTT?

Configura el tema, el payload, el QoS y retain de la última voluntad en los ajustes adicionales, conéctate y luego suscríbete a ese tema desde otro cliente y fuerza la terminación del proceso o corta la red para romper la conexión de forma anormal; hacer clic en Desconectar es una desconexión normal y no activa la última voluntad.

### ¿Cómo borro un mensaje retenido?

Publica un payload vacío en el mismo tema con retain activado.

### ¿Por qué QoS 1 entrega mensajes duplicados?

QoS 1 tiene semántica de al menos una vez; la retransmisión o las reconexiones pueden duplicar, así que deduplica en la aplicación.

### ¿Por qué no recibo mensajes con una suscripción con comodines?

Comprueba la coincidencia de niveles, la posición de `#`, si `+` ocupa un nivel completo y si los temas del sistema `$` se suscriben explícitamente.

### ¿Puedo hacer pruebas de carga MQTT?

No. Las pruebas de carga solo se aplican a TCP/UDP; para pruebas de carga MQTT usa MQTTX Bench o emqtt_bench.

## Páginas relacionadas

- Parámetros e interfaz: [cliente MQTT](/es/mqtt-client)
- Causas de fallo y códigos de motivo: [solución de problemas de MQTT](/es/mqtt-troubleshooting)
- Sesiones y códigos de motivo de 5.0: [cliente MQTT 5.0](/es/mqtt-5)
- [Descargar NetAssistant](/es/download)
