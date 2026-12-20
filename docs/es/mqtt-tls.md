---
title: "Configuración de MQTT TLS: verificación, certificados autofirmados y mTLS"
description: "Ajustes de MQTT TLS en NetAssistant: raíces del sistema, CA personalizada o verificación omitida, certificados autofirmados, TLS mutuo y ALPN, además de soluciones a errores de handshake TLS."
head:
  - - script
    - type: application/ld+json
    - |
      {
        "@context": "https://schema.org",
        "@type": "FAQPage",
        "mainEntity": [
          {
            "@type": "Question",
            "name": "¿Qué puerto usa MQTT TLS?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "TLS suele usar 8883 (mqtts) y 8084 (wss), mientras que MQTT sin cifrar usa 1883 (mqtt) y 8083 (ws). El tipo de conexión y el puerto deben coincidir, o la conexión falla durante el handshake."
            }
          },
          {
            "@type": "Question",
            "name": "¿Los certificados autofirmados siempre requieren omitir la verificación?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "No. Usar el PEM de la CA privada en CA personalizada es más seguro; omite la verificación solo para depuración temporal cuando no haya un archivo de CA disponible."
            }
          },
          {
            "@type": "Question",
            "name": "¿Es seguro omitir la verificación del certificado?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "El tráfico sigue cifrado, pero la identidad del broker no se verifica, por lo que existe riesgo de ataque de intermediario. Solo es adecuado para entornos locales o de prueba."
            }
          },
          {
            "@type": "Question",
            "name": "¿NetAssistant admite TLS mutuo?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Sí. Proporciona un certificado de cliente y una clave privada emparejados (PEM); el lado del broker debe activar el ajuste correspondiente."
            }
          },
          {
            "@type": "Question",
            "name": "¿Se guarda el contenido del certificado en la configuración?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "No. La configuración solo guarda rutas de archivo, no el contenido PEM, y la clave privada nunca se escribe en el archivo de configuración."
            }
          }
        ]
      }
---

# MQTT TLS: verificación del certificado, certificados autofirmados y TLS mutuo

Las redes públicas, las plataformas IoT en la nube y la mayoría de los brokers de producción exigen conexiones cifradas. El cliente MQTT de NetAssistant usa los mismos ajustes TLS en 3.1.1 y 5.0: define el puerto, elige un modo de verificación y añade un certificado de cliente cuando sea necesario. Los certificados caducados, los nombres de host que no coinciden y las cadenas no confiables se muestran como errores de handshake legibles.

![Ajustes TLS de MQTT: modos de verificación del certificado y certificado de cliente](../../assets/screenshots/en/screenshot_mqtt_advanced.png)

## Cuándo necesitas TLS

- El broker escucha en 8883 (`mqtts`) o 8084 (`wss`), o la plataforma en la nube exige TLS explícitamente
- El tráfico atraviesa internet, una red corporativa externa o un Wi-Fi no confiable
- La plataforma requiere TLS mutuo, por lo que el cliente debe presentar un certificado
- La depuración local puede usar texto sin cifrar en 1883; cuando funcione, cambia el tipo de conexión a `mqtts://` o `wss://` y vuelve a probar antes de pasar a producción

> MQTT over WebSocket también es compatible: `wss://` usa los mismos tres modos de verificación y TLS mutuo que `mqtts://`, y la ruta WebSocket es `/mqtt` por defecto. Sigue sin ofrecerse un cliente independiente de protocolo WebSocket.

## Tres modos de verificación del certificado

| Modo | Cuándo usarlo | Comportamiento |
| ---- | ---- | ---- |
| Raíces del sistema (por defecto) | El certificado del broker lo emite una CA pública | Se verifica con la cadena de confianza del sistema operativo |
| CA personalizada | CA privada, cadena de certificados privada, CA interna corporativa | Lee el archivo PEM indicado para verificar la cadena |
| Verificación omitida | Depuración temporal, certificado autofirmado sin archivo de CA | Sin comprobación de identidad; el tráfico sigue cifrado |

La CA personalizada es más segura que la verificación omitida: mantiene el cifrado y además confirma que te has conectado al broker correcto. Tras seleccionarla, haz clic en «Elegir archivo» para rellenar la ruta del PEM.

## Pasos de configuración

1. Define el puerto TLS del broker, normalmente `8883` para `mqtts` o `8084` para `wss`.
2. Cambia el **tipo de conexión** a **mqtts://** o **wss://**.
3. Elige un modo de verificación para el origen del certificado; para una CA privada, indica su archivo PEM.
4. Si el broker requiere TLS mutuo, rellena el certificado de cliente y la clave privada (PEM, en pareja).
5. Si el broker requiere ALPN, introduce los nombres de protocolo separados por comas, por ejemplo `mqtt`; déjalo vacío para omitirlos.
6. Haz clic en conectar; si el handshake falla, revisa el puerto, la cadena de certificados y el nombre de host como se indica.

Las rutas de los certificados se guardan con la configuración de la conexión, pero el contenido PEM y la clave privada no se escriben en ella.

## Probar con un certificado autofirmado

Para verificar TLS en local, genera un certificado con un SAN para evitar un desajuste de nombre de host:

```bash
openssl req -x509 -newkey rsa:2048 -nodes -days 365 \
  -keyout server.key -out server.crt \
  -subj "/CN=broker.local" \
  -addext "subjectAltName=DNS:broker.local,IP:127.0.0.1"
```

Una configuración TLS mínima para Mosquitto:

```ini
listener 8883
cafile ca.crt
certfile server.crt
keyfile server.key
```

Conecta el cliente a `broker.local:8883` (o `127.0.0.1:8883`), elige CA personalizada y apunta al archivo de CA. Si usas un único certificado autofirmado, también puedes apuntar directamente a `server.crt` como archivo de CA. Usa «Verificación omitida» solo cuando no puedas obtener ningún archivo de certificado.

## TLS mutuo (mTLS)

Después de que el broker active `require_certificate true`, el cliente debe presentar un certificado firmado por una CA de confianza:

1. Prepara el certificado de cliente, la clave privada y la CA que lo emitió.
2. En los ajustes de conexión, rellena las rutas del certificado de cliente y de la clave privada; deben proporcionarse como pareja.
3. Se admiten claves privadas en formato PKCS#8, PKCS#1 y SEC1; las claves cifradas deben descifrarse antes o entregarse en una versión sin cifrar.
4. Elige el modo de verificación de la CA según el origen del certificado del broker; los certificados del cliente y del broker pueden venir de la misma CA.

## ALPN

Algunos brokers o pasarelas requieren negociación ALPN de TLS. Introduce los nombres de protocolo en el campo ALPN, separados por comas; si no estás seguro, déjalo vacío para que el cliente no envíe ALPN y la negociación no pueda fallar.

## Errores de handshake habituales

| Mensaje | Causa | Solución |
| ---- | ---- | ---- |
| certificate verify failed / unknown CA | La cadena de certificados no es de confianza | Cambia a CA personalizada y apunta al archivo de CA correcto |
| hostname mismatch | La dirección de conexión no está en el SAN del certificado | Conéctate con el dominio del certificado o vuelve a emitir el certificado |
| certificate expired | El certificado ha caducado | Renuévalo; omite la verificación temporalmente mientras depuras |
| Broker requires a client certificate | El TLS mutuo está activado | Añade el certificado de cliente y la clave privada |
| handshake failure | El tipo de conexión y el puerto no coinciden, la ruta WebSocket es incorrecta o ALPN difiere | Usa mqtts:// (8883) o wss:// (8084) para TLS, y mqtt:// (1883) o ws:// (8083) para texto sin cifrar; ajusta la ruta WebSocket; configura ALPN como requiera el broker |

Para más problemas de conexión y suscripción, consulta la [solución de problemas de MQTT](/es/mqtt-troubleshooting).

## Recomendaciones de seguridad

- No uses «Verificación omitida» en producción
- Guarda las claves privadas por separado con permisos de archivo restringidos y nunca las subas a un repositorio
- Rota los certificados antes de que caduquen; el cliente solo necesita las rutas actualizadas
- Prefiere certificados con un SAN en lugar de depender del Common Name
- Con TLS mutuo, emite un certificado de cliente distinto para cada dispositivo o desarrollador

## Preguntas frecuentes

### ¿Qué puerto usa MQTT TLS?

TLS suele usar 8883 (mqtts) y 8084 (wss), mientras que MQTT sin cifrar usa 1883 (mqtt) y 8083 (ws). El tipo de conexión y el puerto deben coincidir, o la conexión falla durante el handshake.

### ¿Los certificados autofirmados siempre requieren omitir la verificación?

No. Usar el PEM de la CA privada en CA personalizada es más seguro; omite la verificación solo para depuración temporal cuando no haya un archivo de CA disponible.

### ¿Es seguro omitir la verificación del certificado?

El tráfico sigue cifrado, pero la identidad del broker no se verifica, por lo que existe riesgo de ataque de intermediario. Solo es adecuado para entornos locales o de prueba.

### ¿NetAssistant admite TLS mutuo?

Sí. Proporciona un certificado de cliente y una clave privada emparejados (PEM); el lado del broker debe activar el ajuste correspondiente.

### ¿Se guarda el contenido del certificado en la configuración?

No. La configuración solo guarda rutas de archivo, no el contenido PEM, y la clave privada nunca se escribe en el archivo de configuración.

## Páginas relacionadas

- Ajustes TLS y referencia de la interfaz: [cliente MQTT](/es/mqtt-client)
- Solución de fallos de handshake: [solución de problemas de MQTT](/es/mqtt-troubleshooting)
- De la conexión al primer mensaje: [tutorial de MQTT](/es/guide/mqtt)
- [Descargar NetAssistant](/es/download)
