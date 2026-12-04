---
title: "Herramienta de depuración de red para Windows - TCP/UDP"
description: "Herramienta de depuración de red para Windows gratuita y de código abierto con cliente y servidor TCP/UDP, decodificadores de paquetes pegados, depuración MQTT 3.1.1 / 5.0 y pruebas de carga TCP/UDP integradas."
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
            "operatingSystem": "Windows 10, Windows 11",
            "description": "Herramienta de depuración de red para Windows gratuita y de código abierto con cliente y servidor TCP/UDP, decodificadores de paquetes pegados TCP, depuración MQTT y pruebas de carga TCP/UDP.",
            "url": "https://netassistant.trydo.top/es/windows-network-debug-tool",
            "downloadUrl": "https://github.com/SunJary/NetAssistant/releases",
            "license": "https://www.apache.org/licenses/LICENSE-2.0",
            "offers": { "@type": "Offer", "price": "0", "priceCurrency": "USD" }
          },
          {
            "@type": "FAQPage",
            "mainEntity": [
              {
                "@type": "Question",
                "name": "¿Cómo instalo NetAssistant en Windows?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Ejecuta winget install SunJary.NetAssistant en PowerShell o Terminal, o descarga el instalador/zip portable desde la página de descarga."
                }
              },
              {
                "@type": "Question",
                "name": "¿NetAssistant es compatible con Windows 7?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "No. NetAssistant requiere Windows 10 versión 1709 (Build 16299) o posterior, y no admite Windows Server 2016 ni anteriores."
                }
              },
              {
                "@type": "Question",
                "name": "¿Hay una compilación para Windows ARM64?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Sí. Descarga netassistant-windows-aarch64.zip para dispositivos ARM64."
                }
              },
              {
                "@type": "Question",
                "name": "¿En qué se diferencia NetAssistant de NetAssist?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "NetAssist solo funciona en Windows y es de código cerrado. NetAssistant es gratuita, de código abierto y multiplataforma, con cuatro decodificadores TCP y pruebas de carga integradas. Consulta la comparación para más detalles."
                }
              },
              {
                "@type": "Question",
                "name": "¿Es gratis?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Sí. NetAssistant se publica bajo la licencia Apache-2.0 y todas las funciones son gratuitas."
                }
              },
              {
                "@type": "Question",
                "name": "¿Admite IPv6?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Sí. Las conexiones aceptan direcciones IPv4 o IPv6 como ::1 o fe80::xxxx tanto en modo cliente como en modo servidor."
                }
              }
            ]
          }
        ]
      }
---

# Herramienta de depuración de red para Windows: depuración TCP/UDP, pruebas de carga y MQTT

Si depuras TCP/UDP en Windows, probablemente hayas usado **NetAssist** (网络调试助手): pequeña y directa, pero solo para Windows, de código cerrado, con escasa ayuda para los paquetes pegados TCP y sin pruebas de carga integradas.

NetAssistant es una herramienta de depuración de red para Windows gratuita y de código abierto para Windows 10/11. Combina un cliente y servidor TCP/UDP, cuatro decodificadores TCP, depuración MQTT 3.1.1 / 5.0, envío/recepción hexadecimal, gestión de mensajes y pruebas de carga de alta concurrencia solo TCP/UDP en una única aplicación de escritorio nativa.

> [Descargar para Windows](/es/download) · [Todas las funciones](/es/features) · [Primeros pasos](/es/guide/)

![Interfaz del cliente de NetAssistant](../../assets/screenshots/en/screenshot_client.png)

## Por qué los usuarios de Windows eligen NetAssistant

- **Gratuita y de código abierto**: licencia Apache-2.0, todas las funciones disponibles, código fuente en GitHub
- **Decodificadores de paquetes pegados**: decodificadores TCP de datos sin procesar, delimitado por líneas, prefijo de longitud y JSON
- **Pruebas de carga integradas**: QPS más latencia p50/p95/p99 sin instalar otra herramienta
- **Múltiples protocolos en una sola aplicación**: cliente y servidor TCP/UDP, cliente MQTT 3.1.1 / 5.0, pila dual IPv4/IPv6
- **Rendimiento nativo**: Rust + Tokio, arranque rápido, bajo consumo de memoria y una interfaz renderizada con GPUI

## Instalar en Windows

### Opción 1: winget (recomendado)

```bash
winget install SunJary.NetAssistant
```

Actualiza más adelante con:

```bash
winget upgrade SunJary.NetAssistant
```

### Opción 2: instalador

Descarga `netassistant-windows-x86_64-setup.exe` desde la [página de descarga](/es/download) y sigue el asistente. Crea automáticamente accesos directos en el menú Inicio y en el escritorio.

### Opción 3: zip portable

Descarga `netassistant-windows-x86_64.zip`, descomprímelo y ejecuta `netassistant.exe`.

### Dispositivos ARM64

Para Surface Pro X, portátiles Snapdragon y otros dispositivos ARM64, descarga `netassistant-windows-aarch64.zip`. winget y el instalador actualmente solo ofrecen compilaciones x64; la compilación ARM64 es un artefacto automatizado que no se ha probado por completo en dispositivos físicos.

## Funciones principales

### Cliente y servidor TCP/UDP

Crea conexiones cliente TCP, servidor TCP, cliente UDP y servidor UDP en una sola interfaz, con depuración de múltiples pestañas, configuraciones guardadas y vinculación de dirección/puerto local.

### Paquetes pegados TCP y cuatro decodificadores

TCP es un flujo de bytes, por lo que los paquetes pegados y divididos son inevitables. NetAssistant ofrece decodificadores de datos sin procesar, delimitado por líneas, prefijo de longitud y JSON para que el receptor pueda dividir los mensajes por el límite del protocolo en lugar de contar bytes a mano.

![Configuración del decodificador TCP](../../assets/screenshots/en/screenshot_tcp_decoder.png)

### Pruebas de carga integradas

Ejecuta pruebas TCP/UDP de alta concurrencia en modo Ping-Pong o de throughput. Consulta el QPS, la tasa de éxito, las conexiones activas, la latencia p50/p95/p99 y el desglose de fallos en tiempo real, y luego exporta un informe CSV. Consulta la [guía de pruebas de carga](/es/guide/stress).

### Depuración MQTT 3.1.1 / 5.0

Crea una conexión MQTT con la dirección del broker, el ID de cliente, las credenciales, el Keep-alive y los ajustes de última voluntad. Añade o elimina suscripciones en tiempo de ejecución y publica con tema, QoS y retain.

### Caja de herramientas integrada

Las herramientas de conversión, checksum, hash, tiempo, JSON, codificación y aleatorio están en una pestaña permanente: conversión hex/texto, CRC16/CRC32, MD5/SHA, conversión de marcas de tiempo, codificación Base64/URL y generación de claves UUID / SM2 / SM4.

## NetAssistant frente a NetAssist

| Dimensión | NetAssistant | NetAssist |
| ---- | ---- | ---- |
| Plataforma | Windows / macOS / Linux (x64 + ARM64) | Solo Windows |
| Código abierto | Apache-2.0 | Código cerrado |
| Decodificadores de paquetes pegados TCP | Sin procesar / línea / prefijo de longitud / JSON | Limitados |
| Pruebas de carga integradas | QPS + p50/p95/p99 | No |
| IPv6 | Compatibilidad total | Parcial |
| Exportación de mensajes | TXT / JSON / CSV | Limitada |
| Respuesta automática / envío periódico | Sí | Sí |

Consulta la [comparación de herramientas](/es/comparison) completa, o lee la [guía de la alternativa NetAssist](/es/compare/netassist).

## Casos de uso típicos

- **Depuración de hardware y sistemas embebidos**: simular un dispositivo o servidor para verificar formatos de protocolo y manejo de errores
- **Industrial e IoT**: descubrimiento por difusión UDP, envío/recepción hexadecimal y resaltado de respuestas de direcciones inesperadas
- **Verificación de backend**: actuar como cliente o servidor TCP/UDP para validar la lógica de comunicación
- **Docencia y laboratorios**: gratuita, fácil de instalar y adecuada para cursos de programación de redes

## Requisitos del sistema

| Elemento | Requisito |
| ---- | ---- |
| SO | Windows 10 versión 1709 (Build 16299) o posterior, incluido Windows 11; Windows Server 2016 y anteriores no son compatibles |
| Arquitectura | x64 o ARM64 |
| Instalación | winget, instalador o zip portable |
| Licencia | Apache-2.0, uso gratuito |

## Preguntas frecuentes

### ¿Cómo instalo NetAssistant en Windows?

Ejecuta `winget install SunJary.NetAssistant` en PowerShell o Terminal, o descarga el instalador/zip portable desde la [página de descarga](/es/download).

### ¿NetAssistant es compatible con Windows 7?

No. NetAssistant requiere Windows 10 versión 1709 (Build 16299) o posterior, y no admite Windows Server 2016 ni anteriores.

### ¿Hay una compilación para Windows ARM64?

Sí. Descarga `netassistant-windows-aarch64.zip` para dispositivos ARM64.

### ¿En qué se diferencia NetAssistant de NetAssist?

NetAssist solo funciona en Windows y es de código cerrado. NetAssistant es gratuita, de código abierto y multiplataforma, con cuatro decodificadores TCP y pruebas de carga integradas. Consulta la [comparación](/es/comparison) para más detalles.

### ¿Es gratis?

Sí. NetAssistant se publica bajo la licencia Apache-2.0 y todas las funciones son gratuitas.

### ¿Admite IPv6?

Sí. Las conexiones aceptan direcciones IPv4 o IPv6 como `::1` o `fe80::xxxx` tanto en modo cliente como en modo servidor.

## Páginas relacionadas

- [Herramienta de depuración de red para Mac](/es/mac-network-debug-tool)
- [Herramienta de depuración de red para Linux](/es/linux-network-debug-tool)
- [Guía de depuración TCP/UDP](/es/guide/tcp-udp)
- [Descargar NetAssistant](/es/download)
