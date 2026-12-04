---
title: "Paquetes pegados en TCP - Causas y soluciones"
description: "Por qué ocurren los paquetes pegados y divididos en TCP, cuatro soluciones de delimitación en la capa de aplicación (longitud fija, delimitador, prefijo de longitud, JSON) y cómo depurarlos."
head:
  - - script
    - type: application/ld+json
    - |
      {
        "@context": "https://schema.org",
        "@graph": [
          {
            "@type": "Article",
            "headline": "Paquetes pegados en TCP: causas, cuatro soluciones y depuración",
            "description": "Explica por qué ocurren los paquetes pegados y divididos en TCP, compara la delimitación por longitud fija, delimitador, prefijo de longitud y formato autodescriptivo, y muestra cómo depurarlos.",
            "inLanguage": "es",
            "datePublished": "2026-11-11",
            "dateModified": "2026-11-11",
            "author": { "@type": "Organization", "name": "NetAssistant" },
            "publisher": { "@type": "Organization", "name": "NetAssistant" },
            "mainEntityOfPage": "https://netassistant.trydo.top/es/tcp-sticky-packet"
          },
          {
            "@type": "FAQPage",
            "mainEntity": [
              {
                "@type": "Question",
                "name": "¿Cuál es la diferencia entre paquetes pegados y divididos?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Los paquetes pegados fusionan varios mensajes en una sola lectura; los paquetes divididos reparten un mensaje entre varias lecturas. En ambos casos la aplicación no ha definido los límites de mensaje."
                }
              },
              {
                "@type": "Question",
                "name": "¿Por qué funciona en local pero falla en producción?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Las pruebas locales suelen tener escrituras pequeñas y pausas grandes, por lo que un envío tiende a corresponder a una recepción. En producción, Nagle, la coalescencia de búferes, la latencia y la concurrencia cambian los límites de lectura."
                }
              },
              {
                "@type": "Question",
                "name": "¿Debe el prefijo de longitud ser big-endian o little-endian?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Cualquiera funciona si ambas partes están de acuerdo, pero el orden de bytes de red big-endian es la convención habitual. Usa un entero sin signo de 4 bytes e impón un tamaño máximo de trama."
                }
              },
              {
                "@type": "Question",
                "name": "¿Qué delimitador debo usar?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Elige una secuencia que no pueda aparecer en el payload. Los protocolos de texto suelen usar \\n o \\r\\n; si el payload puede contenerla, escápala o usa un prefijo de longitud en su lugar."
                }
              },
              {
                "@type": "Question",
                "name": "¿Por qué HTTP no tiene paquetes pegados?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "HTTP define los límites de mensaje en la capa de aplicación con Content-Length, codificación chunked o tramas con prefijo de longitud."
                }
              },
              {
                "@type": "Question",
                "name": "¿UDP tiene paquetes pegados?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "No. UDP conserva los límites de mensaje, pero puede perder, reordenar o duplicar datagramas y fragmentarlos por encima de la MTU."
                }
              }
            ]
          }
        ]
      }
---

# Paquetes pegados en TCP: causas, cuatro soluciones y depuración

**Respuesta breve**: TCP es un flujo de bytes y no conserva los límites de mensaje. Los paquetes pegados no son un fallo de TCP; ocurren cuando la aplicación no ha definido dónde empieza y termina un mensaje. La solución es la delimitación en la capa de aplicación: longitud fija, delimitador, prefijo de longitud o un formato autodescriptivo.

## Cómo se ven los paquetes pegados y divididos

Supongamos que un cliente envía tres mensajes:

```text
Message A: hello
Message B: world
Message C: netassistant
```

Un receptor que llama a `recv` puede ver:

| Caso | Contenido devuelto por un recv | Síntoma |
| ---- | ---- | ---- |
| Normal | `hello`, `world`, `netassistant` en tres lecturas | Esperado |
| Pegado | `helloworldnetassistant` en una lectura | Varios mensajes fusionados |
| Dividido | `hel`, luego `loworld` | Un mensaje dividido |
| Mixto | `hellowor`, luego `ldnetassistant` | Ambos a la vez |

Los paquetes pegados y divididos son el mismo problema: **el receptor no puede determinar los límites de mensaje a partir del flujo de bytes por sí solo**.

## Por qué ocurre

- **TCP es un flujo de bytes**: garantiza bytes ordenados y fiables, no los límites de `write` del emisor
- **Algoritmo de Nagle**: las escrituras pequeñas pueden fusionarse antes de la transmisión
- **Límites MSS/MTU**: los mensajes grandes se segmentan en la capa IP/TCP
- **Búfer de recepción**: el kernel puede fusionar varias llegadas, de modo que un `recv` puede devolver varios mensajes
- **Escrituras consecutivas**: un bucle de llamadas `send` pequeñas es un desencadenante habitual

El punto clave: desactivar Nagle o dormir entre envíos solo reduce la probabilidad. No garantiza que un `send` corresponda a un `recv`.

## Cuatro soluciones de delimitación

### 1. Longitud fija

Todos los mensajes tienen la misma longitud, rellenados con espacios o ceros si es necesario.

- Ventajas: la más simple y rápida de analizar
- Inconvenientes: desperdicia ancho de banda y es inflexible
- Ideal para: comandos binarios de formato fijo y protocolos industriales heredados

### 2. Delimitador

Usa un carácter o secuencia especial como marca de fin, como `\n`, `\r\n`, `\0` o un delimitador personalizado.

- Ventajas: legible y fácil de inspeccionar
- Inconvenientes: el contenido debe escapar el delimitador; no sirve para datos binarios
- Ideal para: comandos AT, logs, JSON Lines y otros protocolos de texto

### 3. Prefijo de longitud

Antepón a cada mensaje un campo de longitud de tamaño fijo. El receptor lee primero la longitud y luego exactamente esos bytes de payload.

```text
+----------+------------------+
| 4B length|   N bytes payload |
+----------+------------------+
```

- Ventajas: compatible con binarios, eficiente e inequívoco
- Inconvenientes: ambas partes deben acordar el orden de bytes, el tamaño del campo y la longitud máxima de trama
- Ideal para: protocolos binarios personalizados, RPC, protocolos de juegos y protocolos de dispositivos IoT

### 4. Formato autodescriptivo

Usa JSON, Protobuf o MessagePack para que el analizador sepa cuándo termina un objeto completo. Ten en cuenta que JSON sobre TCP sigue necesitando delimitación, normalmente un salto de línea o un prefijo de longitud.

- Ventajas: extensible y fácil de evolucionar
- Inconvenientes: mayor coste de análisis; JSON es verboso
- Ideal para: configuración, mensajes de negocio y API de depuración

### Comparación

| Solución | Límite | Ventajas | Inconvenientes | Uso típico |
| ---- | ---- | ---- | ---- | ---- |
| Longitud fija | Número de bytes fijo | La más simple, la más rápida | Inflexible, desperdicia | Comandos fijos |
| Delimitador | Carácter especial | Legible | Necesita escapes, no seguro para binarios | Protocolos de texto, logs |
| Prefijo de longitud | Campo de longitud | Compatible con binarios, eficiente | Hay que definir el orden de bytes y los límites | Protocolos binarios personalizados |
| Autodescriptivo | La propia estructura | Extensible | Coste de análisis y tamaño | Mensajes JSON/Protobuf |

## Ejemplos de código

### Prefijo de longitud: receptor en Python

```python
import struct

MAX_FRAME = 1024 * 1024  # 1 MiB, prevents memory abuse

def recv_exact(sock, n):
    buf = b""
    while len(buf) < n:
        chunk = sock.recv(n - len(buf))
        if not chunk:
            raise ConnectionError("connection closed")
        buf += chunk
    return buf

def recv_frame(sock):
    header = recv_exact(sock, 4)
    (length,) = struct.unpack(">I", header)  # big-endian uint32
    if length > MAX_FRAME:
        raise ValueError(f"frame too large: {length}")
    return recv_exact(sock, length)
```

El emisor escribe `struct.pack(">I", len(payload)) + payload`.

### Delimitador: dividir por salto de línea

```python
buffer = b""

while True:
    chunk = sock.recv(4096)
    if not chunk:
        break
    buffer += chunk
    while b"\n" in buffer:
        line, buffer = buffer.split(b"\n", 1)
        handle(line)  # process one complete line
```

Conserva la cola incompleta en `buffer`; no la borres tras cada `recv`.

## Depurar paquetes pegados con NetAssistant

NetAssistant ofrece cuatro decodificadores del lado de recepción, para que puedas comparar los bytes sin procesar con los mensajes delimitados:

1. Crea una conexión cliente o servidor TCP
2. Elige **Sin procesar / Delimitado por líneas / Prefijo de longitud / JSON** como decodificador
3. Envía tráfico de prueba y comprueba si la vista de recepción divide los mensajes correctamente
4. Cambia al modo hexadecimal para inspeccionar los campos de longitud, los delimitadores y el orden de bytes
5. Usa la búsqueda, los favoritos y la exportación para investigar sesiones de larga duración

![Configuración del decodificador TCP de NetAssistant](../../assets/screenshots/en/screenshot_tcp_decoder.png)

El decodificador de prefijo de longitud necesita el tamaño del campo y el orden de bytes; el decodificador de líneas necesita un delimitador; el decodificador JSON delimita objetos JSON completos.

## Conceptos erróneos habituales

- **«Los paquetes pegados son un fallo de TCP»**: no. TCP proporciona un flujo de bytes; la delimitación corresponde a la aplicación
- **«Un búfer de recepción más grande lo soluciona»**: el tamaño del búfer cambia los tiempos, no los límites de mensaje
- **«Dormir tras cada envío»**: solo reduce la probabilidad, no garantiza la corrección
- **«UDP también tiene paquetes pegados»**: UDP está orientado a datagramas y conserva los límites de mensaje; en cambio, tiene problemas de pérdida, reordenación y fragmentación
- **«HTTP no tiene problemas, así que TCP está bien»**: HTTP define Content-Length, codificación chunked o longitudes de trama. Eso es exactamente la delimitación en la capa de aplicación

## Preguntas frecuentes

### ¿Cuál es la diferencia entre paquetes pegados y divididos?

Los paquetes pegados fusionan varios mensajes en una sola lectura; los paquetes divididos reparten un mensaje entre varias lecturas. En ambos casos la aplicación no ha definido los límites de mensaje.

### ¿Por qué funciona en local pero falla en producción?

Las pruebas locales suelen tener escrituras pequeñas y pausas grandes, por lo que un `send` tiende a corresponder a un `recv`. En producción, Nagle, la coalescencia de búferes, la latencia y la concurrencia cambian los límites de lectura.

### ¿Debe el prefijo de longitud ser big-endian o little-endian?

Cualquiera funciona si ambas partes están de acuerdo, pero el orden de bytes de red big-endian es la convención habitual. Usa un entero sin signo de 4 bytes e impón un tamaño máximo de trama.

### ¿Qué delimitador debo usar?

Elige una secuencia que no pueda aparecer en el payload. Los protocolos de texto suelen usar `\n` o `\r\n`; si el payload puede contenerla, escápala o usa un prefijo de longitud en su lugar.

### ¿Por qué HTTP no tiene paquetes pegados?

HTTP define los límites de mensaje en la capa de aplicación con `Content-Length`, codificación chunked o tramas con prefijo de longitud.

### ¿UDP tiene paquetes pegados?

No. UDP conserva los límites de mensaje, pero puede perder, reordenar o duplicar datagramas y fragmentarlos por encima de la MTU.

## Páginas relacionadas

- [Guía de depuración TCP/UDP](/es/guide/tcp-udp)
- [Herramienta de depuración TCP](/es/tcp-debug-tool)
- [Todas las funciones](/es/features)
- [Comparación con la alternativa NetAssist](/es/compare/netassist)
- [Descargar NetAssistant](/es/download)
