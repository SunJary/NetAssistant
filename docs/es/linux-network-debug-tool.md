---
title: "Herramienta de depuración de red para Linux - TCP/UDP"
description: "Herramienta de depuración de red para Linux gratuita y de código abierto: deb, AppImage y tar.gz para x86_64 y ARM64, cliente y servidor TCP/UDP, decodificadores y pruebas de carga TCP/UDP."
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
            "operatingSystem": "Linux x86_64, Linux ARM64",
            "description": "Herramienta de depuración de red para Linux gratuita y de código abierto con paquetes deb, AppImage y tar.gz para x86_64 y ARM64, cliente y servidor TCP/UDP, decodificadores y pruebas de carga TCP/UDP.",
            "url": "https://netassistant.trydo.top/es/linux-network-debug-tool",
            "downloadUrl": "https://github.com/SunJary/NetAssistant/releases",
            "license": "https://www.apache.org/licenses/LICENSE-2.0",
            "offers": { "@type": "Offer", "price": "0", "priceCurrency": "USD" }
          },
          {
            "@type": "FAQPage",
            "mainEntity": [
              {
                "@type": "Question",
                "name": "¿Cómo instalo NetAssistant en Linux?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "En Debian o Ubuntu, descarga el paquete deb y ejecuta sudo apt install ./netassistant-linux-x86_64.deb. Otras distribuciones pueden usar el paquete AppImage o tar.gz. Consulta la página de descarga."
                }
              },
              {
                "@type": "Question",
                "name": "¿Cómo soluciono el error de FUSE del AppImage?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Instala libfuse2 con sudo apt install libfuse2 y vuelve a ejecutar el AppImage."
                }
              },
              {
                "@type": "Question",
                "name": "¿Qué hago si falta libgtk-3.so.0?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Instala GTK3 con sudo apt install libgtk-3-0. El binario sin empaquetar y los paquetes tar.gz lo necesitan."
                }
              },
              {
                "@type": "Question",
                "name": "¿La compilación para Linux admite ARM64 y Raspberry Pi?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Sí. Hay disponibles paquetes aarch64 deb, AppImage y tar.gz."
                }
              },
              {
                "@type": "Question",
                "name": "¿NetAssistant tiene CLI?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "No, es una aplicación gráfica. Para pruebas con scripts, usa nc, socat o iperf; NetAssistant es para depuración gráfica, decodificación de paquetes pegados y métricas en vivo."
                }
              }
            ]
          }
        ]
      }
---

# Herramienta de depuración de red para Linux: depuración TCP/UDP y pruebas de carga

Linux tiene muchas herramientas de red, pero la mayoría son utilidades de línea de comandos como `nc`, `socat` y `tcpdump`: flexibles, pero sin una vista clara del intercambio de paquetes, con manejo manual de los paquetes pegados TCP y sin pruebas de carga integradas.

NetAssistant es una herramienta gráfica de depuración de red para Linux, gratuita y de código abierto, disponible como **deb, AppImage y tar.gz** para x86_64 y ARM64 (incluida Raspberry Pi). Cliente y servidor TCP/UDP, cuatro decodificadores de paquetes pegados, depuración MQTT 3.1.1 / 5.0 y pruebas de carga de alta concurrencia solo TCP/UDP conviven en una sola aplicación.

> [Descargar para Linux](/es/download) · [Todas las funciones](/es/features) · [Primeros pasos](/es/guide/)

![Interfaz del servidor de NetAssistant](../../assets/screenshots/en/screenshot_server.png)

## Por qué los usuarios de Linux eligen NetAssistant

- **Depuración gráfica de envío/recepción**: ve el intercambio de paquetes como un chat en lugar de montar argumentos de `nc`
- **Decodificadores del lado de recepción**: los decodificadores de datos sin procesar, delimitado por líneas, prefijo de longitud y JSON dividen los mensajes por el límite del protocolo
- **Pruebas de carga integradas**: QPS y latencia p50/p95/p99 sin desplegar un generador de carga aparte
- **Coherencia entre plataformas**: el mismo flujo de trabajo en Windows, macOS y Linux, con configuraciones guardadas
- **Compatibilidad con ARM64**: compilaciones nativas aarch64 para Raspberry Pi 5, servidores ARM y dispositivos similares

## Instalar en Linux

### Recomendado: paquete deb (Debian / Ubuntu y derivados)

1. Descarga `netassistant-linux-x86_64.deb` desde la [página de descarga](/es/download)
2. Instálalo y deja que apt resuelva las dependencias:

```bash
sudo apt install ./netassistant-linux-x86_64.deb
```

3. Inícialo desde el menú de aplicaciones o ejecuta `netassistant` en una terminal

### AppImage (portable, para Fedora / Arch y otros)

```bash
chmod +x netassistant-linux-x86_64.AppImage
./netassistant-linux-x86_64.AppImage
```

Si informa de un error de FUSE en el primer inicio:

```bash
sudo apt install libfuse2
```

### tar.gz (ligero)

```bash
tar -xzf netassistant-linux-x86_64.tar.gz
chmod +x netassistant
./netassistant
```

El binario sin empaquetar requiere GTK3. Si informa de que falta `libgtk-3.so.0`:

```bash
sudo apt install libgtk-3-0
```

### ARM64 / Raspberry Pi

Sustituye `x86_64` por `aarch64` en el nombre de archivo, por ejemplo `netassistant-linux-aarch64.deb`, `netassistant-linux-aarch64.AppImage` o `netassistant-linux-aarch64.tar.gz`. La compilación ARM64 es un artefacto automatizado que no se ha probado por completo en dispositivos físicos.

## Funciones principales

### Cliente y servidor TCP/UDP

Crea conexiones cliente TCP, servidor TCP, cliente UDP y servidor UDP con IPv4/IPv6, depuración de múltiples pestañas y vinculación de dirección/puerto local.

### Paquetes pegados TCP y cuatro decodificadores

Los paquetes pegados TCP son uno de los problemas más comunes al depurar servidores Linux. NetAssistant ofrece decodificadores de datos sin procesar, delimitado por líneas, prefijo de longitud y JSON en el lado de recepción.

![Configuración del decodificador TCP](../../assets/screenshots/en/screenshot_tcp_decoder.png)

### Pruebas de carga integradas

Evalúa la concurrencia, la distribución de latencia y la estabilidad: modos Ping-Pong y de throughput, QPS en tiempo real, p50/p95/p99, desglose de fallos y exportación CSV. Consulta la [guía de pruebas de carga](/es/guide/stress).

### Depuración MQTT

Un cliente MQTT 3.1.1 / 5.0 con gestión de suscripciones, QoS 0/1/2, retain, mensajes de última voluntad y respuesta automática.

### Caja de herramientas integrada

Herramientas de conversión, checksum, hash, tiempo, JSON, codificación y aleatorio en una pestaña permanente, incluidos conversión hex/texto, CRC16/CRC32, MD5/SHA, conversión de marcas de tiempo, codificación Base64/URL y generación de claves UUID / SM2 / SM4.

## NetAssistant frente a herramientas de línea de comandos

| Dimensión | NetAssistant | nc / socat | Wireshark / tshark |
| ---- | ---- | ---- | ---- |
| Forma | Aplicación gráfica | Línea de comandos | Captura y análisis de paquetes |
| Vista del intercambio de paquetes | Registro tipo chat con búsqueda, favoritos y exportación | Manejo manual de la salida | Vista por paquete |
| Decodificadores de paquetes pegados TCP | Sin procesar / línea / prefijo de longitud / JSON | Requiere análisis personalizado | Reensamblado de flujo parcial |
| Pruebas de carga integradas | QPS + p50/p95/p99 | No | No |
| Scripting | No | Potente | Potente (tshark) |
| Ideal para | Depuración gráfica y validación de protocolos | Scripts, tuberías y servidores | Solución de problemas basada en capturas |

`nc` y `socat` son mejores para scripting y entornos sin interfaz; Wireshark es mejor para la captura de paquetes. NetAssistant cubre el hueco de **envío/recepción gráfico, decodificación de paquetes pegados y métricas de carga en vivo**.

## Casos de uso típicos

- **Linux embebido / Raspberry Pi**: depurar TCP/UDP directamente en el dispositivo y verificar comandos de sensor o de control
- **Depuración de servidores**: actuar como cliente o servidor para validar formatos de protocolo y manejo de errores
- **Descubrimiento de dispositivos IoT**: enviar un comando de descubrimiento por difusión UDP y resaltar las respuestas de direcciones inesperadas
- **Docencia y laboratorios**: ejecutar laboratorios de programación de redes en un escritorio Linux sin una máquina virtual de Windows

## Requisitos del sistema

| Elemento | Requisito |
| ---- | ---- |
| SO | Ubuntu 22.04 o posterior, u otra distribución principal |
| Arquitectura | x86_64 o ARM64 (aarch64) |
| Gráficos | Se requiere GTK3; se recomienda una GPU compatible con Vulkan |
| Instalación | deb, AppImage o tar.gz |
| Licencia | Apache-2.0, uso gratuito |

## Preguntas frecuentes

### ¿Cómo instalo NetAssistant en Linux?

En Debian o Ubuntu, descarga el paquete deb y ejecuta `sudo apt install ./netassistant-linux-x86_64.deb`. Otras distribuciones pueden usar el paquete AppImage o tar.gz. Consulta la [página de descarga](/es/download).

### ¿Cómo soluciono el error de FUSE del AppImage?

Instala `libfuse2` con `sudo apt install libfuse2` y vuelve a ejecutar el AppImage.

### ¿Qué hago si falta libgtk-3.so.0?

Instala GTK3 con `sudo apt install libgtk-3-0`. El binario sin empaquetar y los paquetes tar.gz lo necesitan.

### ¿La compilación para Linux admite ARM64 y Raspberry Pi?

Sí. Hay disponibles paquetes aarch64 deb, AppImage y tar.gz.

### ¿NetAssistant tiene CLI?

No, es una aplicación gráfica. Para pruebas con scripts, usa `nc`, `socat` o `iperf`; NetAssistant es para depuración gráfica, decodificación de paquetes pegados y métricas en vivo.

## Páginas relacionadas

- [Herramienta de depuración de red para Windows](/es/windows-network-debug-tool)
- [Herramienta de depuración de red para Mac](/es/mac-network-debug-tool)
- [Guía de depuración TCP/UDP](/es/guide/tcp-udp)
- [Descargar NetAssistant](/es/download)
