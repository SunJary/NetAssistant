---
title: "Primeros pasos - Instalación y primer paquete"
description: "Instala NetAssistant en Windows (winget), Linux (AppImage) o macOS y ejecuta tu primera sesión TCP/UDP en tres pasos, con compilaciones x64 y ARM64."
---

# Primeros pasos

## Requisitos del sistema

- **Windows**: Windows 10 versión 1709 (Build 16299) o posterior, incluido Windows 11; Windows Server 2019 y posteriores son compatibles, Windows Server 2016 y anteriores no, en x64 o ARM64
- **Linux**: se requiere la biblioteca GTK3 (p. ej. Ubuntu 22.04 o posterior), en x86_64 o ARM64
- **macOS**: 10.15 o posterior

## Instalación

### Windows

**Recomendado: instalar con winget**

```bash
winget install SunJary.NetAssistant
```

Para actualizar más adelante, basta con ejecutar:

```bash
winget upgrade SunJary.NetAssistant
```

**Alternativa**: descarga la última versión desde la página de [GitHub Release](https://github.com/sunjary/netassistant/releases). En dispositivos ARM64 (Surface Pro X, portátiles Snapdragon, etc.) no están disponibles ni winget ni el instalador — descarga `netassistant-windows-aarch64.zip` en su lugar.

### Linux

1. Descarga el último paquete deb desde la página de [GitHub Release](https://github.com/sunjary/netassistant/releases) (recomendado para Debian/Ubuntu y derivados, Ubuntu 22.04 y posteriores)
2. Instálalo (las dependencias se resuelven automáticamente):

```bash
sudo apt install ./netassistant-linux-x86_64.deb
```

3. Inicia la aplicación desde el menú de aplicaciones o ejecuta `netassistant` en una terminal

En otras distribuciones, usa el AppImage (portable, el primer inicio requiere `sudo apt install libfuse2`) o descomprime el tar.gz y ejecuta el binario directamente.

En dispositivos ARM64 (Raspberry Pi 5, servidores ARM, etc.) sustituye `x86_64` por `aarch64` en el nombre de archivo anterior.

### macOS

1. Descarga el último archivo de macOS desde la página de [GitHub Release](https://github.com/sunjary/netassistant/releases)
2. Descomprime el archivo y arrastra NetAssistant a la carpeta Aplicaciones
3. Haz clic derecho en la aplicación y elige «Abrir» para ejecutarla (necesario en el primer inicio)

Consulta la [página de descarga](/es/download) para más detalles.

## Tu primera sesión de depuración: tres pasos

1. **Crear una conexión**: haz clic en el botón `[+ Nuevo]` del panel izquierdo, elige el tipo de conexión (cliente/servidor) y el protocolo (TCP/UDP), y rellena la dirección y el puerto. Tras crearla, puedes configurar el tipo de decodificador TCP en la página de detalle de la conexión.
2. **Iniciar la conexión**: para una conexión cliente, haz clic en `[Conectar]`; para una conexión servidor, haz clic en `[Iniciar]`.
3. **Enviar un mensaje**: elige el modo de envío (texto o hexadecimal) encima del cuadro de entrada de la parte inferior, escribe tu contenido y haz clic en `[Enviar]` o pulsa Enter.

![Captura de pantalla de nueva conexión](../../../assets/screenshots/en/screenshot_new_client.png)

Siguientes pasos:

- ¿Te topas con problemas de paquetes pegados al depurar TCP? → Lee [Depuración TCP/UDP](/es/guide/tcp-udp), o la guía más detallada sobre [paquetes pegados en TCP](/es/tcp-sticky-packet)
- ¿Necesitas simular respuestas del interlocutor, enviar periódicamente o ejecutar pruebas de carga? → Lee [Pruebas de carga](/es/guide/stress)
