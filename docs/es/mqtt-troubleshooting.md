---
title: "Solución de problemas de MQTT: errores de conexión, suscripción y TLS"
description: "Diagnostica problemas de MQTT por síntoma: conexión rechazada, fallo de autenticación, ningún mensaje tras suscribirse, errores de handshake TLS, texto distorsionado, mensajes QoS 1 duplicados y problemas de reconexión, con códigos de motivo y soluciones."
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
            "name": "¿Cuál es el motivo más habitual de que se rechace una conexión MQTT?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Un host o un puerto incorrectos, un desajuste entre tipo de conexión y puerto, un ID de cliente duplicado, credenciales erróneas y la falta de permisos ACL son las causas habituales. Los códigos de retorno CONNACK de 3.1.1 y los códigos de motivo de 5.0 permiten distinguir estos casos."
            }
          },
          {
            "@type": "Question",
            "name": "¿Por qué no recibo mensajes después de suscribirme?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Comprueba que el conmutador esté activado y que el tema coincida con el filtro; después revisa retain, QoS, la ACL y la configuración de sesión. Haz una comprobación cruzada con mosquitto_sub."
            }
          },
          {
            "@type": "Question",
            "name": "¿Cómo soluciono los errores de certificado TLS de MQTT?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Usa una CA personalizada para cadenas no confiables, un nombre de host del SAN del certificado para desajustes, renueva los certificados caducados y añade un certificado de cliente y una clave para TLS mutuo."
            }
          },
          {
            "@type": "Question",
            "name": "¿Dónde puedo ver los códigos de motivo de MQTT 5.0?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Las conexiones rechazadas, las suscripciones fallidas y las desconexiones del broker se muestran en el estado de la conexión o en la notificación de la esquina superior derecha; 3.1.1 solo proporciona códigos de retorno CONNACK."
            }
          },
          {
            "@type": "Question",
            "name": "¿Por qué QoS 1 entrega mensajes duplicados?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "QoS 1 es al menos una vez, así que la retransmisión o las reconexiones pueden duplicar. Deduplica en la aplicación; QoS 2 ofrece entrega exactamente una vez."
            }
          }
        ]
      }
---

# Solución de problemas de MQTT: conexiones, mensajes perdidos y errores TLS

La mayoría de los fallos de MQTT se agrupan en unos pocos casos: la red no es accesible, las credenciales o los permisos son incorrectos, el tema no coincide o los ajustes TLS no concuerdan. Recorre los síntomas siguientes; cada sección indica la causa y la acción. Si no sabes por dónde empezar, haz primero las tres comprobaciones.

## Tres comprobaciones rápidas

1. **¿Es accesible el puerto?** En Windows ejecuta `Test-NetConnection broker.example.com -Port 1883`; en macOS o Linux ejecuta `nc -vz broker.example.com 1883`. Los tiempos de espera suelen indicar problemas de red, VPN, firewall o grupos de seguridad en la nube.
2. **¿Coinciden host, puerto y tipo de conexión?** 1883 es mqtt://, 8883 es mqtts://, 8083 es ws:// y 8084 es wss://. Usar mqtt:// o ws:// en 8883/8084, o mqtts:// o wss:// en 1883/8083, hace fallar el handshake. Para `ws://` y `wss://`, comprueba también que la ruta WebSocket coincida con la del broker (por defecto `/mqtt`). Sigue sin ofrecerse un cliente independiente de protocolo WebSocket.
3. **¿Son correctos el ID de cliente y las credenciales?** Los ID de cliente deben ser únicos por broker; reutilizar uno expulsa la conexión anterior. Las credenciales erróneas o la denegación por ACL aparecen en el código de retorno CONNACK.

> Si solo tu equipo no puede conectarse, revisa primero las redes corporativas, los proxies, las VPN y las listas de IP permitidas de la nube.

## Conexión rechazada o que nunca se establece

| Síntoma / código | Causa probable | Acción |
| ---- | ---- | ---- |
| Conexión rechazada | Broker detenido, puerto incorrecto, firewall | Verifica el proceso del broker y el puerto de escucha; prueba 127.0.0.1 o una dirección interna |
| Tiempo de espera | Red, VPN, grupo de seguridad, lista de IP permitidas | Ejecuta la comprobación de puerto anterior y revisa las reglas de acceso de la nube |
| Código 1 de 3.1.1 / 5.0 `0x84` | El broker no admite la versión de protocolo seleccionada | Cambia de 5.0 a 3.1.1 o actualiza el broker |
| Código 2 de 3.1.1 / 5.0 `0x85` | ID de cliente vacío, demasiado largo, inválido o duplicado | Usa un ID de cliente único; duplicar una conexión debería generar uno nuevo |
| Código 3 de 3.1.1 / 5.0 `0x88` | Broker no disponible, sobrecargado o en mantenimiento | Revisa los registros y recursos del broker y reinténtalo más tarde |
| Código 4 de 3.1.1 / 5.0 `0x86` | Usuario o contraseña incorrectos | Vuelve a comprobar las credenciales, incluidos espacios y caracteres especiales |
| Código 5 de 3.1.1 / 5.0 `0x87` | No autorizado; la ACL bloquea a este usuario | Añade la ACL o la política de permisos necesaria en el broker o la plataforma en la nube |
| 5.0 `0x89` / `0x8A` / `0x9F` | Servidor ocupado, cliente bloqueado, límite de conexiones superado | Reduce la frecuencia de reconexión y pide al administrador del broker que desbloquee el cliente |

Los códigos de motivo de 5.0 aparecen en el estado de la conexión o en la notificación. 3.1.1 es menos específico, así que revisa los registros del broker. Evita bucles de reconexión rápidos; algunos brokers bloquean a los clientes que superan el límite de conexiones.

## Fallos de handshake TLS

| Mensaje | Causa | Acción |
| ---- | ---- | ---- |
| certificate verify failed / unknown CA | Cadena no confiable, habitual con una CA privada | Elige **CA personalizada** y apunta al archivo PEM de la CA |
| hostname mismatch | El host conectado no está en el SAN del certificado | Conéctate con un nombre del certificado o vuelve a emitirlo para esa dirección |
| certificate expired | Certificado caducado | Renueva el certificado del broker; omite la verificación temporalmente para pruebas locales |
| Broker requires a client certificate | El TLS mutuo está activado | Proporciona un certificado de cliente y una clave privada (PEM) como pareja |
| handshake failure / no response | Desajuste entre tipo de conexión y puerto, ruta WebSocket incorrecta o requisitos ALPN | Usa mqtts:// (8883) o wss:// (8084) para TLS, y mqtt:// (1883) o ws:// (8083) para texto sin cifrar; ajusta la ruta WebSocket; rellena ALPN si el broker lo requiere |

**Omitir verificación** solo omite las comprobaciones de identidad; el tráfico sigue cifrado. Está pensado para certificados de desarrollo autofirmados, no para producción.

## Fallos de suscripción

Después de activar un conmutador de suscripción, NetAssistant espera a que el broker la confirme (SUBACK). Un fallo o un tiempo de espera de 10 segundos desactiva esa entrada con un motivo:

- **5.0 `0x87` no autorizado**: la ACL no permite este tema; revisa la política de permisos del broker o de la nube
- **5.0 `0x8F` filtro de tema inválido**: la sintaxis de los comodines es incorrecta; `#` debe ir al final y `+` debe ocupar un nivel completo
- **5.0 `0x97` cuota superada**: hay demasiadas suscripciones; elimina las entradas que no uses
- **3.1.1 rechazado**: normalmente solo indica un resultado de fallo; revisa los registros del broker para ver la decisión de la ACL
- **Sin respuesta durante 10 segundos**: el broker se ha detenido, la red ha caído o la conexión se ha perdido; verifica primero el estado de la conexión

Las suscripciones compartidas (`$share/...`) y los identificadores de suscripción de 5.0 no son compatibles, así que esos temas no se pueden suscribir. Los temas del sistema que empiezan por `$` deben suscribirse explícitamente; `#` no coincide con ellos.

## Suscrito pero no llegan mensajes

Compruébalo en este orden:

1. **¿Está activado el conmutador de suscripción?** El estado desactivado se conserva y sobrevive a reinicios y reconexiones.
2. **¿Coincide realmente el tema?** `sensor/1/temp` coincide con `sensor/+/temp` pero no con `sensor/temp`; usa `sensor/#` para varios niveles.
3. **¿Se publicó el mensaje antes de suscribirte?** Los mensajes normales no se reproducen; solo una publicación retenida se entrega a los nuevos suscriptores.
4. **¿El comportamiento de retain es el que esperas?** Sin retain, el broker no conserva nada; publicar un payload vacío borra un mensaje retenido.
5. **QoS y sesiones**: QoS 0 puede perderse durante fallos de red; los mensajes sin conexión requieren una sesión persistente (Sesión limpia desactivada en 3.1.1, o Clean Start desactivado con una caducidad de sesión positiva en 5.0).
6. **¿La ACL solo permite suscribirse?** Algunos brokers restringen por separado la publicación y la suscripción, así que una publicación rechazada hace que no llegue nada a los suscriptores.
7. **Reglas del broker**: el bridging, la reescritura de temas y las transformaciones de modelo de la plataforma en la nube pueden cambiar el tema.

Haz una comprobación cruzada con otro cliente o con `mosquitto_sub -h <broker> -t 'test/#' -v` mientras publicas desde NetAssistant. Si la CLI lo recibe, el problema está en los ajustes de suscripción locales; si no, revisa el broker, el publicador o la ACL.

## Fallos de publicación

En MQTT 5, una publicación QoS 1/2 rechazada por el broker informa de un código de motivo:

- `0x87` no autorizado: la ACL de publicación bloquea este tema
- `0x90` tema inválido: vacío, contiene comodines o es demasiado largo
- `0x97` cuota superada: se ha alcanzado el límite de mensajes en vuelo o de cola
- `0x99` formato de payload inválido: el broker declaró un formato de payload y el contenido no coincide
- `0x9A` / `0x9B`: el broker no admite retain o ese QoS

El PUBACK de 3.1.1 no lleva código de motivo, así que solo se informan los fallos de envío locales; revisa los registros del broker. QoS 0 no tiene ninguna confirmación, por lo que solo se informan los fallos de entrega locales. Al publicar con frecuencia en el mismo tema, las notificaciones idénticas se muestran una vez cada 3 segundos, pero el registro de mensajes anota cada entrada: usa el registro al depurar.

## Texto no ASCII distorsionado

Los payloads de MQTT son flujos de bytes. El modo de texto de NetAssistant decodifica como UTF-8, así que el texto enviado en GBK u otra codificación aparece distorsionado:

- Cambia la vista de recepción a hexadecimal y decodifica los bytes con la codificación del emisor
- Unifica el emisor en UTF-8 y verifica la codificación de serialización de JSON
- Los temas deben ser UTF-8 según el protocolo; un tema distorsionado significa que el publicador ya está mal

## Mensajes QoS 1 duplicados

QoS 1 es al menos una vez: la retransmisión o la reconexión pueden entregar un mensaje dos veces, algo que el protocolo permite. Deduplica en la aplicación por ID de mensaje, por marca de tiempo más clave de negocio o con una tabla de idempotencia. Usa QoS 2 cuando los duplicados sean inaceptables, a un coste mayor.

## Las suscripciones desaparecen o se ven mal tras reconectar

- Solo se restauran las suscripciones que estaban activadas; las entradas desactivadas manualmente siguen desactivadas
- Con una sesión persistente, el broker sigue manteniendo la suscripción, así que una cancelación sin conexión te pide conectarte primero
- Sesión limpia / Clean Start en true borra la sesión y los mensajes sin conexión
- Duplicar una conexión genera un ID de cliente nuevo, así que el estado de la sesión anterior no se traslada

## Mensaje de última voluntad no recibido

El broker publica la última voluntad solo en una desconexión anormal, como una caída de red o un tiempo de espera de keep-alive. Hacer clic en desconectar es una desconexión limpia y no lo activa. Comprueba también el permiso de publicación del tema de la última voluntad y que algún filtro de suscripción lo cubra. MQTT 5.0 Will Delay no es compatible.

## Si sigues atascado

Recopila lo siguiente antes de pedir ayuda:

- Host, puerto, versión de protocolo y tipo de conexión del broker (mqtt://, mqtts://, ws:// o wss://)
- El mensaje de error completo o el código de motivo (una captura de pantalla sirve)
- ID de cliente, usuario (nunca la contraseña), tema de suscripción y tema de publicación
- QoS y retain usados al publicar
- Registros del broker y una comprobación cruzada con `mosquitto_sub` u otro cliente

Abre una incidencia en [GitHub Issues](https://github.com/SunJary/NetAssistant/issues) y oculta contraseñas, claves privadas y direcciones internas.

## Preguntas frecuentes

### ¿Cuál es el motivo más habitual de que se rechace una conexión MQTT?

Un host o un puerto incorrectos, un desajuste entre tipo de conexión y puerto, un ID de cliente duplicado, credenciales erróneas y la falta de permisos ACL son las causas habituales. Los códigos de retorno CONNACK de 3.1.1 y los códigos de motivo de 5.0 permiten distinguir estos casos.

### ¿Por qué no recibo mensajes después de suscribirme?

Comprueba que el conmutador esté activado y que el tema coincida con el filtro; después revisa retain, QoS, la ACL y la configuración de sesión. Haz una comprobación cruzada con `mosquitto_sub`.

### ¿Cómo soluciono los errores de certificado TLS de MQTT?

Usa una CA personalizada para cadenas no confiables, un nombre de host del SAN del certificado para desajustes, renueva los certificados caducados y añade un certificado de cliente y una clave para TLS mutuo.

### ¿Dónde puedo ver los códigos de motivo de MQTT 5.0?

Las conexiones rechazadas, las suscripciones fallidas y las desconexiones del broker se muestran en el estado de la conexión o en la notificación de la esquina superior derecha; 3.1.1 solo proporciona códigos de retorno CONNACK.

### ¿Por qué QoS 1 entrega mensajes duplicados?

QoS 1 es al menos una vez, así que la retransmisión o las reconexiones pueden duplicar. Deduplica en la aplicación; QoS 2 ofrece entrega exactamente una vez.

## Páginas relacionadas

- Empieza desde el principio: [tutorial de MQTT](/es/guide/mqtt)
- Capacidades y ajustes: [cliente MQTT](/es/mqtt-client)
- Diferencias con MQTTX: [comparación como alternativa a MQTTX](/es/comparison-mqttx)
- Verifica el comportamiento de QoS, retain y última voluntad: [escenarios de prueba de MQTT](/es/mqtt-testing)
- [Descargar NetAssistant](/es/download)
