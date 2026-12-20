---
title: "Cliente MQTT: herramienta ligera de depuración MQTT"
description: "Cliente MQTT 3.1.1 / 5.0 ligero con TLS, suscripciones, QoS 0/1/2, retain, última voluntad y respuesta automática en una aplicación Rust de ~20 MB."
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
            "description": "Un cliente MQTT 3.1.1 / 5.0 ligero con TLS, integrado en una herramienta de depuración de red, con suscripciones, QoS 0/1/2, retain, última voluntad y respuesta automática.",
            "url": "https://netassistant.trydo.top/es/mqtt-client",
            "downloadUrl": "https://github.com/SunJary/NetAssistant/releases",
            "license": "https://www.apache.org/licenses/LICENSE-2.0",
            "offers": { "@type": "Offer", "price": "0", "priceCurrency": "USD" }
          },
          {
            "@type": "FAQPage",
            "mainEntity": [
              {
                "@type": "Question",
                "name": "¿NetAssistant admite MQTT 5.0?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Sí. La versión del protocolo se puede alternar entre 3.1.1 y 5.0, y 5.0 cubre la caducidad de sesión, receive maximum, los códigos de motivo y otras funciones básicas; las funciones avanzadas como las propiedades de usuario y los identificadores de suscripción no están disponibles."
                }
              },
              {
                "@type": "Question",
                "name": "¿Admite TLS o WebSocket?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Ambos son compatibles. TLS funciona con mqtts:// (8883) y wss:// (8084); MQTT over WebSocket funciona con ws:// (8083) y wss:// (8084) con una ruta configurable (por defecto /mqtt). Elige raíces del sistema, una CA personalizada o verificación omitida, con un certificado de cliente y una clave privada opcionales para TLS mutuo; se aplica tanto a 3.1.1 como a 5.0."
                }
              },
              {
                "@type": "Question",
                "name": "¿Puede sustituir a MQTTX?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Cubre la suscripción, la publicación y la depuración ligera básicas. Para scripting, gráficas de valores o funciones más completas de 5.0, MQTTX es mejor."
                }
              },
              {
                "@type": "Question",
                "name": "¿Admite QoS 2 y retain?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Sí. La publicación admite QoS 0/1/2 y retain; las suscripciones se gestionan en tiempo de ejecución con un conmutador independiente por entrada, y solo las habilitadas se restauran tras reconectar."
                }
              },
              {
                "@type": "Question",
                "name": "¿Es gratuito?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Sí. NetAssistant es de código abierto bajo Apache-2.0 y todas las funciones están disponibles."
                }
              }
            ]
          }
        ]
      }
---

# Cliente MQTT: suscripción, publicación y depuración ligeras

Si solo necesitas conectarte a un broker de vez en cuando para comprobar si un dispositivo está publicando, si el tema es el correcto o si QoS funciona, instalar un cliente Electron es excesivo. NetAssistant incluye un **cliente MQTT** (MQTT 3.1.1 / 5.0) en la misma aplicación que sus herramientas TCP/UDP, compilado en Rust y con un consumo de memoria de unos 20 MB.

**Posicionamiento**: una alternativa ligera y centrada en escenarios concretos frente a clientes dedicados como MQTTX. Basta para el trabajo diario de suscripción, publicación y TLS, y resulta más cómoda en entornos con poca memoria, en equipos de campo con Windows o cuando hay que depurar MQTT junto con TCP/UDP. No pretende sustituir todas las funciones de MQTTX: el scripting y las gráficas de valores no son compatibles, y MQTT 5.0 solo cubre lo básico, así que MQTTX sigue siendo la mejor opción para esos casos.

> [Descargar NetAssistant](/es/download) · [Comparación detallada con MQTTX](/es/comparison-mqttx) · [Todas las funciones](/es/)

## Para quién es

- **Desarrolladores de IoT y sistemas embebidos**: verificar el reporte de dispositivos, los comandos de plataforma y el diseño de temas
- **Desarrolladores de backend**: conectarse rápido a un broker y confirmar la ruta de suscripción
- **Desarrolladores que quieren menos aplicaciones**: reunir la depuración TCP/UDP y MQTT en una sola herramienta
- **Entornos con poca memoria**: evitar un cliente de varios cientos de MB para comprobaciones MQTT puntuales

**No es ideal para**: funciones completas de 5.0 como propiedades de usuario, scripting, gestión de conexiones a gran escala o un cliente independiente de protocolo WebSocket. Para eso, usa MQTTX, EMQX u otro cliente dedicado.

## Funciones principales

### Ajustes de conexión

Crea una conexión MQTT con la dirección y el puerto del broker (1883 por defecto), el ID de cliente, el usuario y la contraseña, y el Keep-alive; la versión del protocolo puede ser 5.0 (por defecto) o 3.1.1. El Transporte ofrece cuatro opciones: `mqtt://` (1883 por defecto), `mqtts://` (8883), `ws://` (8083) y `wss://` (8084); al elegir ws o wss aparece un campo Ruta WebSocket que por defecto es `/mqtt`, por ejemplo `ws://broker.emqx.io:8083/mqtt`. Las conexiones guardadas existentes siguen siendo compatibles y no necesitan migración. Otros ajustes cubren la sesión limpia y los mensajes de última voluntad (tema / payload / QoS / retain).

| Campo | Notas |
| --- | --- |
| Nombre de la conexión | Opcional; la lista de conexiones y el título de la pestaña muestran el nombre |
| Dirección / Puerto | Host y puerto del broker (1883 por defecto) |
| Versión del protocolo | MQTT 5.0 (por defecto) o 3.1.1 |
| Transporte | `mqtt://` 1883 · `mqtts://` 8883 · `ws://` 8083 · `wss://` 8084; ws/wss añade un campo Ruta WebSocket (por defecto `/mqtt`) |
| ID de cliente | Déjalo vacío en 5.0 para forzar Clean Start |
| Usuario / Contraseña | Credenciales opcionales del broker |
| KeepAlive | Intervalo de heartbeat en segundos |
| Más ajustes | Sesión limpia y última voluntad (tema / payload / QoS / retain); en 5.0 también caducidad de sesión y receive maximum |

El nombre de la conexión es opcional: una vez definido, la lista de conexiones y el título de la pestaña muestran el nombre (la dirección sigue apareciendo en el panel de información y como `name @ host:port [PROTOCOL]` en la lista), y un nombre vacío vuelve a mostrar la dirección. Haz clic derecho en una conexión para «Renombrar conexión» o «Duplicar conexión»; duplicar rellena la nueva conexión con la configuración de origen y genera un ID de cliente nuevo para MQTT, de modo que dos clientes nunca se expulsen mutuamente del mismo broker.

### MQTT sobre TLS

Con `mqtts://` o `wss://` la conexión va cifrada, tanto en 3.1.1 como en 5.0. La Verificación del certificado tiene tres modos:

- **Raíces del sistema** (por defecto): verifica con el almacén de confianza del sistema operativo
- **CA personalizada**: una ruta a un archivo PEM, que se rellena con el selector de archivos, para brokers que usan una CA privada
- **Verificación omitida**: sin comprobación del certificado, solo para pruebas con certificados autofirmados; el tráfico sigue cifrado

El TLS mutuo admite opcionalmente un certificado de cliente y una clave privada (PEM, PKCS#8 / PKCS#1 / SEC1), que deben proporcionarse como pareja; ALPN es opcional, va separado por comas y se omite cuando está vacío. Solo se guardan las rutas de los archivos de certificado, nunca el contenido PEM. Los fallos de handshake, como un certificado caducado, un nombre de host que no coincide o una cadena no confiable, muestran una causa legible y una solución sugerida.

### MQTT 5.0 (opcional)

Usa **Versión del protocolo** para alternar entre **5.0** (por defecto en conexiones nuevas) y **3.1.1**. Con 5.0 seleccionado, los ajustes adicionales muestran dos propiedades de conexión:

- **Caducidad de sesión (segundos)**: déjala vacía para omitirla; 0 caduca la sesión al desconectar, y un valor positivo la mantiene hasta entonces.
- **Receive maximum**: de 1 a 65535, déjalo vacío para omitirlo; limita cuántas publicaciones QoS 1/2 pueden estar en vuelo.

En 5.0, un CONNACK rechazado, un SUBACK fallido y un DISCONNECT iniciado por el broker muestran el código de motivo junto con la cadena de motivo del broker; Clean Start reutiliza el conmutador de Sesión limpia y se fuerza cuando el ID de cliente está vacío. Las propiedades de usuario, Will Delay, los identificadores de suscripción, las suscripciones compartidas y otras funciones avanzadas no están disponibles; QoS, retain y última voluntad se comportan igual que en 3.1.1.

### Gestión de suscripciones

Añade, edita o elimina suscripciones en tiempo de ejecución sin reconectar. Las suscripciones se aíslan por conexión y solo las entradas habilitadas se restauran tras una reconexión automática. Cada suscripción tiene su propio conmutador: solo se ilumina cuando el broker la confirma (SUBACK), y un fallo o un tiempo de espera de 10 segundos desactiva esa entrada con un motivo (MQTT 5 distingue «no autorizado», mientras que 3.1.1 solo puede informar de un rechazo); el estado desactivado se conserva y sobrevive a reinicios y reconexiones. Sin conexión, una conexión con sesión limpia puede desactivar una entrada directamente, mientras que una sesión persistente (Sesión limpia desactivada en 3.1.1, o Clean Start desactivado con una caducidad de sesión positiva en 5.0) mantiene la suscripción en el broker y te pide conectarte antes de cancelarla. La lista ocupa la barra lateral y se desplaza cuando es necesario; pasa el cursor para ver el tema completo y haz doble clic para copiarlo.

### Publicación

Define el tema, el QoS (0/1/2) y retain; el payload admite modo texto y hexadecimal. El desplegable de temas reutiliza los temas recientes de la conexión actual, incluidos QoS y retain, con hasta 20 entradas por conexión.

Los fallos de publicación muestran una notificación en la esquina superior derecha con el tema de destino y el motivo: una publicación QoS 1/2 rechazada por el broker muestra el código de motivo (MQTT 5 distingue casos como «no autorizado», mientras que el PUBACK de 3.1.1 no lleva código de motivo y solo puede informar de errores de envío locales), y QoS 0 no tiene ninguna confirmación del broker, por lo que solo se informan los fallos de entrega locales. Cuando las tareas de envío o el envío periódico publican en el mismo tema con alta frecuencia, las notificaciones idénticas se muestran una vez cada 3 segundos, mientras que el registro de mensajes sigue anotando cada entrada. Pasa el cursor sobre una etiqueta de QoS para ver su semántica (como mucho una vez / al menos una vez / exactamente una vez).

![Interfaz del cliente MQTT](../../assets/screenshots/en/screenshot_mqtt_client.png)

### Árbol de temas y filtrado

El panel lateral de MQTT alterna entre **Suscripciones** y **Temas**, con un recuento junto a cada uno. La vista Temas agrupa por jerarquía `/` los temas vistos en el registro de mensajes de la sesión actual y muestra cuántos mensajes contiene cada nodo. Con 20 temas o menos, el árbol se abre completo; por encima de esa cifra solo se expanden los nodos raíz, y la flecha alterna un nivel cada vez.

Haz clic en una hoja para filtrar el flujo de mensajes por ese tema exacto, o en una rama para filtrar todo lo que hay bajo ese prefijo (la barra de filtro lo muestra como `path/#`). Haz clic de nuevo en el mismo nodo, o en **Todos los temas**, para quitar el filtro. Si el tema seleccionado sale del límite de mensajes, el filtro se restablece automáticamente. El árbol refleja lo que la sesión actual ha recibido y publicado, no un escaneo completo de los temas retenidos del broker.

### Vista y gestión de mensajes

Cada mensaje muestra una etiqueta de tema, con un marcador para los mensajes retenidos. Haz doble clic en una etiqueta de tema para copiar el tema sin procesar. Las coincidencias de búsqueda se resaltan dentro de cada burbuja además del resaltado de la fila actual. El registro de mensajes, la búsqueda, la exportación, el formateo JSON y las reglas de respuesta existentes funcionan en modo MQTT.

### Respuesta automática y envío periódico

La respuesta automática publica la respuesta en el tema en el que se recibió el mensaje. El envío periódico también usa el tema de publicación actual, lo que resulta práctico para heartbeats o para simular comandos de plataforma.

## Inicio rápido

1. Crea una conexión y elige **MQTT**
2. Introduce la dirección del broker, el puerto, el ID de cliente y las credenciales
3. Tras conectar, añade una suscripción como `device/+/status`
4. Rellena tema, QoS, retain y payload, y publica
5. Revisa los mensajes entrantes; usa la búsqueda o la exportación al depurar

## NetAssistant frente a MQTTX

| Dimensión | NetAssistant | MQTTX |
| ---- | ---- | ---- |
| Stack | Rust + GPUI nativo | Electron + Vue |
| Memoria | Unos 20 MB | Varios cientos de MB |
| Versión de MQTT | MQTT 3.1.1 / 5.0 (básico) | MQTT 3.1.1 / 5.0 (más completo) |
| TLS / WebSocket | TLS sí (tres modos de verificación, TLS mutuo); MQTT over WebSocket sí (ws:// / wss://, ruta por defecto /mqtt) | Ambos sí |
| Scripting | No | Sí |
| Gestión de conexiones | Multiconxión básica | Más avanzada |
| Integración de depuración TCP/UDP | Misma aplicación | Aplicación aparte |
| Precio | Gratuito y de código abierto | Gratuito |

En resumen: **elige NetAssistant para depuración MQTT básica y MQTTX para scripting o funciones más completas de 5.0**. Consulta la [comparación con MQTTX](/es/comparison-mqttx) para más detalles.

## Preguntas frecuentes

### ¿NetAssistant admite MQTT 5.0?

Sí. La versión del protocolo se puede alternar entre 3.1.1 y 5.0, y 5.0 cubre la caducidad de sesión, receive maximum, los códigos de motivo y otras funciones básicas; las funciones avanzadas como las propiedades de usuario y los identificadores de suscripción no están disponibles.

### ¿Admite TLS o WebSocket?

Ambos son compatibles. TLS funciona con mqtts:// (8883) y wss:// (8084); MQTT over WebSocket funciona con ws:// (8083) y wss:// (8084) con una ruta configurable (por defecto /mqtt). Elige raíces del sistema, una CA personalizada o verificación omitida, con un certificado de cliente y una clave privada opcionales para TLS mutuo; se aplica tanto a 3.1.1 como a 5.0.

### ¿Puede sustituir a MQTTX?

Cubre la suscripción, la publicación y la depuración ligera básicas. Para scripting, gráficas de valores o funciones más completas de 5.0, MQTTX es mejor.

### ¿Admite QoS 2 y retain?

Sí. La publicación admite QoS 0/1/2 y retain; las suscripciones se gestionan en tiempo de ejecución con un conmutador independiente por entrada, y solo las habilitadas se restauran tras reconectar.

### ¿Es gratuito?

Sí. NetAssistant es de código abierto bajo Apache-2.0 y todas las funciones están disponibles.

## Páginas relacionadas

- [Tutorial de MQTT: conectar, suscribirse y publicar](/es/guide/mqtt)
- [Solución de problemas de MQTT](/es/mqtt-troubleshooting)
- [Configuración TLS de MQTT](/es/mqtt-tls)
- [Cliente MQTT 5.0](/es/mqtt-5)
- [Escenarios de prueba de MQTT](/es/mqtt-testing)
- [Comparación con MQTTX](/es/comparison-mqttx)
- [Comparación con MQTT Explorer](/es/compare/mqtt-explorer)
- [Comparación con MQTT.fx](/es/compare/mqtt-fx)
- [Preguntas frecuentes sobre MQTT](/es/mqtt-faq)
- Instalación por plataforma: [Windows](/es/download), [macOS](/es/download), [Linux](/es/download)
- [Pruebas de carga TCP/UDP](/es/)
- [Todas las funciones](/es/)
- [Descargar NetAssistant](/es/download)
