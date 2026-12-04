---
title: "Herramienta de depuración TCP - Enviar, recibir y delimitar tramas"
description: "Modos cliente y servidor TCP, IPv4/IPv6, cuatro decodificadores de tramas, payloads hexadecimales, envío periódico y reglas de respuesta. Gratuita para Windows, macOS y Linux."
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
            "description": "Una herramienta de depuración TCP ligera con modos cliente y servidor, cuatro decodificadores de tramas, payloads hexadecimales, envío periódico y respuestas automáticas.",
            "url": "https://netassistant.trydo.top/es/tcp-debug-tool",
            "downloadUrl": "https://github.com/SunJary/NetAssistant/releases",
            "license": "https://www.apache.org/licenses/LICENSE-2.0",
            "offers": { "@type": "Offer", "price": "0", "priceCurrency": "USD" }
          },
          {
            "@type": "FAQPage",
            "mainEntity": [
              {
                "@type": "Question",
                "name": "¿Qué problemas resuelve una herramienta de depuración TCP?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "La accesibilidad, la correcta delimitación de mensajes y la validación rápida de respuestas: el núcleo de la mayoría del trabajo de integración TCP."
                }
              },
              {
                "@type": "Question",
                "name": "¿Por qué los datos recibidos llegan pegados?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "TCP es un flujo de bytes sin límites de mensaje. Define los límites con saltos de línea, prefijos de longitud o JSON y selecciona el decodificador correspondiente."
                }
              },
              {
                "@type": "Question",
                "name": "¿Puede actuar como cliente y como servidor?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Sí, se admiten ambos modos, y el modo servidor puede gestionar varias conexiones de cliente."
                }
              },
              {
                "@type": "Question",
                "name": "¿Admite IPv6?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Sí, tanto el modo cliente como el modo servidor funcionan con IPv4 e IPv6."
                }
              },
              {
                "@type": "Question",
                "name": "¿Admite puertos serie o sockets Unix?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "No. NetAssistant solo gestiona conexiones de red TCP/UDP/MQTT y no es una herramienta de puertos serie."
                }
              }
            ]
          }
        ]
      }
---

# Herramienta de depuración TCP: conectar, delimitar tramas y responder

La depuración TCP suele atascarse en tres puntos: el puerto no conecta, los bytes recibidos parecen pegados, o una petición no recibe respuesta. NetAssistant reúne los tres en una sola ventana: conexiones cliente y servidor, cuatro decodificadores, reglas de respuesta y envío periódico.

> [Descargar NetAssistant](/es/download) · [Guía de depuración TCP/UDP](/es/guide/tcp-udp) · [Todas las funciones](/es/features)

![Envío y recepción del cliente TCP](../../assets/screenshots/en/screenshot_client.png)

## Para quién es

- **Desarrolladores de sistemas embebidos e IoT**: depurar dispositivos TCP, gateways y DTU
- **Desarrolladores de backend**: enviar una petición sin procesar a un servicio interno sin escribir un script desechable
- **Integradores de protocolos**: inspeccionar las tramas byte a byte en hexadecimal
- **Cualquiera que simule un servidor**: escuchar en un puerto local y esperar a que los dispositivos se conecten

## Tres modos de conexión

| Modo | Propósito | Uso típico |
| ---- | ---- | ---- |
| Cliente TCP | Conectar a una dirección y un puerto remotos | Dispositivos, endpoints de servicio |
| Servidor TCP | Escuchar en un puerto local y aceptar conexiones | Simular un servicio de plataforma o dispositivo |
| Vinculación local | Elegir la dirección de origen o la NIC | Hosts con varias NIC, comprobaciones de IP de origen |

Se admiten tanto IPv4 como IPv6. El modo servidor mantiene varias conexiones de cliente, cada una con su propia vista de envío y recepción.

## Resolver los paquetes pegados: cuatro decodificadores

TCP no conserva los límites de mensaje. El decodificador decide cuándo un mensaje está completo. NetAssistant ofrece decodificadores de datos sin procesar, delimitado por líneas, prefijo de longitud y JSON para binarios personalizados, protocolos de texto, TLV y JSON sobre TCP.

Elegir el decodificador equivocado es la causa más común de que los mensajes parezcan pegados. Los decodificadores solo afectan a la visualización y la división; no cambian los bytes enviados. Consulta [Paquetes pegados en TCP](/es/tcp-sticky-packet) para las reglas de límites, los compromisos y la solución de problemas.

![Configuración del decodificador TCP](../../assets/screenshots/en/screenshot_tcp_decoder.png)

## Envío y respuestas automáticas

- **Modos texto / hexadecimal**: el texto se envía como UTF-8; el modo hexadecimal envía bytes sin procesar, lo que importa para tramas que contienen `0x00` o datos no imprimibles
- **Fin de línea**: heredar, ninguno, LF o CRLF, para no tener que añadir saltos de línea a mano
- **Envío periódico**: repite a un intervalo fijo para heartbeats o informes de dispositivo simulados
- **Reglas de respuesta**: coincide con los mensajes entrantes por bytes, JSON, regex o checksum y responde automáticamente para emular un servidor
- **Origen desde archivo**: carga un payload desde un archivo local con decodificación UTF-8 / GBK / ANSI, hasta 1 MiB

![Regla de respuesta automática](../../assets/screenshots/en/screenshot_reply_rule.png)

## Inicio rápido

1. Crea una conexión y elige cliente o servidor TCP
2. Introduce la dirección y el puerto de destino, o el puerto de escucha local
3. Tras conectar, elige el decodificador que se ajuste a tu protocolo
4. Escribe un payload y elige el modo texto o hexadecimal
5. Añade una regla de respuesta para respuestas automáticas, o activa el envío periódico
6. Usa la búsqueda para encontrar un mensaje o exporta el registro como TXT / JSON / CSV

## Cuándo hacer pruebas de carga

Una vez superadas las comprobaciones funcionales, usa las [pruebas de carga TCP/UDP](/es/tcp-stress-test) integradas para medir QPS y latencia p99 en lugar de instalar JMeter o wrk.

## Preguntas frecuentes

### ¿Qué problemas resuelve una herramienta de depuración TCP?

La accesibilidad, la correcta delimitación de mensajes y la validación rápida de respuestas: el núcleo de la mayoría del trabajo de integración TCP.

### ¿Por qué los datos recibidos llegan pegados?

TCP es un flujo de bytes sin límites de mensaje. Define los límites con saltos de línea, prefijos de longitud o JSON y selecciona el decodificador correspondiente.

### ¿Puede actuar como cliente y como servidor?

Sí, se admiten ambos modos, y el modo servidor puede gestionar varias conexiones de cliente.

### ¿Admite IPv6?

Sí, tanto el modo cliente como el modo servidor funcionan con IPv4 e IPv6.

### ¿Admite puertos serie o sockets Unix?

No. NetAssistant solo gestiona conexiones de red TCP/UDP/MQTT y no es una herramienta de puertos serie.

## Páginas relacionadas

- [Paquetes pegados en TCP](/es/tcp-sticky-packet)
- [Pruebas de carga TCP/UDP](/es/tcp-stress-test)
- [Herramienta de depuración de sockets](/es/socket-debug-tool)
- [Herramienta de depuración UDP](/es/udp-debug-tool)
- [Herramienta de depuración de red para Windows](/es/windows-network-debug-tool)
- [Todas las funciones](/es/features)
