---
title: "Tutorial de MQTT: conéctate a un broker, suscríbete y publica"
description: "Tutorial paso a paso del cliente MQTT: crea una conexión, conéctate a un broker, suscríbete a temas, publica mensajes y configura TLS, con un ejemplo local de Mosquitto y enlaces de solución de problemas. MQTT 3.1.1 / 5.0."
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
            "name": "¿Cuál es el puerto MQTT predeterminado?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "MQTT sin cifrar usa el puerto 1883 de forma predeterminada, TLS usa 8883 y MQTT over WebSocket suele usar 8083 (ws) o 8084 (wss). Elige mqtts:// (8883) o wss:// (8084) para TLS, o el handshake fallará; ws/wss también usan una ruta configurable (por defecto /mqtt)."
            }
          },
          {
            "@type": "Question",
            "name": "¿Puedo usar cualquier ID de cliente?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Debe ser único en cada broker. Si reutilizas un ID, la conexión anterior se desconecta; duplicar una conexión en NetAssistant genera un ID de cliente nuevo automáticamente."
            }
          },
          {
            "@type": "Question",
            "name": "¿Por qué no recibo mensajes después de suscribirme?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Comprueba que el conmutador de suscripción esté activado y que el tema de publicación coincida con el filtro; después revisa retain, QoS, la ACL y la configuración de sesión. Consulta la solución de problemas de MQTT para ver el flujo completo."
            }
          },
          {
            "@type": "Question",
            "name": "¿NetAssistant es compatible con MQTT over WebSocket?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Sí. Elige el transporte ws:// (8083) o wss:// (8084) y define la ruta WebSocket (por defecto /mqtt), por ejemplo ws://broker.emqx.io:8083/mqtt. TLS y los certificados de cliente funcionan igual que con mqtts://."
            }
          },
          {
            "@type": "Question",
            "name": "¿Debo elegir MQTT 5.0?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "La mayoría de los brokers funcionan con 3.1.1. Elige 5.0 si necesitas caducidad de sesión, receive maximum o códigos de motivo más específicos; las propiedades de usuario, Will Delay y las suscripciones compartidas no están disponibles."
            }
          }
        ]
      }
---

# Tutorial de MQTT: de una conexión a tu primer mensaje

La forma más rápida de comprobar si un dispositivo está publicando o si un comando de plataforma se está entregando es conectar un cliente MQTT al broker, suscribirse al tema y observar el tráfico. Este tutorial recorre todo el flujo con NetAssistant: crear una conexión, conectar, suscribirse, publicar y verificar, seguido de TLS y pruebas con un broker local.

> ¿Ya estás conectado pero no recibes nada? Salta a la [solución de problemas de MQTT](/es/mqtt-troubleshooting).

## Antes de empezar

1. Instala NetAssistant: en Windows ejecuta `winget install SunJary.NetAssistant`, o usa la [página de descarga](/es/download) para otras plataformas.
2. Ten un broker listo: Mosquitto local, EMQX o una plataforma IoT en la nube, con su dirección, puerto y credenciales.
3. Conoce el tema al que quieres suscribirte o publicar; consulta la documentación del dispositivo o de la plataforma en lugar de adivinarlo.

## Paso 1: crear una conexión MQTT

Haz clic en `+ Nuevo` a la izquierda, elige **MQTT** como protocolo y rellena:

| Campo | Descripción |
| ----- | ----- |
| Transporte | `mqtt://` (1883), `mqtts://` (8883), `ws://` (8083) o `wss://` (8084); ws/wss muestran un campo Ruta WebSocket (por defecto `/mqtt`) |
| Host / puerto | Nombre de host y puerto del broker; 1883 para mqtt, 8883 para mqtts, 8083 para ws y 8084 para wss |
| ID de cliente | Debe ser único por broker; si está vacío, 5.0 fuerza un inicio limpio |
| Usuario / contraseña | Obligatorios cuando el broker activa la autenticación; déjalos vacíos para acceso anónimo |
| Keep-alive | Intervalo de heartbeat, 60 segundos por defecto; auméntalo en redes inestables |
| Versión del protocolo | 5.0 (por defecto) o 3.1.1, según lo que admita el broker |

Los ajustes adicionales contienen la Sesión limpia y los mensajes de última voluntad (tema / payload / QoS / retain). El nombre de la conexión es opcional; cuando se define, la lista y el título de la pestaña lo muestran, lo que ayuda a separar entornos.

![Nueva conexión MQTT](../../../assets/screenshots/en/screenshot_mqtt_new_client.png)

## Paso 2: conectar al broker

Haz clic en `Conectar`. Si funciona, la página de detalle muestra el broker, la versión del protocolo y el estado de la conexión; si falla, aparece un motivo legible en la esquina superior derecha:

- 3.1.1 devuelve un código de error CONNACK (versión de protocolo no admitida, identificador rechazado, fallo de autenticación, etc.)
- 5.0 muestra un código de motivo concreto, como `0x86` para usuario o contraseña incorrectos y `0x87` para no autorizado
- Los problemas de TLS, como un certificado caducado, un nombre de host que no coincide o una cadena no confiable, se informan por separado

Si la conexión no se establece nunca, empieza por [las comprobaciones rápidas](/es/mqtt-troubleshooting).

![Interfaz del cliente MQTT](../../../assets/screenshots/en/screenshot_mqtt_client.png)

## Paso 3: suscribirse a un tema

En el bloque **Suscripciones** de la izquierda, haz clic en `＋` e introduce un tema y un QoS. Formas habituales de comodín:

- `device/+/status`: `+` coincide con un solo nivel, así que coincide con `device/1/status` pero no con `device/1/2/status`
- `device/#`: `#` coincide con varios niveles y debe ser el último segmento
- `$SYS/#`: los temas del sistema que empiezan por `$` deben suscribirse explícitamente; `#` no coincide con ellos

Cada suscripción tiene su propio conmutador: solo se ilumina cuando el broker la confirma (SUBACK), y un fallo o un tiempo de espera de 10 segundos lo desactiva con un motivo. Para una primera prueba, suscríbete a `test/#` y luego acota a los temas reales.

## Paso 4: publicar un mensaje

En el área de envío, introduce un tema, elige QoS y retain, escribe el payload y publica:

- **QoS 0**: como mucho una vez, el más rápido, los mensajes pueden perderse
- **QoS 1**: al menos una vez, puede duplicar, la opción habitual para telemetría de dispositivos
- **QoS 2**: exactamente una vez, la mayor sobrecarga, para comandos que no deben repetirse
- **retain**: el broker conserva el último mensaje y lo entrega de inmediato a los nuevos suscriptores

Suscríbete antes de publicar para que el mensaje aparezca en tu propia vista de mensajes. El desplegable a la derecha del campo de tema recuerda los temas recientes junto con QoS y retain.

## Paso 5: verificar y guardar

La vista de mensajes etiqueta cada entrada con su tema y marca los mensajes retenidos; haz doble clic en la etiqueta de un tema para copiarlo sin procesar. Cambia la barra lateral a **Temas** para ver los temas vistos en esta sesión y luego haz clic en una hoja para filtrar el flujo por ese tema exacto, o en una rama para filtrar por prefijo; **Todos los temas** lo borra. Las coincidencias de búsqueda también se resaltan dentro de cada burbuja. Las configuraciones de conexión se guardan automáticamente y están listas en el siguiente inicio.

Cuando falla una publicación, la notificación de la esquina superior derecha indica el tema de destino y el motivo (MQTT 5 distingue casos como no autorizado); las notificaciones idénticas se muestran una vez cada 3 segundos, mientras que el registro sigue anotando todas las entradas.

## Conectar mediante TLS (opcional)

Si el broker requiere cifrado, elige `mqtts://` (8883) o `wss://` (8084) y selecciona cómo verificar el certificado:

- **Raíces del sistema**: el broker usa un certificado de una CA pública
- **CA personalizada**: CA propia o cadena privada, como archivo PEM
- **Omitir verificación**: solo para certificados de desarrollo autofirmados; el tráfico sigue cifrado pero no se verifica la identidad

Para TLS mutuo, proporciona también un certificado de cliente y una clave privada (PEM, en pareja). Consulta la [configuración TLS de MQTT](/es/mqtt-tls) y [MQTT sobre TLS](/es/mqtt-client) para los detalles.

## Ejecutar un broker local

Si aún no tienes un broker, Mosquitto basta para verificar el flujo. Crea `mosquitto.conf`:

```ini
listener 1883
allow_anonymous true
```

Inícialo:

```bash
mosquitto -c mosquitto.conf -v
```

Después conéctate a `127.0.0.1:1883` en NetAssistant, suscríbete a `test/#` y publica en `test/hello`. Esta configuración es solo para pruebas locales; en producción, activa la autenticación y TLS.

## Preguntas frecuentes

### ¿Cuál es el puerto MQTT predeterminado?

MQTT sin cifrar usa el puerto 1883 de forma predeterminada, TLS usa 8883 y MQTT over WebSocket suele usar 8083 (ws) o 8084 (wss). Elige mqtts:// (8883) o wss:// (8084) para TLS, o el handshake fallará; ws/wss también usan una ruta configurable (por defecto /mqtt).

### ¿Puedo usar cualquier ID de cliente?

Debe ser único en cada broker. Si reutilizas un ID, la conexión anterior se desconecta; duplicar una conexión en NetAssistant genera un ID de cliente nuevo automáticamente.

### ¿Por qué no recibo mensajes después de suscribirme?

Comprueba que el conmutador de suscripción esté activado y que el tema de publicación coincida con el filtro; después revisa retain, QoS, la ACL y la configuración de sesión. Consulta la [solución de problemas de MQTT](/es/mqtt-troubleshooting) para ver el flujo completo.

### ¿NetAssistant es compatible con MQTT over WebSocket?

Sí. Elige el transporte ws:// (8083) o wss:// (8084) y define la ruta WebSocket (por defecto /mqtt), por ejemplo ws://broker.emqx.io:8083/mqtt. TLS y los certificados de cliente funcionan igual que con mqtts://.

### ¿Debo elegir MQTT 5.0?

La mayoría de los brokers funcionan con 3.1.1. Elige 5.0 si necesitas caducidad de sesión, receive maximum o códigos de motivo más específicos; las propiedades de usuario, Will Delay y las suscripciones compartidas no están disponibles.

## Siguientes pasos

- Problemas de conexión o suscripción: [solución de problemas de MQTT](/es/mqtt-troubleshooting)
- Capacidades y ajustes completos: [cliente MQTT](/es/mqtt-client)
- En qué se diferencia de MQTTX: [comparación como alternativa a MQTTX](/es/comparison-mqttx)
- [Descargar NetAssistant](/es/download)
