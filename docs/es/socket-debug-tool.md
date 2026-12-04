---
title: "Herramienta de depuración de sockets - Pruebas de puertos TCP/UDP"
description: "Crea sockets cliente y servidor TCP/UDP, vincula direcciones locales, escucha en puertos e intercambia bytes sin procesar con IPv4/IPv6 y compatibilidad hexadecimal. Gratuita y multiplataforma."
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
            "description": "Una herramienta de depuración de sockets para endpoints cliente y servidor TCP/UDP, vinculación de direcciones locales, escucha de puertos, IPv4/IPv6 y payloads hexadecimales.",
            "url": "https://netassistant.trydo.top/es/socket-debug-tool",
            "downloadUrl": "https://github.com/SunJary/NetAssistant/releases",
            "license": "https://www.apache.org/licenses/LICENSE-2.0",
            "offers": { "@type": "Offer", "price": "0", "priceCurrency": "USD" }
          },
          {
            "@type": "FAQPage",
            "mainEntity": [
              {
                "@type": "Question",
                "name": "¿Para qué sirve una herramienta de depuración de sockets?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Para trabajar directamente con endpoints TCP/UDP: conectar, escuchar, intercambiar bytes sin procesar e inspeccionar el estado de la conexión."
                }
              },
              {
                "@type": "Question",
                "name": "¿Puede depurar puertos serie o sockets de dominio Unix?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "No. Solo se admiten conexiones de red TCP/UDP/MQTT."
                }
              },
              {
                "@type": "Question",
                "name": "¿Qué hago si falla la escucha en un puerto?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Comprueba la propiedad del puerto, los privilegios, la dirección vinculada y las reglas de firewall; un puerto alto descarta rápidamente los problemas de permisos."
                }
              },
              {
                "@type": "Question",
                "name": "¿Puede comprobar si un puerto es accesible?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Sí. Una conexión TCP correcta significa que el puerto es accesible; el rechazo suele indicar que no hay receptor, y el tiempo de espera agotado sugiere un problema de firewall o de ruta."
                }
              }
            ]
          }
        ]
      }
---

# Herramienta de depuración de sockets: del puerto a los bytes sin procesar

Depurar sockets significa trabajar directamente con endpoints TCP/UDP: conectarte a un puerto o escuchar en uno tú mismo, y luego comprobar si la conexión se establece y si los bytes fluyen. NetAssistant ofrece exactamente eso: cliente y servidor TCP/UDP, vinculación de direcciones locales, IPv4/IPv6 y payloads hexadecimales.

> [Descargar NetAssistant](/es/download) · [Guía de depuración TCP/UDP](/es/guide/tcp-udp) · [Todas las funciones](/es/features)

![Servidor TCP escuchando a varios clientes](../../assets/screenshots/en/screenshot_server.png)

## Para quién es

- **Comprobaciones de accesibilidad**: confirmar que un servicio está escuchando y que un firewall lo permite
- **Simulación de cliente/servidor**: validar la ruta antes de que existan dispositivos o servicios reales
- **Hosts con varias NIC**: vincular una dirección local y verificar la IP de origen utilizada
- **Integración de protocolos**: intercambiar bytes sin procesar sin ruido de frameworks

## Qué cubre la herramienta

| Capacidad | Descripción |
| ---- | ---- |
| Cliente TCP | Conectar a `ip:port` y verificar el handshake y el tráfico |
| Servidor TCP | Escuchar en un puerto local y gestionar varias conexiones |
| Cliente UDP | Enviar datagramas a un destino sin conectar |
| Servidor UDP | Escuchar localmente y mostrar la dirección de origen de cada datagrama |
| Vinculación local | Elegir la dirección de origen o de escucha para hosts con varias NIC |
| IPv4 / IPv6 | Se admiten ambas familias de direcciones |

## Flujos de solución de problemas habituales

### El puerto no conecta

1. Conecta con un cliente TCP al `ip:port` de destino
2. Conexión rechazada: el host es accesible pero nada está escuchando
3. Tiempo de espera agotado: más probablemente un descarte de firewall, un problema de enrutamiento o una dirección incorrecta
4. Inicia un servidor TCP local en el mismo puerto para descartar la propia herramienta

### Falla la escucha

- Otro proceso ya posee el puerto; prueba con un puerto alto
- Los puertos por debajo de 1024 requieren privilegios elevados en algunos sistemas
- La dirección vinculada no pertenece a ninguna interfaz local
- El software de seguridad bloquea la operación de escucha

### Los datos llegan pero son ilegibles

Cambia al modo hexadecimal para inspeccionar los bytes sin procesar. Para las transmisiones entrantes, recuerda que TCP es un flujo de bytes y puede necesitar [decodificadores de tramas](/es/tcp-sticky-packet).

![Creación de una conexión de socket](../../assets/screenshots/en/screenshot_new_client.png)

## No es una herramienta de puertos serie

Una herramienta de depuración de sockets trabaja con endpoints de red; un asistente de puerto serie trabaja con puertos COM, velocidades en baudios y tramas serie. Resuelven problemas en capas distintas. NetAssistant **no** depura puertos serie ni sockets de dominio Unix. Para RS-232/RS-485, comandos AT por puerto serie o sockets locales entre procesos, usa una herramienta de puerto serie o las utilidades del sistema operativo.

## Inicio rápido

1. Crea una conexión y elige TCP o UDP, cliente o servidor
2. Introduce la dirección y el puerto de destino, o el puerto de escucha
3. En hosts con varias NIC, vincula opcionalmente una dirección local
4. Tras conectar o escuchar, escribe un payload y elige texto o hexadecimal
5. Observa los mensajes y el estado de la conexión, y exporta el registro si es necesario

## Preguntas frecuentes

### ¿Para qué sirve una herramienta de depuración de sockets?

Para trabajar directamente con endpoints TCP/UDP: conectar, escuchar, intercambiar bytes sin procesar e inspeccionar el estado de la conexión.

### ¿Puede depurar puertos serie o sockets de dominio Unix?

No. Solo se admiten conexiones de red TCP/UDP/MQTT.

### ¿Qué hago si falla la escucha en un puerto?

Comprueba la propiedad del puerto, los privilegios, la dirección vinculada y las reglas de firewall; un puerto alto descarta rápidamente los problemas de permisos.

### ¿Puede comprobar si un puerto es accesible?

Sí. Una conexión TCP correcta significa que el puerto es accesible; el rechazo suele indicar que no hay receptor, y el tiempo de espera agotado sugiere un problema de firewall o de ruta.

## Páginas relacionadas

- [Herramienta de depuración TCP](/es/tcp-debug-tool)
- [Herramienta de depuración UDP](/es/udp-debug-tool)
- [Paquetes pegados en TCP](/es/tcp-sticky-packet)
- [Herramienta de depuración de red para Windows](/es/windows-network-debug-tool)
- [Todas las funciones](/es/features)
- [Descargar NetAssistant](/es/download)
