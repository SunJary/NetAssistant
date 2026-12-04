---
title: "Envío hexadecimal - Payloads HEX y conversión ASCII"
description: "Envía bytes sin procesar en modo hexadecimal, convierte entre texto y hex byte a byte, escapa bytes no imprimibles y carga payloads desde archivos. Gratuita y multiplataforma."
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
            "description": "Una herramienta de depuración de red con envío/recepción hexadecimal, conversión byte a byte entre texto y hex, bytes no imprimibles escapados y payloads desde archivos.",
            "url": "https://netassistant.trydo.top/es/hex-send",
            "downloadUrl": "https://github.com/SunJary/NetAssistant/releases",
            "license": "https://www.apache.org/licenses/LICENSE-2.0",
            "offers": { "@type": "Offer", "price": "0", "priceCurrency": "USD" }
          },
          {
            "@type": "FAQPage",
            "mainEntity": [
              {
                "@type": "Question",
                "name": "¿Cuál es la diferencia entre envío de texto y hexadecimal?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "El texto codifica la entrada como UTF-8; el hexadecimal la interpreta como bytes hexadecimales y los envía tal cual."
                }
              },
              {
                "@type": "Question",
                "name": "¿Cómo convierto entre texto y hexadecimal?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Al cambiar de modo se convierte todo el payload; el menú de mensajes y la caja de herramientas ofrecen conversiones puntuales, byte a byte."
                }
              },
              {
                "@type": "Question",
                "name": "¿Cómo se muestran los bytes no imprimibles?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Se escapan como \\xNN, por ejemplo 0x00 pasa a ser \\x00."
                }
              },
              {
                "@type": "Question",
                "name": "¿Puedo enviar el contenido de un archivo?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Sí. El origen desde archivo admite UTF-8 / GBK / ANSI con un límite de 1 MiB."
                }
              },
              {
                "@type": "Question",
                "name": "¿Admite envío hexadecimal por puerto serie?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "No. El envío/recepción hexadecimal funciona sobre TCP/UDP/MQTT; NetAssistant no admite puertos serie."
                }
              }
            ]
          }
        ]
      }
---

# Envío hexadecimal: controla cada byte que pones en el cable

El modo texto está bien para JSON, comandos AT y logs, pero los protocolos binarios no entienden cadenas. Las cabeceras de trama como `AA 55`, las direcciones de registro como `0x00 0x0A` y los terminadores como `0D 0A` deben salir como bytes. El **modo hexadecimal** de NetAssistant envía bytes sin procesar: no envía los caracteres «AA 55» como texto.

> [Descargar NetAssistant](/es/download) · [Herramienta de depuración TCP](/es/tcp-debug-tool) · [Todas las funciones](/es/features)

![Envío y recepción hexadecimal](../../assets/screenshots/en/screenshot_hex.png)

## Para quién es

- **Integración de protocolos binarios**: cabeceras personalizadas, longitudes, bytes de comando y checksums
- **Comandos de dispositivos**: tramas que contienen `0x00` o datos no imprimibles
- **Repetición de protocolos**: pegar una trama de una captura o un manual y reenviarla sin cambios
- **Comprobaciones de checksum**: calcular un CRC antes de enviar y compararlo con la respuesta

## Modo texto frente a modo hexadecimal

| Modo | Qué envía `41 42` | Ideal para |
| ---- | ---- | ---- |
| Texto | Los bytes UTF-8 de `4`, `1`, espacio, `4`, `2` | JSON, comandos AT, logs legibles |
| Hexadecimal | Los dos bytes `0x41` `0x42` | Tramas binarias, protocolos de longitud fija, checksums |

El error más común es escribir una trama en hexadecimal pero olvidar cambiar de modo, de modo que el interlocutor recibe una cadena ASCII. Comprueba el modo antes de enviar, y revisa el formato de visualización en el área de recepción.

## Conversión y escapado

- Cambiar el área de envío entre texto y hexadecimal convierte el payload como UTF-8
- El menú contextual de mensajes ofrece **Convertir a Hex / Convertir a texto**, con el resultado en una ventana desde la que puedes copiar
- El grupo Convertir de la caja de herramientas tiene bloques separados de texto → hex y hex → texto
- Los bytes no imprimibles se escapan como `\xNN`, y la conversión de ida y vuelta es byte a byte
- Se pueden aplicar seis checksums a una selección o a un mensaje completo: XOR / Sum8 / LRC / CRC16-Modbus / CRC16-CCITT-FALSE / CRC32

![Conversión de texto y hexadecimal](../../assets/screenshots/en/screenshot_text_hex_convert.png)

## Un flujo de envío completo

Tomemos una trama personalizada `AA 55 | longitud | comando | datos | CRC16`:

1. Ensambla los bytes sin el checksum, p. ej. `AA 55 04 01 00 02 03 04`
2. Pégalos en el grupo Checksum de la caja de herramientas y lee el resultado de CRC16
3. Añade el checksum en el orden de bytes que requiera tu protocolo
4. Cambia al modo hexadecimal, pega la trama completa y envía
5. Mantén el área de recepción en visualización hexadecimal y compara la respuesta byte a byte

Activa el envío periódico para comandos repetidos, o usa reglas de respuesta para devolver una trama fija cuando coincidan los bytes de la petición.

## Origen desde archivo

Para tramas largas exportadas desde firmware o una captura de paquetes, evita el copiar y pegar manual: el origen desde archivo carga un archivo local en el área de envío, admite decodificación UTF-8 / GBK / ANSI con vista previa, muestra un tamaño de archivo legible y acepta hasta **1 MiB** por archivo.

## Preguntas frecuentes

### ¿Cuál es la diferencia entre envío de texto y hexadecimal?

El texto codifica la entrada como UTF-8; el hexadecimal la interpreta como bytes hexadecimales y los envía tal cual.

### ¿Cómo convierto entre texto y hexadecimal?

Al cambiar de modo se convierte todo el payload; el menú de mensajes y la caja de herramientas ofrecen conversiones puntuales, byte a byte.

### ¿Cómo se muestran los bytes no imprimibles?

Se escapan como `\xNN`, por ejemplo `0x00` pasa a ser `\x00`.

### ¿Puedo enviar el contenido de un archivo?

Sí. El origen desde archivo admite UTF-8 / GBK / ANSI con un límite de 1 MiB.

### ¿Admite envío hexadecimal por puerto serie?

No. El envío/recepción hexadecimal funciona sobre TCP/UDP/MQTT; NetAssistant no admite puertos serie.

## Páginas relacionadas

- [Depuración Modbus TCP](/es/modbus-tcp)
- [Herramienta de depuración TCP](/es/tcp-debug-tool)
- [Paquetes pegados en TCP](/es/tcp-sticky-packet)
- [Herramienta de depuración de red para Windows](/es/windows-network-debug-tool)
- [Todas las funciones](/es/features)
- [Descargar NetAssistant](/es/download)
