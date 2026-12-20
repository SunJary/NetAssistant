---
title: "Guía de descubrimiento de dispositivos por difusión UDP"
description: "Descubre dispositivos de la LAN por difusión UDP: envía un payload de descubrimiento, recibe todas las respuestas y resalta las direcciones de origen inesperadas, además de solución de problemas."
head:
  - - script
    - type: application/ld+json
    - |
      {
        "@context": "https://schema.org",
        "@graph": [
          {
            "@type": "Article",
            "headline": "Descubrimiento de dispositivos por difusión UDP: guía de depuración en LAN",
            "description": "Cómo funciona el descubrimiento de dispositivos por difusión UDP, qué dirección de difusión usar, cómo depurarlo y cómo NetAssistant mantiene visible cada respuesta.",
            "inLanguage": "es",
            "datePublished": "2026-11-11",
            "dateModified": "2026-11-11",
            "author": { "@type": "Organization", "name": "NetAssistant" },
            "publisher": { "@type": "Organization", "name": "NetAssistant" },
            "mainEntityOfPage": "https://netassistant.trydo.top/es/udp-broadcast-device-discovery"
          },
          {
            "@type": "FAQPage",
            "mainEntity": [
              {
                "@type": "Question",
                "name": "¿Qué dirección de difusión UDP debo usar?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Usa la dirección de difusión dirigida a la subred, como 192.168.1.255 para 192.168.1.0/24, o 255.255.255.255. La difusión no atraviesa routers por defecto."
                }
              },
              {
                "@type": "Question",
                "name": "¿Por qué no recibo respuestas tras enviar una difusión?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Comprueba la dirección y el puerto de difusión, si el dispositivo solo escucha en multidifusión, el firewall local, la subred y el formato del payload de descubrimiento. Confirma con una captura de paquetes que la difusión se envió."
                }
              },
              {
                "@type": "Question",
                "name": "¿Debo usar difusión o multidifusión?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "La difusión es más simple pero se limita a una LAN; la multidifusión ahorra ancho de banda y puede cruzar subredes, lo que encaja en redes más grandes o complejas."
                }
              },
              {
                "@type": "Question",
                "name": "¿Filtra NetAssistant las respuestas de direcciones inesperadas?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "No. Se muestra cada respuesta, y los orígenes inesperados se resaltan en rojo claro con una información emergente."
                }
              },
              {
                "@type": "Question",
                "name": "¿Puedo enviar a varios dispositivos a la vez?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "La difusión llega a todos los dispositivos de la misma subred. Para envíos dirigidos, añade manualmente direcciones de cliente en modo servidor UDP."
                }
              }
            ]
          }
        ]
      }
---

# Descubrimiento de dispositivos por difusión UDP: guía de depuración en LAN

Al crear HMI, productos IoT o dispositivos embebidos, a menudo necesitas descubrir primero qué hay en la LAN. Los dispositivos pueden no tener pantalla, obtener su IP por DHCP y no admitir mDNS. El **descubrimiento por difusión UDP** es la solución habitual: envía un payload de descubrimiento a la dirección de difusión, y cada dispositivo responde con su IP, puerto y capacidades.

Enviar la difusión es fácil. Recibir todas las respuestas es lo difícil. Muchas herramientas de depuración filtran las respuestas por la dirección de destino, por lo que las respuestas de otros dispositivos desaparecen. NetAssistant las muestra todas y marca los orígenes inesperados.

> [Descargar NetAssistant](/es/download) · [Guía TCP/UDP](/es/guide/tcp-udp) · [Todas las funciones](/es/features)

![Respuestas de difusión UDP de múltiples dispositivos](../../assets/screenshots/en/screenshot_udp_broadcast.png)

## Cómo funciona el descubrimiento por difusión UDP

UDP no tiene conexión. Una difusión envía un datagrama a cada host de la misma subred. El descubrimiento suele tener tres pasos:

1. El host envía un payload de descubrimiento a la dirección de difusión y al puerto acordado
2. Los dispositivos responden con su IP, puerto, ID de dispositivo y capacidades
3. El host recopila las respuestas en una lista de dispositivos

Direcciones de difusión habituales:

| Dirección | Significado | Notas |
| ---- | ---- | ---- |
| `255.255.255.255` | Difusión limitada | Permanece dentro de la subred local; la más común |
| `192.168.1.255` | Difusión dirigida a la subred | Usa tu subred real, p. ej. `192.168.1.x/24` |
| `224.0.0.1` etc. | Dirección de multidifusión | No es difusión; los dispositivos deben unirse al grupo |

La difusión **no atraviesa routers** por defecto. Si los dispositivos están en otra subred, configura la difusión dirigida, usa multidifusión o recurre al sondeo unicast.

## Descubrimiento de dispositivos con NetAssistant

### 1. Crea un cliente UDP

Crea una conexión, elige UDP y el rol de cliente. Define la dirección remota como la dirección de difusión (por ejemplo `192.168.1.255`) y el puerto que usa el protocolo de descubrimiento del dispositivo.

### 2. Envía el payload de descubrimiento

Introduce el payload que espera el dispositivo, en modo texto o hexadecimal, y envíalo. Luego espera las respuestas.

### 3. Ve la respuesta de cada dispositivo

NetAssistant no filtra las respuestas por dirección de destino: cada respuesta de dispositivo aparece en la vista de recepción. Las respuestas de direcciones de origen inesperadas se resaltan en **rojo claro**, con una información emergente «respuesta de dirección inesperada» al pasar el cursor.

Así no pierdes las respuestas de otros dispositivos ni las confundes con la dirección de destino que introdujiste.

### 4. Copia las direcciones de los dispositivos

Haz doble clic en el origen de un mensaje para copiar `ip:port`, lo que facilita pegar los datos del dispositivo en una configuración o un ticket.

### 5. Añade clientes manualmente en modo servidor UDP

UDP no tiene conexión, así que un servidor UDP no puede detectar clientes automáticamente. En modo servidor, haz clic en `[+ Añadir cliente]`, introduce la IP y el puerto de destino, y envía a ese dispositivo de forma proactiva.

![Adición manual de un cliente UDP en modo servidor](../../assets/screenshots/en/screenshot_udp_add_client.png)

## Solución de problemas de respuestas ausentes

- **Dirección de difusión incorrecta**: confirma tu subred; `192.168.1.0/24` suele significar `192.168.1.255`
- **Puerto incorrecto**: el puerto de descubrimiento puede diferir del puerto de servicio; consulta la documentación del dispositivo
- **El dispositivo usa multidifusión**: una difusión no llegará a un receptor solo de multidifusión
- **Firewall**: permite el puerto UDP en el host
- **Subred distinta**: la difusión no atraviesa routers
- **Formato de payload incorrecto**: algunos dispositivos requieren un valor mágico, una longitud o un checksum
- **Interfaz incorrecta**: en hosts con varias NIC, asegúrate de que la difusión sale por la interfaz correcta

## Difusión frente a multidifusión

| Dimensión | Difusión UDP | Multidifusión UDP |
| ---- | ---- | ---- |
| Complejidad | Baja | Media; los dispositivos deben unirse a un grupo |
| Alcance | Una subred | Puede cruzar subredes con compatibilidad IGMP |
| Impacto en el ancho de banda | Cada host de la LAN la recibe | Solo la procesan los miembros del grupo |
| Escala | Redes pequeñas y simples | Muchos dispositivos o redes complejas |
| Uso típico | Descubrimiento en LAN, DHCP | Streaming, clústeres de dispositivos, descubrimiento de servicios |

Para una LAN pequeña y simple, la difusión es suficiente. Para muchos dispositivos o redes enrutadas, prefiere la multidifusión.

## Preguntas frecuentes

### ¿Qué dirección de difusión UDP debo usar?

Usa la dirección de difusión dirigida a la subred, como `192.168.1.255` para `192.168.1.0/24`, o `255.255.255.255`. La difusión no atraviesa routers por defecto.

### ¿Por qué no recibo respuestas tras enviar una difusión?

Comprueba la dirección y el puerto de difusión, si el dispositivo solo escucha en multidifusión, el firewall local, la subred y el formato del payload de descubrimiento. Confirma con una captura de paquetes que la difusión se envió.

### ¿Debo usar difusión o multidifusión?

La difusión es más simple pero se limita a una LAN; la multidifusión ahorra ancho de banda y puede cruzar subredes, lo que encaja en redes más grandes o complejas.

### ¿Filtra NetAssistant las respuestas de direcciones inesperadas?

No. Se muestra cada respuesta, y los orígenes inesperados se resaltan en rojo claro con una información emergente.

### ¿Puedo enviar a varios dispositivos a la vez?

La difusión llega a todos los dispositivos de la misma subred. Para envíos dirigidos, añade manualmente direcciones de cliente en modo servidor UDP.

## Páginas relacionadas

- [Guía de depuración TCP/UDP](/es/guide/tcp-udp)
- [Herramienta de depuración UDP](/es/udp-debug-tool)
- [Pruebas de carga TCP/UDP](/es/tcp-stress-test)
- [Comparación con la alternativa NetAssist](/es/compare/netassist)
- [Descargar NetAssistant](/es/download)
