---
title: "Tutorial de depuración TCP/UDP - Conectar, enviar y responder automáticamente"
description: "Tutorial paso a paso de depuración TCP/UDP: decodificadores, envío en texto y hexadecimal, tareas periódicas, reglas de respuesta, búsqueda de mensajes, IPv6 y descubrimiento de dispositivos UDP."
---

# Depuración TCP/UDP

> [Descargar NetAssistant](/es/download) · [Herramienta de depuración TCP](/es/tcp-debug-tool) · [Todas las funciones](/es/features)

## Decodificadores TCP

TCP es un protocolo de flujo de bytes y sufre problemas de paquetes pegados y divididos. NetAssistant ofrece decodificadores de datos sin procesar, delimitado por líneas, prefijo de longitud y JSON en la página de detalle de la conexión; elige uno según el formato de tu protocolo. Consulta [Paquetes pegados en TCP](/es/tcp-sticky-packet) para las reglas de límites, los compromisos y la solución de problemas.

![Captura de pantalla del decodificador TCP](../../../assets/screenshots/en/screenshot_tcp_decoder.png)

## Modos de mensaje

Elige el modo de envío encima del cuadro de entrada de la parte inferior:

- **Modo texto**: escribe mensajes de cadena simples; al introducir JSON, usa los botones «Embellecer» y «Minificar» para formatear el payload saliente
- **Modo hexadecimal**: introduce datos en formato hexadecimal, p. ej. `0A0B0C`, adecuado para depurar protocolos binarios

El área de recepción puede alternar globalmente entre los formatos de visualización Sin procesar/Embellecido/Minificado: el embellecido muestra JSON con sangría, el minificado elimina los espacios en blanco y el contenido que no es JSON se muestra tal cual.

### Conversión ASCII ↔ Hex

Al alternar entre modo texto y modo hexadecimal se convierte el contenido introducido como UTF-8, por lo que no hace falta reescribirlo a mano:

- **Texto → Hex**: cada carácter se codifica como dos dígitos hex en mayúsculas por cada byte UTF-8, p. ej. `ok` → `6F 6B`
- **Hex → Texto**: los bytes se decodifican de nuevo en caracteres; los bytes no imprimibles se escapan como `\n` `\r` `\t` `\\` y `\xNN`, p. ej. `00 FF` → `\x00 \xFF`

Como resultado, `Hex → Texto → Hex` es byte a byte, de modo que los datos binarios nunca se pierden en la conversión; los marcadores de variable `${...}` se conservan tal cual.

También puedes **hacer clic derecho** dentro de la entrada y elegir «Convertir a Hex / Convertir a texto»: el texto seleccionado (o todo el contenido cuando no hay selección) se convierte y el resultado se muestra en una ventana de solo lectura desde la que puedes copiar — la entrada en sí **no** se reescribe.

![Captura de pantalla de la conversión de ASCII a hex](../../../assets/screenshots/en/screenshot_text_hex_convert.png)

### Importar contenido desde un archivo

Haz clic en el botón «Abrir archivo» de la barra de herramientas para cargar un archivo local en el cuadro de envío:

1. Elige un archivo (límite de 1 MiB; el tamaño se muestra en forma legible basada en 1024, como `256 KB`)
2. Elige la codificación del archivo: UTF-8 (decodificación estricta — los bytes no válidos te piden elegir otra codificación), GBK o ANSI (página de códigos del sistema)
3. Previsualiza el resultado y haz clic en «Aceptar» para rellenar el cuadro de envío

En modo hexadecimal el archivo se importa como **bytes sin procesar** sin intervención de codificación; el contenido de más de 4096 bytes recurre a la edición de texto mientras el payload sigue completo.

![Captura de pantalla del origen de datos desde archivo](../../../assets/screenshots/en/screenshot_file_source.png)

## Envío periódico y tareas de envío

**Envío periódico**: activa el envío periódico en la pestaña de la conexión, define el intervalo de envío (en milisegundos) y haz clic en `[Enviar]` para repetir el contenido actual del cuadro de envío a ese intervalo; desmarca para detenerlo. Adecuado para pruebas de estabilidad de larga duración o para simular heartbeats de dispositivos.

**Envío línea por línea**: tras importar un archivo o pegar varias líneas, elige «Enviar línea por línea» como modo de envío para enviarlas una por línea; puedes definir un intervalo por línea, repetición y un número máximo de rondas. El panel de tareas muestra el progreso en vivo con pausa / reanudación / detención / eliminación.

**Tarea programada (heartbeat)**: cada conexión admite una tarea programada que repite un único mensaje (con variables `${...}`) a un intervalo fijo, con la opción de iniciarse automáticamente con la conexión; el intervalo se puede editar en el panel de tareas y se aplica de inmediato.

Un selector de «Sufijo» en el área de envío (Ninguno / LF / CRLF) se aplica a cada mensaje saliente, y también a las tareas de envío por líneas y a la respuesta automática.

## Respuesta automática (reglas de respuesta)

1. Haz clic en `[Gestionar reglas]` en la pestaña de la conexión para crear o editar reglas
2. Cada regla es una **condición** más una **acción**: las condiciones admiten el anidamiento de «todas / alguna / ninguna» y predicados como contiene bytes, exacto fijo/enmascarado, prefijo + rango de longitud, byte/entero en desplazamiento, sufijo, regex, dirección de origen y validación de checksum; la acción es el contenido de respuesta enviado al coincidir, y puede usar variables de trama recibida como `${rx.*}`
3. El conmutador «Respuesta automática» de la página de la conexión es la puerta maestra de esa conexión, y las reglas solo se aplican dentro de su propia conexión (se evalúan de arriba a abajo, gana la primera coincidencia)
4. El editor ofrece una «ejecución de prueba en línea»: introduce una trama de prueba para ver al instante si coincide, la primera condición no cumplida y la respuesta generada

![Captura de pantalla de las reglas de respuesta](../../../assets/screenshots/en/screenshot_reply_rule.png)

Adecuado para simular respuestas de servidor o cliente y verificar la lógica de manejo del interlocutor.

## Gestión de mensajes

- **Copiar mensaje**: haz clic en el botón de copia de un elemento de mensaje para copiar su contenido al portapapeles (se admiten formatos de texto y hexadecimal)
- **Mensajes favoritos**: haz clic en el botón de favorito para añadir un mensaje a favoritos, añade una nota en la ventana emergente y localízalo rápidamente mediante búsqueda por palabra clave
- **Exportar historial de mensajes**: haz clic en el botón de exportación y elige TXT / JSON / CSV para guardarlo localmente
- **Registro en tiempo real**: activa «Registro de logs» y todos los mensajes se escriben de forma asíncrona en un archivo de registro en tiempo real (cada mensaje se vuelca automáticamente a disco). Por defecto los registros se guardan en `Documents/NetAssistant/logs/`; haz clic en el botón del lápiz para personalizar la ruta, haz clic en el nombre del archivo de registro para abrir su directorio, y el registro se vuelca y se cierra automáticamente al desconectar

### Búsqueda de mensajes

Pulsa `Ctrl+F` o haz clic en el icono de lupa de la barra de herramientas para abrir la ventana de búsqueda (no modal, flotante en la esquina superior derecha del área de mensajes):

1. Escribe una palabra clave para ver el contador de coincidencias `i/n` en vivo (`0/0` cuando no hay coincidencias)
2. `Enter` o `↓` salta a la siguiente coincidencia; `Shift+Enter` o `↑` salta a la anterior, con salto circular en los extremos
3. La fila coincidente se resalta con un fondo gris claro y se desplaza a la vista
4. `Esc` o `✕` cierra la ventana

La búsqueda coincide con el **contenido sin procesar** de los mensajes (independientemente del formato de visualización Sin procesar/Embellecido/Minificado) y solo cubre los mensajes que se conservan actualmente en memoria (tras aplicar el filtro por cliente). Al saltar se desactiva el desplazamiento automático para que la expulsión no haga derivar la posición.

![Captura de pantalla de búsqueda de mensajes](../../../assets/screenshots/en/screenshot_search.png)

### Límite de mensajes

El campo «Conservar los últimos» junto al desplazamiento automático en la barra de herramientas vale `10000` por defecto:

- Una vez superado el límite, se descartan los mensajes más antiguos para que la memoria no crezca en ejecuciones de carga largas. Pulsa Enter o haz clic en otro lugar (pérdida de foco) para aplicar el valor
- `0` significa ilimitado (la memoria entonces sigue creciendo con el volumen de mensajes)
- Desactivar el desplazamiento automático pone el valor en `0` y lo deshabilita: no se descarta nada y la lista queda totalmente congelada, lo que hace cómodo releer el historial
- Volver a activar el desplazamiento automático restaura el valor anterior, recorta la lista a ese valor de inmediato y se desplaza hasta abajo
- Nota: con el descarte desactivado (`0` o desplazamiento automático apagado) los mensajes siguen acumulándose, por lo que la memoria crece de forma notable con tráfico intenso o de larga duración. Para recuperarla, haz clic en «Borrar» en la barra de herramientas, o vuelve a activar el desplazamiento automático con un límite menor — el exceso se descarta de inmediato y el uso de memoria baja

## Compatibilidad con IPv6

Las direcciones admiten tanto IPv4 como IPv6 al crear una conexión — introduce `::1` o `fe80::xxxx` para depurar en un entorno IPv6.

![Captura de pantalla de IPv6](../../../assets/screenshots/en/screenshot_ipv6.png)

## Vinculación de puerto local

Por defecto, las conexiones cliente dejan que el sistema operativo elija la interfaz local y un puerto efímero. Cuando el interlocutor filtra por dirección/puerto de origen (dispositivos industriales, reglas de firewall, etc.), especifícalos en Nueva/Editar conexión → «Más ajustes»:

- **Dirección local**: la IP local que usar (p. ej. `192.168.1.100`); déjala vacía para la selección automática. Solo IP — no se aceptan nombres de host
- **Puerto local**: el puerto local que usar (p. ej. `50000`); déjalo vacío para la asignación automática

Una vez conectado, la fila «Local» del panel de información izquierdo muestra el endpoint local efectivo (incluidos los puertos UDP asignados automáticamente). La familia de direcciones local debe coincidir con la remota: destino IPv4 ↔ local IPv4, igual para IPv6.

Nota: con un puerto local fijo, las reconexiones TCP rápidas pueden fallar brevemente con un error claro mientras el puerto está en TIME_WAIT; un puerto local ocupado por otro proceso también falla con un mensaje de error explícito.

## Escenarios UDP

Para profundizar en el cliente/servidor UDP, la difusión y las respuestas de múltiples dispositivos, consulta la [herramienta de depuración UDP](/es/udp-debug-tool).

### Adición manual de clientes

UDP no tiene conexión, así que un servidor no puede detectar inherentemente a sus clientes. En modo servidor UDP:

1. Haz clic en el botón `[+ Añadir cliente]`
2. Introduce la IP y el puerto del cliente de destino
3. Una vez añadido, puedes enviar mensajes de forma proactiva a esa dirección

![Captura de pantalla de la adición manual de clientes UDP](../../../assets/screenshots/en/screenshot_udp_add_client.png)

### Descubrimiento de dispositivos (depuración de estaciones de trabajo / IoT)

Cuando necesitas descubrir dispositivos IoT/embebidos en la red local:

Para conocer las opciones de dirección de difusión, el tratamiento de respuestas inesperadas y la solución de problemas de respuestas ausentes, consulta [Descubrimiento de dispositivos por difusión UDP](/es/udp-broadcast-device-discovery).

1. Envía un comando de descubrimiento a la dirección de difusión (p. ej. `192.168.1.255`)
2. Las respuestas de todos los dispositivos se muestran normalmente (nunca se filtran por dirección de origen)
3. Las respuestas de dispositivos desde direcciones no objetivo se marcan con un **resaltado rojo claro** en la dirección de origen, con una información emergente «Respuesta de dirección inesperada» al pasar el cursor
4. No se pierde ninguna respuesta importante de un dispositivo, mientras que las respuestas de difusión siguen claramente diferenciadas de las respuestas normales a la dirección de destino

![Captura de pantalla de difusión UDP en modo oscuro](../../../assets/screenshots/en/screenshot_udp_stress_dark.png)

## Múltiples conexiones y vista por cliente

- **Gestión de múltiples pestañas**: cambia entre conexiones usando las pestañas; haz clic en la `×` de una pestaña para cerrar la conexión; haz clic derecho en una conexión para eliminar o editar su configuración guardada
- **Vista de mensajes por cliente**: en modo servidor, el panel izquierdo muestra la lista de clientes conectados; haz clic en la dirección de un cliente para ver solo sus mensajes, y vuelve a hacer clic para deseleccionar y mostrar todos los mensajes

## Modo hexadecimal y editor HEX

Para profundizar en el modo hexadecimal, la conversión de texto y los checksums, consulta [envío hexadecimal](/es/hex-send).

![Captura de pantalla del modo hexadecimal](../../../assets/screenshots/en/screenshot_hex.png)

## Atajos de teclado

| Atajo | Acción |
| -------- | ------ |
| `Ctrl+Enter` | Enviar el mensaje de la pestaña actual |
| `Ctrl+F` | Abrir la ventana de búsqueda de mensajes (la vuelve a enfocar si ya está abierta; no la cierra) |
| `Ctrl+Tab` / `Ctrl+Shift+Tab` | Pasar a la pestaña siguiente / anterior |
| `Ctrl+PageDown` / `Ctrl+PageUp` | Cambiar a la pestaña siguiente / anterior |
| `Ctrl+1` … `Ctrl+9` | Saltar directamente a la enésima pestaña |
| `Ctrl+W` | Cerrar la pestaña actual |
| `Ctrl+N` | Nueva conexión |
| `Ctrl+K` | Enfocar la entrada de mensajes |
| `Esc` | Cerrar la ventana de búsqueda o la lista de favoritos |

En macOS, usa `Cmd` en lugar de `Ctrl`. Los atajos funcionan independientemente del foco actual: están disponibles tanto si el foco está en una entrada, en el editor HEX como en un espacio vacío. Una excepción: dentro de un editor de código (entrada de mensajes, respuesta automática, payload de carga), `Ctrl+F` abre el panel de búsqueda propio del editor en lugar de la ventana de búsqueda de mensajes.
