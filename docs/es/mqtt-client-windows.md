---
title: "Cliente MQTT para Windows - Guía de instalación con winget"
description: "Instala el cliente MQTT de NetAssistant en Windows 10/11 con winget, el programa de instalación o un zip portable, con MQTT 3.1.1/5.0, TLS y unos 20 MB de memoria."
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
            "name": "¿Cómo instalo un cliente MQTT en Windows?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Ejecuta winget install SunJary.NetAssistant en una terminal y actualiza más adelante con winget upgrade; también puedes obtener el programa de instalación o un zip portable desde la página de descarga."
            }
          },
          {
            "@type": "Question",
            "name": "¿Qué versiones de Windows son compatibles?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Windows 10 1709 y posteriores, además de Windows 11, con compilaciones x64 y ARM64 disponibles."
            }
          },
          {
            "@type": "Question",
            "name": "¿Qué hago si winget no encuentra el paquete?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Actualiza App Installer y las fuentes de winget, y vuelve a intentarlo; si sigue faltando, usa el programa de instalación o el zip portable de la página de descarga."
            }
          },
          {
            "@type": "Question",
            "name": "¿Necesito abrir algún puerto del firewall?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "El cliente se conecta hacia fuera al broker, así que el tráfico saliente normalmente no necesita ninguna regla; si una red corporativa restringe los puertos salientes, permite el 1883 o el 8883."
            }
          },
          {
            "@type": "Question",
            "name": "¿Es la misma aplicación que el asistente de depuración de red para Windows?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Sí. NetAssistant ofrece cliente y servidor TCP/UDP, el cliente MQTT, decodificación de paquetes pegados y pruebas de carga TCP/UDP en una sola aplicación; las pruebas de carga no están disponibles para MQTT."
            }
          }
        ]
      }
---

# Cliente MQTT para Windows: instalar, conectar y depurar en campo

No faltan clientes MQTT en Windows, pero la mayoría son herramientas dedicadas de Electron: mantener varios cientos de MB de memoria residente solo para echar un vistazo a unos pocos mensajes rara vez compensa. NetAssistant es una herramienta de depuración de red nativa en Rust que reúne MQTT 3.1.1 / 5.0 y la depuración TCP/UDP en la misma aplicación, con un consumo de unos 20 MB de memoria — una buena opción para máquinas que permanecen mucho tiempo en un escritorio remoto o en hardware de campo de bajas prestaciones.

## Por qué elegirlo en Windows

- **Aplicación de escritorio nativa**: no es un envoltorio de Electron, así que arranca rápido y se mantiene ligera en memoria
- **Conjunto de protocolos completo**: cliente y servidor TCP/UDP más MQTT 3.1.1 / 5.0
- **Instalación flexible**: winget, programa de instalación o zip portable
- **Kit de depuración completo**: conmutadores por suscripción, QoS 0/1/2, retain, última voluntad, respuesta automática, búsqueda y exportación
- **TLS listo**: tres modos de verificación del certificado, con certificado de cliente y clave privada para TLS mutuo

## Requisitos del sistema

- Windows 10 1709 o posterior, o Windows 11
- x64 o ARM64
- Acceso de red saliente al broker en el puerto 1883 (mqtt), 8883 (mqtts), 8083 (ws) o 8084 (wss)

## Instalación

### Recomendado: winget

```powershell
winget install SunJary.NetAssistant
```

Para actualizar:

```powershell
winget upgrade SunJary.NetAssistant
```

### Programa de instalación o zip portable

Obtén el programa de instalación para Windows desde la [página de descarga](/es/download), o descarga el zip y ejecuta la aplicación directamente tras descomprimirlo. La versión portable es adecuada para máquinas sin derechos de administrador, o cuando necesitas llevar la herramienta en una unidad USB.

En el primer inicio SmartScreen puede avisar de un editor desconocido; una vez que confíes en el origen, elige «Más información → Ejecutar de todos modos». Si un dispositivo corporativo está restringido por política, sigue los requisitos de tu departamento de TI.

## Primera conexión MQTT

1. Abre NetAssistant, haz clic en `+ Nuevo` y elige **MQTT** como protocolo
2. Introduce la dirección del broker, el puerto (1883, 8883, 8083 o 8084), el ID de cliente, el usuario y la contraseña
3. Si necesitas cifrado, elige mqtts:// (8883) o wss:// (8084) y selecciona el modo de Verificación del certificado
4. Tras conectar, suscríbete a `test/#` o a un tema de negocio real en el panel izquierdo
5. En el área de envío, rellena tema, QoS, retain y payload, y publica

Consulta el [tutorial de depuración MQTT](/es/guide/mqtt) para el recorrido completo con capturas de pantalla.

## Escenarios adecuados para el trabajo de campo en Windows

- **Escritorio remoto / jump hosts**: bajo uso de memoria, así que dejarlo ejecutándose todo el día no ralentiza la máquina
- **Cambio entre entornos**: nombra las conexiones de pruebas, staging y producción, y ábrelas en pestañas paralelas
- **TCP/UDP y MQTT juntos**: diagnostica gateways, protocolos propietarios y MQTT en una sola herramienta
- **Instalación sin conexión**: la versión zip no depende de un instalador en línea, lo que encaja en máquinas de intranet
- **Configuración guardada**: las conexiones se almacenan automáticamente y se reconectan en el siguiente inicio

Si te interesa más la depuración TCP/UDP en Windows, consulta la [herramienta de depuración de red para Windows](/es/windows-network-debug-tool).

## Preguntas frecuentes

### ¿Cómo instalo un cliente MQTT en Windows?

Ejecuta `winget install SunJary.NetAssistant`, o descarga el programa de instalación / zip portable desde la página de descarga.

### ¿Qué versiones de Windows son compatibles?

Windows 10 1709 y posteriores más Windows 11, con compilaciones x64 y ARM64 disponibles.

### ¿Qué hago si winget no encuentra el paquete?

Actualiza App Installer y las fuentes de winget, y vuelve a intentarlo; si sigue faltando, usa el programa de instalación o el zip.

### ¿Necesito abrir algún puerto del firewall?

Conectarse al broker es tráfico saliente, así que normalmente no hay que permitir nada; si una red corporativa restringe los puertos salientes, permite el 1883 / 8883.

### ¿Es la misma aplicación que el asistente de depuración de red para Windows?

Sí. La depuración MQTT y TCP/UDP conviven en NetAssistant.

## Páginas relacionadas

- Funciones y parámetros: [cliente MQTT](/es/mqtt-client)
- Tutorial de conexión y suscripción: [tutorial de depuración MQTT](/es/guide/mqtt)
- Diagnóstico de fallos de conexión: [solución de problemas de MQTT](/es/mqtt-troubleshooting)
- Otras plataformas: [cliente para macOS](/es/mqtt-client-mac), [cliente para Linux](/es/mqtt-client-linux)
- Preguntas frecuentes: [Preguntas frecuentes sobre MQTT](/es/mqtt-faq)
- [Descargar para Windows](/es/download)
