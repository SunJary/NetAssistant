---
title: "Depuración Modbus TCP - Tramas y CRC16"
description: "Crea y envía tramas Modbus TCP como hexadecimal estructurado, inspecciona las respuestas sin procesar, exporta registros y calcula CRC16-Modbus en la caja de herramientas. Sin analizador Modbus nativo."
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
            "description": "Una herramienta de depuración de red para crear y enviar tramas Modbus TCP en hexadecimal, con CRC16-Modbus en la caja de herramientas y respuestas automáticas.",
            "url": "https://netassistant.trydo.top/es/modbus-tcp",
            "downloadUrl": "https://github.com/SunJary/NetAssistant/releases",
            "license": "https://www.apache.org/licenses/LICENSE-2.0",
            "offers": { "@type": "Offer", "price": "0", "priceCurrency": "USD" }
          },
          {
            "@type": "FAQPage",
            "mainEntity": [
              {
                "@type": "Question",
                "name": "¿NetAssistant es un cliente del protocolo Modbus?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "No. Proporciona conectividad TCP y envío/recepción hexadecimal; tú construyes los códigos de función y los datos."
                }
              },
              {
                "@type": "Question",
                "name": "¿Modbus TCP necesita un CRC?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "No. MBAP incluye un campo de longitud y TCP garantiza la integridad; CRC16-Modbus es para tramas RTU."
                }
              },
              {
                "@type": "Question",
                "name": "¿Cómo construyo una petición?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Concatena ID de transacción + 0000 + longitud + ID de unidad + código de función + datos, y luego envíalo en modo hexadecimal."
                }
              },
              {
                "@type": "Question",
                "name": "¿Puede simular un esclavo Modbus?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "A nivel de bytes: escucha en el 502 con un servidor TCP y devuelve hex fijo mediante reglas de respuesta. Los modelos de registros y los códigos de excepción necesitan un dispositivo real o un simulador dedicado."
                }
              },
              {
                "@type": "Question",
                "name": "¿Por qué no responde el dispositivo?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Comprueba que el puerto es el 502, que el ID de unidad es correcto, que el campo de longitud coincide con el número real de bytes y si el dispositivo espera el formato RTU sobre TCP."
                }
              }
            ]
          }
        ]
      }
---

# Depuración Modbus TCP: hablar en tramas hexadecimales

Primero, el límite: **NetAssistant no es un cliente del protocolo Modbus**. No entiende códigos de función, direcciones de registro ni modelos de datos, y no incluye ninguna tabla de puntos. Proporciona una conexión TCP y envío/recepción hexadecimal: tú construyes los bytes según la especificación Modbus, y la herramienta los envía tal cual y muestra la respuesta. Para trabajos de integración en los que cada byte importa, eso suele ser más directo.

> [Descargar NetAssistant](/es/download) · [Herramienta de depuración TCP](/es/tcp-debug-tool) · [Todas las funciones](/es/features)

![Envío y recepción hexadecimal](../../assets/screenshots/en/screenshot_hex.png)

## Para quién es

- **Integración de PLC y gateways**: comprobar que el puerto 502 responde y que las tramas están bien estructuradas
- **Desarrollo de protocolos**: comparar peticiones y respuestas byte a byte, incluidos la longitud MBAP y el ID de unidad
- **Reproducción de fallos**: reenviar una única trama para decidir si el problema está en la trama o en la aplicación
- **Comprobaciones rápidas**: evitar instalar un maestro Modbus completo para una sesión de depuración

## Estructura de una trama Modbus TCP

Una trama Modbus TCP es una cabecera MBAP seguida de una PDU:

| Campo | Longitud | Significado |
| ---- | ---- | ---- |
| ID de transacción | 2 bytes | Empareja petición y respuesta; un contador funciona bien |
| ID de protocolo | 2 bytes | Siempre `00 00` para Modbus |
| Longitud | 2 bytes | Número de bytes siguientes (ID de unidad + PDU) |
| ID de unidad | 1 byte | Dirección de esclavo, a menudo usada detrás de gateways |
| Código de función | 1 byte | p. ej. 03 leer registros de retención, 06 escribir un registro |
| Datos | N bytes | Dirección inicial, cantidad o valor |

Nota: **Modbus TCP no tiene CRC**. La integridad la aportan TCP y el campo de longitud MBAP. `CRC16-Modbus` es un checksum de Modbus RTU y solo va al final de una trama RTU.

## Ejemplo: leer registros de retención

Leer 10 registros de retención a partir de la dirección 0 desde la unidad 1:

```text
00 01 00 00 00 06 01 03 00 00 00 0A
```

- `00 01`: ID de transacción
- `00 00`: ID de protocolo
- `00 06`: longitud = ID de unidad (1) + código de función (1) + datos (4)
- `01`: ID de unidad
- `03`: leer registros de retención
- `00 00`: dirección inicial
- `00 0A`: cantidad, 10 registros

Una respuesta normal podría ser:

```text
00 01 00 00 00 05 01 03 02 00 64
```

`00 64` es 100 en decimal. Si el código de función pasa a `83`, el esclavo devolvió una excepción; consulta el manual del dispositivo para problemas de dirección ilegal, cantidad ilegal o permisos.

## Cómo hacerlo en NetAssistant

1. Crea un cliente TCP y conéctate al dispositivo en el puerto 502
2. Cambia el área de envío al modo hexadecimal y pega la trama completa
3. Envía e inspecciona la respuesta; mantén la visualización hexadecimal para la comparación byte a byte
4. Para sondeos, activa el envío periódico y ajusta el intervalo a tu periodo de muestreo
5. Para simular un esclavo, crea un servidor TCP en el puerto 502 y usa reglas de respuesta para devolver una respuesta hex fija cuando coincidan los bytes de la petición

![Conversión de texto y hexadecimal](../../assets/screenshots/en/screenshot_text_hex_convert.png)

## Dónde encaja CRC16-Modbus

Las tramas Modbus RTU por puerto serie terminan con un CRC de 2 bytes, con el byte bajo primero. El grupo Checksum de la caja de herramientas ofrece `CRC16-Modbus`: pega los bytes hex sin el CRC para obtener el valor. Dado que NetAssistant no admite puertos serie, esto es útil principalmente para:

- Verificar una trama RTU capturada en un rastreo o documentada en un manual
- Preparar bytes RTU para un gateway o convertidor de protocolo

Las tramas Modbus TCP no necesitan ni llevan este checksum.

## Preguntas frecuentes

### ¿NetAssistant es un cliente del protocolo Modbus?

No. Proporciona conectividad TCP y envío/recepción hexadecimal; tú construyes los códigos de función y los datos.

### ¿Modbus TCP necesita un CRC?

No. MBAP incluye un campo de longitud y TCP garantiza la integridad; CRC16-Modbus es para tramas RTU.

### ¿Cómo construyo una petición?

Concatena ID de transacción + 0000 + longitud + ID de unidad + código de función + datos, y luego envíalo en modo hexadecimal.

### ¿Puede simular un esclavo Modbus?

A nivel de bytes: escucha en el 502 con un servidor TCP y devuelve hex fijo mediante reglas de respuesta. Los modelos de registros y los códigos de excepción necesitan un dispositivo real o un simulador dedicado.

### ¿Por qué no responde el dispositivo?

Comprueba que el puerto es el 502, que el ID de unidad es correcto, que el campo de longitud coincide con el número real de bytes y si el dispositivo espera el formato RTU sobre TCP.

## Páginas relacionadas

- [Envío hexadecimal](/es/hex-send)
- [Herramienta de depuración TCP](/es/tcp-debug-tool)
- [Paquetes pegados en TCP](/es/tcp-sticky-packet)
- [Herramienta de depuración de red para Windows](/es/windows-network-debug-tool)
- [Todas las funciones](/es/features)
- [Descargar NetAssistant](/es/download)
