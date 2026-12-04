---
title: "Cliente MQTT para Mac - Instalación en Apple Silicon"
description: "Instala el cliente MQTT de NetAssistant en Mac: un DMG universal o zip que funciona de forma nativa en Apple Silicon e Intel, con MQTT 3.1.1/5.0, TLS y autenticación mutua."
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
            "name": "¿Cómo instalo un cliente MQTT en macOS?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Obtén netassistant-macos-universal.dmg desde la página de descarga, ábrelo y arrastra NetAssistant a la carpeta Aplicaciones; también puedes descargar el zip y ejecutarlo tras descomprimirlo."
            }
          },
          {
            "@type": "Question",
            "name": "¿Es compatible con Apple Silicon?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Sí. La compilación universal funciona de forma nativa en M1/M2/M3 y otros Macs Apple Silicon, así como en Macs Intel, sin necesidad de Rosetta."
            }
          },
          {
            "@type": "Question",
            "name": "¿Qué hago si macOS dice que no se puede verificar al desarrollador?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Es el aviso normal de una aplicación no notarizada, no un archivo dañado. Haz clic derecho en NetAssistant y elige Abrir, o selecciona Abrir de todos modos en Ajustes del Sistema → Privacidad y seguridad."
            }
          },
          {
            "@type": "Question",
            "name": "¿Puedo instalarlo con Homebrew?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Hoy se ofrece un DMG universal y un zip; aún no hay Homebrew Cask. Una vez instalado, inícialo y actualízalo como de costumbre."
            }
          },
          {
            "@type": "Question",
            "name": "¿La versión para Mac admite MQTT TLS?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Sí. La Verificación del certificado puede usar raíces del sistema, una CA personalizada o omitirse, y un certificado de cliente y una clave privada (PEM) habilitan el TLS mutuo."
            }
          }
        ]
      }
---

# Cliente MQTT para Mac: instalación en Apple Silicon y depuración

Las herramientas nativas de macOS que manejan a la vez la depuración TCP/UDP y MQTT son escasas: los asistentes clásicos de depuración serie y de red no tienen versión para Mac, y la mayoría de los clientes MQTT son aplicaciones de Electron. NetAssistant está desarrollada con Rust + GPUI e incluye un instalador universal, así que tanto Apple Silicon como Intel funcionan de forma nativa, con un consumo de unos 20 MB de memoria.

## Por qué elegirlo en Mac

- **Nativo, no un envoltorio**: arranque rápido, poca memoria y sin ruido de ventilador cuando se deja ejecutando
- **Compilación universal**: un solo DMG cubre M1/M2/M3 e Intel, sin Rosetta
- **Conjunto de protocolos completo**: cliente y servidor TCP/UDP más MQTT 3.1.1 / 5.0
- **TLS completo**: raíces del sistema, CA personalizada o verificación omitida, con compatibilidad con mTLS
- **Depuración cómoda**: conmutadores por suscripción, QoS 0/1/2, retain, última voluntad, respuesta automática, búsqueda y exportación

## Requisitos del sistema

- macOS 10.15 o posterior
- Apple Silicon o Intel
- Acceso al broker en el puerto 1883 (mqtt), 8883 (mqtts), 8083 (ws) o 8084 (wss)

## Instalación

### Recomendado: DMG universal

1. Obtén `netassistant-macos-universal.dmg` desde la [página de descarga](/es/download)
2. Abre el DMG y arrastra NetAssistant a la carpeta Aplicaciones
3. Si en el primer inicio indica que no se puede verificar al desarrollador, haz clic derecho en NetAssistant → Abrir, o selecciona «Abrir de todos modos» en «Ajustes del Sistema → Privacidad y seguridad»

Es normal en una aplicación que no está notarizada, y no necesitas desactivar Gatekeeper.

### Alternativa: zip

Descarga `netassistant-macos-universal.zip`, descomprímelo y ejecuta la aplicación directamente; se conserva el permiso de ejecución.

## Primera conexión MQTT

1. Abre NetAssistant, haz clic en `+ Nuevo` y elige **MQTT** como protocolo
2. Introduce la dirección del broker, el puerto, el ID de cliente, el usuario y la contraseña
3. Si necesitas cifrado, elige mqtts:// (8883) o wss:// (8084) y escoge el modo de Verificación del certificado que corresponda al origen del certificado
4. Tras conectar, suscríbete a `test/#` o a un tema de negocio
5. En el área de envío, rellena tema, QoS, retain y payload, y publica

Consulta el [tutorial de depuración MQTT](/es/guide/mqtt) para el recorrido completo.

## Configurar TLS en macOS

- Los certificados y las claves privadas usan rutas de archivos PEM, con compatibilidad para PKCS#8, PKCS#1 y SEC1
- Para una CA privada, elige «CA personalizada» y apunta al archivo PEM de la CA; para una CA pública, mantén las raíces del sistema por defecto
- El TLS mutuo requiere rellenar el certificado de cliente y la clave privada como pareja; la configuración solo guarda las rutas, nunca el contenido de la clave
- Omitir la verificación es útil para pruebas locales con certificados autofirmados, pero no lo hagas en producción

Para fallos de handshake, consulta [Solución de problemas de MQTT](/es/mqtt-troubleshooting#fallos-de-handshake-tls).

## Escenarios adecuados para desarrolladores en Mac

- Ejecuta EMQX / Mosquitto en Docker local y conéctate a `127.0.0.1` directamente desde el Mac
- Mantén abiertas a la vez las conexiones de pruebas, staging y producción y cambia entre pestañas
- Depura junto a protocolos TCP/UDP propietarios sin copiar datos entre dos aplicaciones
- Depura desde un portátil de viaje o en campo, donde la poca memoria mantiene ágiles las demás herramientas

Si te interesa más la depuración TCP/UDP en macOS, consulta la [herramienta de depuración de red para Mac](/es/mac-network-debug-tool).

## Preguntas frecuentes

### ¿Cómo instalo un cliente MQTT en macOS?

Descarga el DMG universal y arrástralo a la carpeta Aplicaciones, o usa el zip y ejecútalo tras descomprimirlo.

### ¿Es compatible con Apple Silicon?

Sí, la compilación universal funciona de forma nativa tanto en Apple Silicon como en Intel, sin Rosetta.

### ¿Qué hago si macOS dice que no se puede verificar al desarrollador?

Haz clic derecho para abrirlo, o selecciona «Abrir de todos modos» en Privacidad y seguridad; es el aviso normal de una aplicación no notarizada.

### ¿Puedo instalarlo con Homebrew?

Hoy hay un DMG y un zip disponibles; aún no hay Homebrew Cask.

### ¿La versión para Mac admite MQTT TLS?

Sí, con tres modos de verificación del certificado y TLS mutuo.

## Páginas relacionadas

- Funciones y parámetros: [cliente MQTT](/es/mqtt-client)
- Tutorial de conexión y suscripción: [tutorial de depuración MQTT](/es/guide/mqtt)
- Diagnóstico de fallos de conexión: [solución de problemas de MQTT](/es/mqtt-troubleshooting)
- Otras plataformas: [cliente para Windows](/es/mqtt-client-windows), [cliente para Linux](/es/mqtt-client-linux)
- Preguntas frecuentes: [Preguntas frecuentes sobre MQTT](/es/mqtt-faq)
- [Descargar para macOS](/es/download)
