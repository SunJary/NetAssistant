---
title: "Cliente MQTT para Linux - Instalación con deb y AppImage"
description: "Instala el cliente MQTT de NetAssistant para Linux con un paquete deb, AppImage o tar.gz en Ubuntu 22.04+ x86_64 o ARM64, con notas sobre Vulkan y TLS."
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
            "name": "¿Cómo instalo un cliente MQTT en Linux?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "En Debian/Ubuntu, descarga el paquete deb e instálalo con sudo apt install ./netassistant-linux-x86_64.deb; en otras distribuciones usa el AppImage o el tar.gz, añade permiso de ejecución y ejecútalo."
            }
          },
          {
            "@type": "Question",
            "name": "¿Qué hago si el inicio informa de un error de Vulkan?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "NetAssistant necesita una GPU y un controlador compatibles con Vulkan. En Ubuntu puedes instalar mesa-vulkan-drivers, y en una máquina virtual o un entorno remoto asegúrate de que la aceleración 3D está habilitada; un entorno sin Vulkan no puede iniciar la interfaz gráfica."
            }
          },
          {
            "@type": "Question",
            "name": "¿Admite dispositivos ARM64 como Raspberry Pi?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Sí, se ofrecen compilaciones linux-aarch64 deb, AppImage y tar.gz. Son artefactos de compilación automática que no se han probado por completo en hardware real, así que verifícalos en el dispositivo de destino antes de usarlos en producción."
            }
          },
          {
            "@type": "Question",
            "name": "¿Qué hago si el AppImage no se ejecuta?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Primero ejecuta chmod +x para añadir permiso de ejecución; si sigue fallando, comprueba si falta FUSE, o cambia a la compilación tar.gz y ejecuta el binario extraído."
            }
          },
          {
            "@type": "Question",
            "name": "¿La versión para Linux admite MQTT over WebSocket?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Sí. Como las demás plataformas, la versión para Linux admite MQTT over WebSocket con ws:// (8083) y wss:// (8084) junto a mqtt:// (1883) y mqtts:// (8883); ws/wss usan una Ruta WebSocket que por defecto es /mqtt."
            }
          }
        ]
      }
---

# Cliente MQTT para Linux: instalar, conectar y depurar

Una herramienta de depuración MQTT en Linux suele ser o bien una utilidad de línea de comandos, o bien un cliente gráfico basado en Electron. NetAssistant es una aplicación nativa desarrollada con Rust y GPUI, se distribuye como deb, AppImage o tar.gz, y mantiene la depuración MQTT 3.1.1 / 5.0 y TCP/UDP en la misma ventana.

## Por qué elegirlo en Linux

- **Aplicación nativa**: no es un envoltorio de Electron, así que arranca rápido y usa unos 20 MB de memoria
- **Todos los formatos de instalación**: el deb resuelve las dependencias automáticamente, el AppImage no necesita instalación y el tar.gz encaja en entornos mínimos
- **x86_64 y ARM64**: cubre servidores habituales, máquinas de desarrollo y Raspberry Pi 5
- **Conjunto de protocolos completo**: cliente y servidor TCP/UDP más MQTT 3.1.1 / 5.0
- **TLS completo**: raíces del sistema, CA personalizada y verificación omitida, con compatibilidad con TLS mutuo

## Requisitos del sistema

| Elemento | Requisito |
| ---- | ---- |
| Distribución | Ubuntu 22.04 y posteriores más derivados; otras distribuciones deberían usar el AppImage |
| Arquitectura | x86_64 o ARM64 (aarch64) |
| Gráficos | GPU y controlador compatibles con Vulkan |
| Red | Acceso al broker en el puerto 1883 (mqtt), 8883 (mqtts), 8083 (ws) o 8084 (wss) |

NetAssistant necesita Vulkan para renderizar su interfaz. En Ubuntu puedes instalar `mesa-vulkan-drivers`; en una máquina virtual, WSL o un entorno de escritorio remoto, asegúrate de que la aceleración 3D está habilitada, de lo contrario la interfaz gráfica no puede iniciarse.

## Instalación

### Recomendado: paquete deb

```bash
sudo apt install ./netassistant-linux-x86_64.deb
```

Tras instalarlo, inícialo desde el menú de aplicaciones o ejecuta `netassistant` en una terminal. El deb resuelve las dependencias automáticamente.

### AppImage (sin instalación)

```bash
chmod +x netassistant-linux-x86_64.AppImage
./netassistant-linux-x86_64.AppImage
```

Adecuado para distribuciones que no son Debian, como Fedora y Arch. Si el sistema no tiene FUSE, usa el tar.gz en su lugar.

### tar.gz (entornos mínimos)

```bash
tar -xzf netassistant-linux-x86_64.tar.gz
chmod +x netassistant
./netassistant
```

### ARM64

En una Raspberry Pi 5, un servidor ARM o hardware similar, descarga el deb, AppImage o tar.gz `linux-aarch64`; su uso es igual. Las compilaciones ARM64 son artefactos automáticos que no se han probado por completo en hardware real, así que verifícalas primero en el dispositivo de destino.

## Primera conexión MQTT

1. Abre NetAssistant, haz clic en `+ Nuevo` y elige **MQTT** como protocolo
2. Elige el Transporte (`mqtt://`, `mqtts://`, `ws://` o `wss://`) e introduce la dirección del broker, el puerto, el ID de cliente, el usuario y la contraseña
3. Si necesitas cifrado, elige mqtts:// (8883) o wss:// (8084) y elige el modo de Verificación del certificado según el origen del certificado
4. Tras conectar, suscríbete a `test/#` o a un tema de negocio real
5. En el área de envío, rellena tema, QoS, retain y payload, y publica

Consulta el [tutorial de depuración MQTT](/es/guide/mqtt) para el recorrido completo.

## Configurar TLS en Linux

- Los certificados y las claves privadas son rutas de archivos PEM; se admiten PKCS#8, PKCS#1 y SEC1
- Para una CA privada, elige «CA personalizada» y apunta al PEM de la CA; las CA públicas usan las raíces del sistema por defecto
- El TLS mutuo necesita el certificado de cliente y la clave privada rellenados como pareja; solo se guardan las rutas
- Para pruebas locales con certificados autofirmados puedes omitir la verificación temporalmente; no lo uses en producción

Para fallos de handshake, consulta [Solución de problemas de MQTT](/es/mqtt-troubleshooting#fallos-de-handshake-tls).

## Escenarios adecuados para Linux

- Ejecuta EMQX / Mosquitto en Docker en una máquina de desarrollo y conéctate directamente a `127.0.0.1`
- Diagnostica el reporte de dispositivos en el escritorio de un servidor sin ralentizar el sistema
- Conecta un dispositivo serie a una Raspberry Pi y captura MQTT y TCP/UDP en la misma máquina
- Ejecuta el AppImage desde una unidad USB o un directorio compartido sin instalar nada

Si te interesa más la depuración TCP/UDP en Linux, consulta la [herramienta de depuración de red para Linux](/es/linux-network-debug-tool).

## Preguntas frecuentes

### ¿Cómo instalo un cliente MQTT en Linux?

Usa el paquete deb en Ubuntu/Debian; en otras distribuciones usa el AppImage o el tar.gz, añade permiso de ejecución y ejecútalo.

### ¿Qué hago si el inicio informa de un error de Vulkan?

Instala `mesa-vulkan-drivers` y asegúrate de que la aceleración 3D está habilitada en una máquina virtual o un entorno remoto; sin Vulkan la interfaz gráfica no puede iniciarse.

### ¿Admite dispositivos ARM64 como Raspberry Pi?

Sí, se ofrecen compilaciones aarch64 deb, AppImage y tar.gz, pero son artefactos automáticos, así que verifícalas primero.

### ¿Qué hago si el AppImage no se ejecuta?

Ejecuta `chmod +x` primero y comprueba FUSE; si sigue fallando, cambia al tar.gz.

### ¿La versión para Linux admite MQTT over WebSocket?

Sí. Como las demás plataformas, la versión para Linux admite MQTT over WebSocket con ws:// (8083) y wss:// (8084) junto a mqtt:// (1883) y mqtts:// (8883); ws/wss usan una Ruta WebSocket que por defecto es /mqtt.

## Páginas relacionadas

- Funciones y parámetros: [cliente MQTT](/es/mqtt-client)
- Tutorial de conexión y suscripción: [tutorial de depuración MQTT](/es/guide/mqtt)
- Diagnóstico de fallos de conexión: [solución de problemas de MQTT](/es/mqtt-troubleshooting)
- Otras plataformas: [cliente para Windows](/es/mqtt-client-windows), [cliente para macOS](/es/mqtt-client-mac)
- [Descargar para Linux](/es/download)
