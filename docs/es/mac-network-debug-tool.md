---
title: "Herramienta de depuración de red para Mac - TCP/UDP y MQTT"
description: "Herramienta de depuración TCP/UDP para macOS en Apple Silicon e Intel: modos cliente y servidor, decodificadores de paquetes pegados, MQTT y pruebas de carga TCP/UDP. Gratuita y de código abierto."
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
            "operatingSystem": "macOS 10.15+, Apple Silicon, Intel",
            "description": "Herramienta de depuración de red nativa para macOS en Apple Silicon e Intel con cliente y servidor TCP/UDP, decodificadores de paquetes pegados, MQTT y pruebas de carga solo TCP/UDP.",
            "url": "https://netassistant.trydo.top/es/mac-network-debug-tool",
            "downloadUrl": "https://github.com/SunJary/NetAssistant/releases",
            "license": "https://www.apache.org/licenses/LICENSE-2.0",
            "offers": { "@type": "Offer", "price": "0", "priceCurrency": "USD" }
          },
          {
            "@type": "FAQPage",
            "mainEntity": [
              {
                "@type": "Question",
                "name": "¿Existe una versión para Mac de NetAssist?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "NetAssist solo funciona en Windows. NetAssistant es una herramienta de depuración de red nativa para macOS que puede sustituirlo para la depuración TCP/UDP."
                }
              },
              {
                "@type": "Question",
                "name": "¿NetAssistant es compatible con Apple Silicon?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Sí. El DMG universal funciona en Macs Apple Silicon e Intel con macOS 10.15 o posterior."
                }
              },
              {
                "@type": "Question",
                "name": "¿Cómo abro una aplicación que macOS no puede verificar?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Haz clic derecho en NetAssistant y elige Abrir, o permítelo en Ajustes del Sistema > Privacidad y seguridad. Es normal en una aplicación que no está notarizada."
                }
              },
              {
                "@type": "Question",
                "name": "¿En qué se diferencia NetAssistant de Packet Sender?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Packet Sender cubre más protocolos, incluidos SSL/DTLS, HTTP y automatización por CLI. NetAssistant se centra en la depuración TCP/UDP con decodificadores de paquetes pegados y pruebas de carga. Consulta la comparación o la guía de la alternativa NetAssist."
                }
              },
              {
                "@type": "Question",
                "name": "¿Admite MQTT?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Sí, MQTT 3.1.1 / 5.0 con TLS, suscripciones, QoS 0/1/2, retain y mensajes de última voluntad. MQTT over WebSocket es compatible con ws:// y wss://; las funciones avanzadas de 5.0 no están disponibles."
                }
              }
            ]
          }
        ]
      }
---

# Herramienta de depuración de red para Mac: depuración TCP/UDP en macOS

Los desarrolladores que pasan de Windows a Mac a menudo se encuentran con el mismo problema: **NetAssist solo funciona en Windows**, y no hay muchas herramientas para Mac que combinen cliente y servidor TCP/UDP, manejo de paquetes pegados y pruebas de carga en un solo sitio.

NetAssistant es una herramienta de depuración de red nativa para macOS en Apple Silicon e Intel. Es gratuita y de código abierto, y reúne cliente y servidor TCP/UDP, cuatro decodificadores TCP, depuración MQTT 3.1.1 / 5.0, envío/recepción hexadecimal y pruebas de carga de alta concurrencia solo TCP/UDP en una sola aplicación.

> [Descargar para macOS](/es/download) · [Todas las funciones](/es/features) · [Primeros pasos](/es/guide/)

![Interfaz del cliente de NetAssistant en macOS](../../assets/screenshots/en/screenshot_client.png)

## Por qué los usuarios de Mac eligen NetAssistant

- **NetAssist no tiene versión para Mac**: continúa con un flujo de trabajo de depuración conocido en macOS
- **Compilación nativa**: Rust + GPUI, no un envoltorio de Electron, con arranque rápido y bajo consumo de memoria
- **Compatibilidad con Apple Silicon**: un DMG universal funciona en Macs M1/M2/M3 e Intel
- **Conjunto de funciones completo**: cliente y servidor TCP/UDP, decodificadores, MQTT, caja de herramientas y pruebas de carga TCP/UDP
- **Experiencia coherente**: el modo oscuro sigue al sistema, conexiones de múltiples pestañas y configuraciones guardadas

## Instalar en macOS

### Recomendado: DMG universal

1. Descarga `netassistant-macos-universal.dmg` desde la [página de descarga](/es/download)
2. Abre el DMG y arrastra NetAssistant a la carpeta Aplicaciones
3. Si macOS indica que no se puede verificar al desarrollador, haz clic derecho en NetAssistant y elige Abrir, o permítelo en Ajustes del Sistema > Privacidad y seguridad

Es el aviso normal para una aplicación que no está notarizada. No significa que la aplicación esté dañada, y no necesitas desactivar Gatekeeper.

### Alternativa: zip

Descarga `netassistant-macos-universal.zip` y descomprímelo. Se conservan los permisos de ejecución.

## Funciones principales

### Cliente y servidor TCP/UDP

Crea conexiones cliente TCP, servidor TCP, cliente UDP y servidor UDP en macOS, con IPv4/IPv6, depuración de múltiples pestañas y vinculación de dirección/puerto local.

### Paquetes pegados TCP y cuatro decodificadores

El receptor admite decodificadores de datos sin procesar, delimitado por líneas, prefijo de longitud y JSON, dividiendo los mensajes por el límite del protocolo. Tanto el envío como la recepción admiten los modos texto y hexadecimal.

![Configuración del decodificador TCP](../../assets/screenshots/en/screenshot_tcp_decoder.png)

### Pruebas de carga integradas

Prueba tu propio servidor sin instalar otra herramienta: QPS en tiempo real, latencia p50/p95/p99, desglose de fallos y exportación CSV. Consulta la [guía de pruebas de carga](/es/guide/stress).

### Depuración MQTT

Un cliente MQTT 3.1.1 / 5.0 con gestión de suscripciones, QoS 0/1/2, retain, mensajes de última voluntad y respuesta automática.

![Cliente MQTT](../../assets/screenshots/en/screenshot_mqtt_client.png)

### Caja de herramientas integrada

Herramientas de conversión, checksum, hash, tiempo, JSON, codificación y aleatorio en una pestaña permanente, para no tener que alternar entre el navegador y el editor mientras depuras.

## NetAssistant frente a otras herramientas para Mac

| Dimensión | NetAssistant | Packet Sender | Wireshark |
| ---- | ---- | ---- | ---- |
| Enfoque | Depuración de envío/recepción TCP/UDP | Envío/recepción multiprotocolo | Captura y análisis de paquetes |
| Cliente/servidor | TCP y UDP | Sí | No para envío/recepción interactivo |
| Decodificadores del lado de recepción | Sin procesar / línea / prefijo de longitud / JSON | No | Reensamblado de flujo parcial |
| Pruebas de carga integradas | QPS + percentiles de latencia | Básicas | No |
| Scripting/CLI | No | Sí | tshark |
| Licencia | Apache-2.0 | Código abierto | GPL |

Packet Sender cubre más protocolos, incluidos SSL/DTLS, HTTP y automatización por CLI. Wireshark es la herramienta para la captura de paquetes. NetAssistant está pensada para **el envío/recepción rápido TCP/UDP, el manejo de paquetes pegados y las pruebas de carga en un Mac**.

## Casos de uso típicos

- **Sistemas embebidos e IoT**: descubrimiento por difusión UDP, envío/recepción hexadecimal y resaltado de respuestas de direcciones inesperadas
- **Verificación de backend**: actuar como cliente o servidor TCP/UDP para validar la lógica de comunicación
- **Aprendizaje y docencia**: ejecutar laboratorios TCP/UDP en un Mac sin una máquina virtual de Windows
- **Trabajo multiplataforma**: mantener el mismo flujo de trabajo en Windows, Linux y macOS

## Requisitos del sistema

| Elemento | Requisito |
| ---- | ---- |
| SO | macOS 10.15 o posterior |
| Arquitectura | Apple Silicon e Intel (universal) |
| Instalación | DMG universal o zip |
| Licencia | Apache-2.0, uso gratuito |

## Preguntas frecuentes

### ¿Existe una versión para Mac de NetAssist?

NetAssist solo funciona en Windows. NetAssistant es una herramienta de depuración de red nativa para macOS que puede sustituirlo para la depuración TCP/UDP.

### ¿NetAssistant es compatible con Apple Silicon?

Sí. El DMG universal funciona en Macs Apple Silicon e Intel con macOS 10.15 o posterior.

### ¿Cómo abro una aplicación que macOS no puede verificar?

Haz clic derecho en NetAssistant y elige Abrir, o permítelo en Ajustes del Sistema > Privacidad y seguridad. Es normal en una aplicación que no está notarizada.

### ¿En qué se diferencia NetAssistant de Packet Sender?

Packet Sender cubre más protocolos, incluidos SSL/DTLS, HTTP y automatización por CLI. NetAssistant se centra en la depuración TCP/UDP con decodificadores de paquetes pegados y pruebas de carga. Consulta la [comparación](/es/comparison) o la [guía de la alternativa NetAssist](/es/compare/netassist).

### ¿Admite MQTT?

Sí, MQTT 3.1.1 / 5.0 con TLS, suscripciones, QoS 0/1/2, retain y mensajes de última voluntad. MQTT over WebSocket es compatible con ws:// y wss://; las funciones avanzadas de 5.0 no están disponibles.

## Páginas relacionadas

- [Herramienta de depuración de red para Windows](/es/windows-network-debug-tool)
- [Herramienta de depuración de red para Linux](/es/linux-network-debug-tool)
- [Guía de depuración TCP/UDP](/es/guide/tcp-udp)
- [Descargar NetAssistant](/es/download)
