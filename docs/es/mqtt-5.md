---
title: "Cliente MQTT 5.0: caducidad de sesión y códigos de motivo frente a 3.1.1"
description: "Qué cubre NetAssistant de MQTT 5.0: Clean Start, caducidad de sesión, receive maximum y códigos de motivo, en qué se diferencia de 3.1.1 y qué falta."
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
            "name": "¿NetAssistant admite toda la especificación MQTT 5.0?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Cubre lo básico: cambio de versión del protocolo, Clean Start, caducidad de sesión, receive maximum y códigos de motivo al conectar, suscribirse, publicar y desconectar; las funciones avanzadas como las propiedades de usuario, Will Delay, los identificadores de suscripción y las suscripciones compartidas no están disponibles."
            }
          },
          {
            "@type": "Question",
            "name": "¿Debo elegir 5.0 o 3.1.1?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Elige 5.0 para la caducidad de sesión y códigos de motivo específicos; elige 3.1.1 para dispositivos y brokers antiguos o para depuración básica."
            }
          },
          {
            "@type": "Question",
            "name": "¿Qué valor debe tener la caducidad de sesión?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "0 caduca al desconectar; para probar mensajes sin conexión, desactiva Clean Start e introduce un número positivo de segundos."
            }
          },
          {
            "@type": "Question",
            "name": "¿Para qué sirve receive maximum?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Limita cuántos mensajes QoS 1/2 entrega el broker al mismo tiempo; déjalo vacío para usar el valor predeterminado del broker."
            }
          },
          {
            "@type": "Question",
            "name": "¿Dónde puedo ver el código de motivo del fallo de suscripción en MQTT 5.0?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Después de que el conmutador de suscripción espere a SUBACK, las notificaciones de fallo y los registros muestran el código de motivo, por ejemplo `0x87`, `0x8F` o `0x97`."
            }
          }
        ]
      }
---

# Cliente MQTT 5.0: sesiones, códigos de motivo y diferencias con 3.1.1

MQTT 5.0 no es solo un número de versión mayor: escribe en el protocolo los motivos de las conexiones rechazadas, las suscripciones fallidas y las publicaciones rechazadas, y añade propiedades de caducidad de sesión y control de flujo. La implementación de 5.0 de NetAssistant se centra en lo que más necesita la depuración —motivos de fallo legibles y sesiones sin conexión controlables— sin renunciar a su ligereza.

## Qué resuelve 5.0

- **Motivos de fallo legibles**: el broker devuelve un código de motivo concreto cuando rechaza una conexión, una suscripción o una publicación, en lugar de un simple «failed»
- **Sesiones controlables**: la caducidad de sesión decide cuánto tiempo conserva el broker la sesión y los mensajes sin conexión tras una desconexión
- **Control de flujo ajustable**: receive maximum limita cuántos mensajes QoS 1/2 pueden estar en vuelo a la vez
- **Versiones alternables**: cambia la misma configuración de conexión entre 3.1.1 y 5.0 para comparar el comportamiento del broker

## Capacidades compatibles

| Capacidad | NetAssistant 5.0 | Notas |
| ---- | ---- | ---- |
| Clean Start | Compatible | Reutiliza el conmutador de Sesión limpia del formulario de conexión; el inicio limpio se fuerza cuando el ID de cliente está vacío |
| Caducidad de sesión | Compatible | En segundos; se omite si está vacía; 0 caduca al desconectar |
| Receive maximum | Compatible | De 1 a 65535; se omite si está vacío |
| Códigos de motivo de conexión | Compatible | Muestra el código de motivo y la cadena de motivo del broker cuando se rechaza el CONNACK |
| Códigos de motivo de suscripción | Compatible | Muestra el código de motivo exacto cuando falla el SUBACK |
| Códigos de motivo de publicación | Compatible | Motivos de fallo en PUBACK / PUBREC para QoS 1/2 |
| Motivos de desconexión | Compatible | Muestra el motivo cuando el broker envía DISCONNECT |
| QoS / retain / última voluntad | Compatible | Mismo comportamiento que 3.1.1 |

## Funciones avanzadas no disponibles

La versión actual no ofrece lo siguiente; usa MQTTX u otra implementación completa cuando lo necesites:

- Propiedades de usuario
- Will Delay
- Identificadores de suscripción
- Suscripciones compartidas (`$share/...`)
- Otras funciones avanzadas de 5.0, como los alias de tema

## Diferencias con 3.1.1

| Dimensión | MQTT 3.1.1 | MQTT 5.0 |
| ---- | ---- | ---- |
| Conexión rechazada | Código de retorno CONNACK 1–5 | Código de motivo, p. ej. `0x86` credenciales incorrectas, `0x87` no autorizado |
| Fallo de suscripción | Solo rechazo | Código de motivo SUBACK que distingue permisos, filtro y cuota |
| Fallo de publicación | El PUBACK no lleva código de motivo | Puede llevar un código de motivo para identificar problemas de ACL y de tema |
| Caducidad de sesión | No disponible | 0 o un número positivo de segundos |
| Receive maximum | No disponible | De 1 a 65535, opcional |
| Desconexión iniciada por el broker | Normalmente una desconexión simple | Puede llevar un código de motivo y una cadena de motivo |

## Clean Start y caducidad de sesión

- **Clean Start activado**: cada conexión crea una sesión nueva y el broker descarta la sesión anterior y sus mensajes sin conexión
- **Clean Start desactivado + caducidad de sesión 0**: el estado se conserva mientras hay conexión y se borra al desconectar
- **Clean Start desactivado + caducidad de sesión > 0**: el broker conserva las suscripciones y los mensajes sin conexión hasta que caduque, así que al reconectar se reanuda la entrega

Para probar mensajes sin conexión, desactiva primero la Sesión limpia (es decir, Clean Start), define la caducidad de sesión en 300 segundos, suscríbete con QoS 1 y desconecta; después publica en ese tema y reconecta para ver si se entregan los mensajes. Los brokers difieren en cómo implementan y limitan las colas sin conexión, así que el comportamiento del broker tiene la última palabra.

Cuando el ID de cliente está vacío, 5.0 fuerza el inicio limpio y la caducidad de sesión no tiene efecto; para una sesión persistente, introduce un ID de cliente fijo y único.

## Cómo definir receive maximum

Receive maximum le dice al broker «cuántos mensajes QoS 1/2 en vuelo puedo gestionar a la vez». Dejarlo vacío es lo predeterminado; defínelo en dispositivos de bajas prestaciones, redes débiles o cuando necesites limitar ráfagas:

- Memoria de dispositivo pequeña: define de 10 a 50 para reducir el volumen de entrega concurrente
- Depuración normal en escritorio: déjalo vacío y usa el valor predeterminado del broker
- Investigación de acumulación de mensajes: define temporalmente un valor pequeño y observa si el broker entrega dentro de esa ventana

## Referencia rápida de códigos de motivo

| Código de motivo | Significado | Escenario típico |
| ---- | ---- | ---- |
| `0x84` | Versión de protocolo no admitida | El broker no admite 5.0 |
| `0x85` | ID de cliente no válido | Vacío, demasiado largo o con caracteres inválidos |
| `0x86` | Usuario o contraseña incorrectos | Credenciales erróneas |
| `0x87` | No autorizado | La ACL no permite conectar, suscribirse o publicar |
| `0x88` | Servidor no disponible | Mantenimiento o sobrecarga |
| `0x89` | Servidor ocupado | Reintenta o limita la frecuencia |
| `0x8A` | Bloqueado | Contacta con el administrador |
| `0x8F` | Filtro de tema inválido | Sintaxis de comodines mal formada |
| `0x90` | Nombre de tema inválido | El tema de publicación está vacío o contiene comodines |
| `0x97` | Cuota superada | Demasiadas suscripciones o mensajes en vuelo |
| `0x99` | Formato de payload inválido | El broker declaró validación de payload |
| `0x9F` | Límite de conexiones superado | Reconexión demasiado rápida |

Para los pasos completos de solución de problemas, consulta la [solución de problemas de MQTT](/es/mqtt-troubleshooting).

## Cuándo elegir 5.0

- Necesitas distinguir fallos de autorización, temas inválidos, límites de cuota y otras causas concretas
- Necesitas probar mensajes sin conexión y la caducidad de sesión
- Necesitas limitar el volumen de entrega concurrente del broker
- El broker y la plataforma en la nube admiten 5.0 explícitamente

Para la depuración básica de suscripción, publicación y TLS, 3.1.1 es totalmente suficiente, con registros más simples y mayor compatibilidad.

## Preguntas frecuentes

### ¿NetAssistant admite toda la especificación MQTT 5.0?

Cubre lo básico: cambio de versión del protocolo, Clean Start, caducidad de sesión, receive maximum y códigos de motivo al conectar, suscribirse, publicar y desconectar; las funciones avanzadas como las propiedades de usuario, Will Delay, los identificadores de suscripción y las suscripciones compartidas no están disponibles.

### ¿Debo elegir 5.0 o 3.1.1?

Elige 5.0 para la caducidad de sesión y códigos de motivo específicos; elige 3.1.1 para dispositivos y brokers antiguos o para depuración básica.

### ¿Qué valor debe tener la caducidad de sesión?

0 caduca al desconectar; para probar mensajes sin conexión, desactiva Clean Start e introduce un número positivo de segundos.

### ¿Para qué sirve receive maximum?

Limita cuántos mensajes QoS 1/2 entrega el broker al mismo tiempo; déjalo vacío para usar el valor predeterminado del broker.

### ¿Dónde puedo ver el código de motivo del fallo de suscripción en MQTT 5.0?

Después de que el conmutador de suscripción espere a SUBACK, las notificaciones de fallo y los registros muestran el código de motivo, por ejemplo `0x87`, `0x8F` o `0x97`.

## Páginas relacionadas

- Ajustes de conexión y suscripción: [cliente MQTT](/es/mqtt-client)
- Fallos de suscripción y conexiones rechazadas: [solución de problemas de MQTT](/es/mqtt-troubleshooting)
- Conectar desde cero: [tutorial de MQTT](/es/guide/mqtt)
- [Descargar NetAssistant](/es/download)
