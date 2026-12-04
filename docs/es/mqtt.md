---
title: "Guía de depuración MQTT: tutorial, TLS, 5.0 y solución de problemas"
description: "Guía de depuración MQTT de NetAssistant: conéctate a un broker, suscríbete y publica, configura TLS, prueba sesiones MQTT 5.0 y QoS/retain/última voluntad, y resuelve fallos."
---

# Guía de depuración MQTT: de la conexión a la solución de problemas

Esta página organiza el contenido MQTT por tareas. Si empiezas desde cero, comienza por el inicio rápido; si ya puedes conectarte pero los mensajes o los certificados te dan problemas, ve directamente a la solución de problemas y a TLS; si estás eligiendo herramienta, consulta la comparativa.

## Inicio rápido

1. [Descarga e instala NetAssistant](/es/download), disponible para Windows, macOS y Linux
2. Sigue el [tutorial de MQTT](/es/guide/mqtt) para crear una conexión, suscribirte y publicar tu primer mensaje
3. Si no puedes conectarte o no recibes mensajes, revisa la [solución de problemas de MQTT](/es/mqtt-troubleshooting)
4. Para conexiones cifradas, elige un modo de verificación del certificado en la [configuración TLS de MQTT](/es/mqtt-tls)

## Encuentra una página según tu tarea

| Qué quieres hacer | Ir a |
| ---- | ---- |
| Entender qué admite el cliente | [Cliente MQTT](/es/mqtt-client) |
| Conectarte a un broker, suscribirte y publicar por primera vez | [Tutorial de MQTT](/es/guide/mqtt) |
| Configurar TLS, certificados autofirmados y autenticación mutua | [MQTT TLS](/es/mqtt-tls) |
| Usar caducidad de sesión, receive maximum y códigos de motivo | [MQTT 5.0](/es/mqtt-5) |
| Verificar QoS, retain, última voluntad y comodines | [Escenarios de prueba de MQTT](/es/mqtt-testing) |
| Conexión rechazada, suscripción fallida, ningún mensaje recibido | [Solución de problemas de MQTT](/es/mqtt-troubleshooting) |
| Instalar en Windows / macOS / Linux | [Windows](/es/download), [macOS](/es/download), [Linux](/es/download) |
| Comparar con MQTTX, Explorer y MQTT.fx | [Comparativa de clientes MQTT](/es/compare/) |
| Consultar rápido puertos, ID de cliente, QoS y otras dudas | [Preguntas frecuentes sobre MQTT](/es/mqtt-faq) |

## Capacidades de un vistazo

- Versiones de protocolo: MQTT 3.1.1 y 5.0, seleccionables en la misma configuración de conexión
- Transporte: `mqtt://` (1883), `mqtts://` (8883), `ws://` (8083) y `wss://` (8084); MQTT over WebSocket usa una ruta configurable (por defecto `/mqtt`). TLS admite raíces del sistema, una CA personalizada, verificación omitida y TLS mutuo tanto para `mqtts://` como para `wss://`
- Envío y recepción: QoS 0/1/2, retain, mensajes de última voluntad, suscripciones con comodines y conmutadores por suscripción
- 5.0: Clean Start, caducidad de sesión, receive maximum y códigos de motivo de conexión, suscripción y publicación
- Depuración: búsqueda de mensajes, árbol de temas de la sesión que filtra por tema exacto o prefijo, favoritos, exportación a TXT / JSON / CSV, respuesta automática y envío periódico
- Límites: sin cliente independiente de protocolo WebSocket, sin scripting, sin suscripciones compartidas y sin pruebas de carga MQTT

Para ver todos los ajustes, consulta el [cliente MQTT](/es/mqtt-client).

## Instalación por plataforma

| Plataforma | Método de instalación |
| ---- | ---- |
| Windows | winget, instalador o zip portable; consulta la [versión para Windows](/es/download) |
| macOS | DMG universal o zip; consulta la [versión para macOS](/es/download) |
| Linux | deb, AppImage o tar.gz; consulta la [versión para Linux](/es/download) |

## Elegir y comparar

- [Comparativa de clientes MQTT](/es/compare/): MQTTX, MQTT Explorer, MQTT.fx y NetAssistant, y para qué encaja cada uno
- [Comparación con MQTTX](/es/comparison-mqttx): las diferencias en scripting, 5.0 completo y visualización de datos
- [Comparación con MQTT Explorer](/es/compare/mqtt-explorer): árbol de temas de la sesión o árbol de temas de todo el broker
- [Comparación con MQTT.fx](/es/compare/mqtt-fx): licencia comercial o gratuito y de código abierto

## Orden de lectura sugerido

- Usuarios nuevos: tutorial → cliente → solución de problemas
- Plataforma y backend: 5.0 → escenarios de prueba → solución de problemas
- Campo y hardware: página de instalación para Windows o Linux → tutorial → TLS
- Elección de herramienta: comparativa → comparación del competidor correspondiente → cliente

## Páginas relacionadas

- [Cliente MQTT](/es/mqtt-client)
- [Tutorial de MQTT](/es/guide/mqtt)
- [Preguntas frecuentes sobre MQTT](/es/mqtt-faq)
- [Descargar NetAssistant](/es/download)
