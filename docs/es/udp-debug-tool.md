---
title: "Herramienta de depuración UDP - Enviar, recibir y múltiples clientes"
description: "Cliente y servidor UDP, entradas manuales de clientes, respuestas de múltiples dispositivos, payloads hexadecimales, envío periódico y reglas de respuesta. Windows, macOS, Linux."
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
            "description": "Una herramienta de depuración UDP con modos cliente y servidor, descubrimiento por difusión, entradas manuales de clientes, respuestas de múltiples dispositivos y payloads hexadecimales.",
            "url": "https://netassistant.trydo.top/es/udp-debug-tool",
            "downloadUrl": "https://github.com/SunJary/NetAssistant/releases",
            "license": "https://www.apache.org/licenses/LICENSE-2.0",
            "offers": { "@type": "Offer", "price": "0", "priceCurrency": "USD" }
          },
          {
            "@type": "FAQPage",
            "mainEntity": [
              {
                "@type": "Question",
                "name": "¿Cómo uso la herramienta de depuración UDP?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Crea un cliente UDP y envía a un destino, o crea un servidor UDP y escucha en un puerto local. No hay handshake."
                }
              },
              {
                "@type": "Question",
                "name": "¿Por qué un envío tiene éxito pero no llega ninguna respuesta?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "UDP no garantiza la entrega. Comprueba el receptor del destino, las reglas de firewall y el formato del payload."
                }
              },
              {
                "@type": "Question",
                "name": "¿Cómo recibo respuestas de varios dispositivos?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Envía el comando por difusión; NetAssistant muestra todas las respuestas y resalta los orígenes inesperados."
                }
              },
              {
                "@type": "Question",
                "name": "¿Sufre UDP problemas de paquetes pegados?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "No. Los límites de datagrama se conservan, aunque los paquetes pueden perderse, duplicarse o reordenarse."
                }
              },
              {
                "@type": "Question",
                "name": "¿Admite difusión e IPv6?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Se admite el envío por difusión, y las direcciones pueden ser IPv4 o IPv6."
                }
              }
            ]
          }
        ]
      }
---

# Herramienta de depuración UDP: envío sin conexión, recepción y respuestas de múltiples dispositivos

UDP no tiene handshake ni retransmisión: introduces una dirección y envías. Eso lo convierte en la opción por defecto para el descubrimiento de dispositivos, los heartbeats, el envío de logs y el control en tiempo real, y también hace que «enviado pero sin respuesta» sea difícil de diagnosticar. La herramienta de depuración UDP de NetAssistant reúne cliente, servidor y respuestas de múltiples dispositivos en una sola ventana.

> [Descargar NetAssistant](/es/download) · [Guía de depuración TCP/UDP](/es/guide/tcp-udp) · [Todas las funciones](/es/features)

## Para quién es

- **Desarrolladores de IoT y sistemas embebidos**: verificar informes, comandos y heartbeats UDP
- **Trabajo de descubrimiento de dispositivos**: enviar un comando de descubrimiento por difusión y recopilar las respuestas de la LAN
- **Desarrolladores de backend**: levantar un servidor UDP y ver exactamente lo que envió el cliente
- **Comprobaciones de políticas de red**: confirmar si un firewall permite un puerto UDP

## Cliente y servidor

| Modo | Comportamiento | Uso |
| ---- | ---- | ---- |
| Cliente UDP | Enviar datagramas a una dirección y un puerto de destino | Enviar comandos, simular informes |
| Servidor UDP | Escuchar en un puerto local y recibir datagramas | Simular un dispositivo, inspeccionar el tráfico del cliente |
| Añadir cliente manualmente | Añadir destinos adicionales a la lista de clientes | Enviar a varios dispositivos, conservar destinos habituales |

Un cliente UDP no se conecta; la dirección de destino es el destino. El servidor simplemente escucha, y cada datagrama muestra su origen `ip:port`, que se puede copiar con un doble clic.

![Adición manual de un cliente UDP](../../assets/screenshots/en/screenshot_udp_add_client.png)

## Difusión y múltiples respuestas

Cuando envías un comando de descubrimiento a una dirección de difusión de subred como `192.168.1.255`, todos los dispositivos de la red pueden responder. Muchas herramientas solo muestran las respuestas del destino configurado y descartan el resto en silencio. NetAssistant las muestra todas y resalta los orígenes inesperados para no perder ningún dispositivo.

![Respuestas de difusión UDP de múltiples dispositivos](../../assets/screenshots/en/screenshot_udp_broadcast.png)

Para la selección de direcciones de difusión, la captura de paquetes y las causas habituales de fallo, consulta [Descubrimiento de dispositivos por difusión UDP](/es/udp-broadcast-device-discovery).

## Funciones de envío y recepción

- **Modos texto / hexadecimal**: el modo hexadecimal envía bytes sin procesar, lo que importa para datagramas que contienen `0x00`
- **Fin de línea**: ninguno, LF o CRLF para coincidir con el analizador del dispositivo
- **Envío periódico**: repite a un intervalo fijo para heartbeats o informes continuos
- **Reglas de respuesta**: coincide por bytes, JSON, regex o checksum y responde automáticamente
- **Origen desde archivo**: carga payloads desde un archivo con decodificación UTF-8 / GBK / ANSI, hasta 1 MiB
- **Gestión de mensajes**: búsqueda, favoritos y exportación a TXT / JSON / CSV, además de registro en vivo opcional

## Inicio rápido

1. Crea una conexión y elige cliente o servidor UDP
2. Para un cliente, introduce la dirección y el puerto de destino; para un servidor, introduce el puerto de escucha
3. Escribe un payload y elige el modo texto o hexadecimal
4. Envía y luego inspecciona la respuesta y su dirección de origen en la vista de mensajes
5. Usa **Añadir cliente** para mantener varios destinos
6. Activa el envío periódico para tráfico repetido

## UDP frente a TCP para depuración

| Dimensión | UDP | TCP |
| ---- | ---- | ---- |
| Conexión | Sin conexión, envía de inmediato | Requiere handshake |
| Límites de mensaje | Conservados por datagrama | Flujo de bytes, necesita un decodificador |
| Fiabilidad | Sin garantía de entrega, sin retransmisión | Ordenado, fiable, retransmite |
| Difusión / multidifusión | Difusión admitida | Sin difusión |
| Uso típico | Descubrimiento, heartbeats, control en tiempo real | Transferencia de archivos, canales de comando de larga duración |

Como UDP puede perder paquetes, no concluyas que el interlocutor está roto tras un único envío sin respuesta. Comprueba primero el puerto de escucha, las reglas de firewall y el formato del payload.

## Preguntas frecuentes

### ¿Cómo uso la herramienta de depuración UDP?

Crea un cliente UDP y envía a un destino, o crea un servidor UDP y escucha en un puerto local. No hay handshake.

### ¿Por qué un envío tiene éxito pero no llega ninguna respuesta?

UDP no garantiza la entrega. Comprueba el receptor del destino, las reglas de firewall y el formato del payload.

### ¿Cómo recibo respuestas de varios dispositivos?

Envía el comando por difusión; NetAssistant muestra todas las respuestas y resalta los orígenes inesperados.

### ¿Sufre UDP problemas de paquetes pegados?

No. Los límites de datagrama se conservan, aunque los paquetes pueden perderse, duplicarse o reordenarse.

### ¿Admite difusión e IPv6?

Se admite el envío por difusión, y las direcciones pueden ser IPv4 o IPv6.

## Páginas relacionadas

- [Descubrimiento de dispositivos por difusión UDP](/es/udp-broadcast-device-discovery)
- [Herramienta de depuración TCP](/es/tcp-debug-tool)
- [Pruebas de carga TCP/UDP](/es/tcp-stress-test)
- [Herramienta de depuración de red para Windows](/es/windows-network-debug-tool)
- [Todas las funciones](/es/features)
- [Descargar NetAssistant](/es/download)
