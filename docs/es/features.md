---
title: "Funciones: depuración TCP/UDP y pruebas de carga"
description: "Funciones de NetAssistant: cliente y servidor TCP/UDP, MQTT 3.1.1 / 5.0, IPv4/IPv6, cuatro decodificadores TCP, caja de herramientas integrada y pruebas de carga TCP/UDP en Windows, Linux y macOS."
---

# Funciones

NetAssistant es una herramienta de depuración de red **multiplataforma** moderna y de alto rendimiento, desarrollada en Rust para programadores y disponible en Windows, Linux y macOS, con compilaciones nativas para x64 y ARM64.

Por plataforma: [herramienta de depuración de red para Windows](/es/windows-network-debug-tool) · [herramienta de depuración de red para Mac](/es/mac-network-debug-tool) · [herramienta de depuración de red para Linux](/es/linux-network-debug-tool).

## Funciones principales

- **Compatibilidad con múltiples protocolos**: compatibilidad total con los modos cliente y servidor TCP/UDP, además de un cliente MQTT 3.1.1 / 5.0; consulta la [herramienta de depuración TCP](/es/tcp-debug-tool), la [herramienta de depuración UDP](/es/udp-debug-tool) y la [herramienta de depuración de sockets](/es/socket-debug-tool)
- **Caja de herramientas integrada**: ábrela desde el icono de llave inglesa a la derecha de la barra de pestañas; cambia entre los grupos Convertir / Checksum / Hash / Tiempo / JSON / Codificación / Aleatorio, los resultados aparecen mientras escribes y cada fila tiene un botón de copia
- **Pila dual IPv4/IPv6**: admite tanto IPv4 como IPv6, adaptándose a cualquier entorno de red
- **Varios decodificadores TCP**: decodificadores de datos sin procesar, delimitado por líneas, prefijo de longitud y JSON para distintos formatos de protocolo, que resuelven de forma eficaz los paquetes pegados de TCP
- **Formateo JSON**: el cuadro de envío ofrece botones «Embellecer/Minificar» en modo texto para formatear el payload saliente; el área de recepción permite alternar globalmente entre los formatos de visualización Sin procesar/Embellecido/Minificado, y el contenido que no es JSON se muestra tal cual
- **Registro de mensajes tipo chat**: visualización intuitiva del intercambio de paquetes para facilitar la depuración y el análisis
- **Configuración persistente**: las configuraciones de conexión se guardan automáticamente y se restauran en el siguiente inicio
- **Nombres y copias de conexión**: los diálogos de creación y edición aceptan un nombre opcional; la lista de conexiones muestra `name @ host:port [PROTOCOL]` y el título de la pestaña muestra el nombre, con puntos suspensivos y una información emergente con el nombre completo; el menú contextual ofrece «Renombrar conexión» (déjalo vacío para mostrar solo la dirección) y «Duplicar conexión» (rellena previamente la configuración de origen y guarda una conexión nueva, con un ID de cliente nuevo para MQTT para que dos clientes nunca se expulsen mutuamente del mismo broker)
- **Lista de conexiones con búsqueda**: un cuadro de búsqueda sobre la lista filtra por nombre, dirección o puerto, los chips de protocolo muestran «Todos» y el recuento de cada protocolo, y cuando no hay coincidencias aparece «Sin conexiones coincidentes»
- **Origen de datos desde archivo**: carga un archivo local en el cuadro de envío como payload, con selección de codificación UTF-8 / GBK / ANSI, vista previa del contenido, tamaño de archivo legible y un límite de 1 MiB
- **Conversión ASCII ↔ Hex**: al alternar entre modo texto y hexadecimal se convierte el contenido como UTF-8; «Convertir a Hex / Convertir a texto» del menú contextual muestra el resultado en una ventana desde la que puedes copiarlo; los bytes no imprimibles se escapan como `\xNN`, la conversión de ida y vuelta es byte a byte, y el [envío hexadecimal](/es/hex-send) cubre el flujo de trabajo

Para conocer las causas, las cuatro soluciones de delimitación de tramas y los pasos de depuración, consulta [Paquetes pegados en TCP](/es/tcp-sticky-packet).

![Captura de pantalla del decodificador TCP](../../assets/screenshots/en/screenshot_tcp_decoder.png)

![Captura de pantalla del envío y recepción hexadecimal](../../assets/screenshots/en/screenshot_hex.png)

## Gestión de mensajes

- **Copiar mensaje**: copia rápidamente un mensaje al portapapeles, en formato de texto o hexadecimal
- **Texto de mensaje seleccionable**: arrastra para seleccionar, haz doble clic en una palabra o triple clic en una línea de una burbuja y copia con `Ctrl/Cmd+C`; el menú contextual copia la selección o el mensaje completo y ejecuta la conversión texto ⇄ Hex o seis algoritmos de checksum sobre él, con el resaltado siguiendo al ratón en vivo
- **Doble clic para copiar el origen**: haz doble clic en la dirección de origen de un mensaje para copiar `ip:port`; en conexiones MQTT, haz doble clic en la etiqueta del tema para copiar el tema sin procesar
- **Mensajes favoritos**: añade mensajes importantes a favoritos con notas opcionales y localízalos rápidamente mediante búsqueda por palabra clave
- **Registro en tiempo real**: una vez activado manualmente, todos los mensajes enviados y recibidos se escriben de forma asíncrona en un archivo de registro en tiempo real (con volcado a disco por mensaje), con una ruta de guardado personalizable; el registro se vuelca y se cierra automáticamente al desconectar
- **Exportación manual en cualquier momento**: exporta el historial de mensajes actual a archivos TXT/JSON/CSV cuando quieras para archivarlo, compartirlo y analizarlo con más detalle
- **Visualización inteligente de respuestas de difusión UDP**: optimizada para escenarios de descubrimiento de estaciones de trabajo / dispositivos IoT — envía un comando a una dirección de difusión y recibe respuestas de todos los dispositivos; las respuestas de direcciones inesperadas se resaltan en rojo para no perder ninguna respuesta importante, consulta [Descubrimiento de dispositivos por difusión UDP](/es/udp-broadcast-device-discovery)
- **Edición de configuraciones de conexión**: las configuraciones de conexión guardadas se pueden editar directamente, sin necesidad de eliminarlas y volver a crearlas
- **Búsqueda de mensajes**: `Ctrl+F` o la lupa de la barra de herramientas abre una ventana de búsqueda no modal con un contador de coincidencias `i/n` en vivo; salta en bucle con `Enter` / `Shift+Enter` o los botones arriba/abajo, y la fila coincidente se resalta y se desplaza a la vista, con el texto encontrado resaltado dentro de cada burbuja (hasta 200 coincidencias por mensaje)
- **Límite de mensajes**: configura «Conservar los últimos N» mensajes (por defecto 10000, `0` = ilimitado); una vez superado, se descartan los mensajes más antiguos para acotar el uso de memoria. Está vinculado al desplazamiento automático, por lo que no se descarta nada mientras el desplazamiento automático está desactivado

![Captura de pantalla de búsqueda de mensajes](../../assets/screenshots/en/screenshot_search.png)

## Pipeline de visualización de mensajes y gráficos

- **Pipeline por conexión**: cada conexión de recepción puede transformar la trama bruta en texto legible — decodificar Base64, descifrar SM4/AES, analizar JSON, extraer campos o verificar sumas de comprobación; los bytes en la red y la vista Hex no cambian, solo el mensaje mostrado
- **Lenguaje de pipeline**: pasos por líneas con valor principal implícito, variables `let`, argumentos con nombre y `|>`; 114 funciones integradas para códecs (Base64 / Hex / URL / GBK), cifrados (SM4 / AES / DES3 / ChaCha20 / RC4 en ECB / CBC / CTR / CFB / OFB / GCM), resúmenes (SM3 / SHA / MD5 / HMAC / CRC16 / CRC32), zlib, JSON, fechas y regex
- **Editor con vista previa**: dos paneles, lista de funciones con búsqueda, filtros por etiqueta y documentación integrada, pestaña de claves y vista previa del valor y el tipo de cada paso sobre el mensaje seleccionado; antes de guardar, la validación señala funciones desconocidas, parámetros incorrectos y claves sin registrar con el paso y la columna
- **Gestión de claves**: las claves con nombre `secret.name` se guardan en el llavero del sistema (Administrador de credenciales de Windows / Llavero de macOS) con aviso al usar un archivo local; nunca aparecen en el texto del pipeline y las vistas previas se enmascaran
- **Modos de visualización e insignias de error**: alterna entre la trama bruta y el resultado del pipeline; cada mensaje muestra una insignia de éxito o error que indica el paso y el motivo
- **Gráficos**: elige x e y con expresiones del pipeline y representa los valores derivados como serie temporal en la ventana de gráficos; «Campos», «Plantillas» y «Prueba de cálculo» permiten configurarlo sin escribir a mano (los campos vienen del último mensaje recibido), y el menú contextual de una burbuja de mensaje puede definir directamente cualquiera de sus campos como eje vertical

- **Acoplado del gráfico**: el gráfico no solo vive en la ventana, también bajo la lista de mensajes: 240px por defecto, arrastra el borde superior para redimensionar, doble clic para restablecer y pliega a una fila de 36px que conserva el título, el sparkline, las estadísticas de tráfico y la insignia de fallo; el eje x muestra los últimos 50 (por defecto), 100, 500 o 2000 puntos

![Captura de pantalla del editor de pipelines](../../assets/screenshots/en/screenshot_pipeline_editor.png)

![Captura de pantalla del menú de vista de datos](../../assets/screenshots/en/screenshot_view_menu.png)

![Captura de pantalla del diálogo de gráficos](../../assets/screenshots/en/screenshot_chart_dialog.png)

Empieza por el [recetario](/es/pipeline-cookbook), la [referencia del lenguaje](/es/pipeline-language) o la [guía del editor](/es/guide/pipeline).

## Pruebas automatizadas

- **Reglas de respuesta**: un motor de reglas por conexión que hace coincidir las tramas entrantes mediante condiciones a nivel de byte (contiene bytes, exacto fijo/enmascarado, prefijo + rango de longitud, byte/entero en desplazamiento, sufijo, regex, dirección de origen con CIDR, campos JSON, validación de checksum y más, anidables de forma arbitraria con all/any/not) y responde automáticamente; las condiciones de campos JSON aceptan rutas como `data.items[0].temp` con `== / != / > / >= / < / <= / contains / exists`; las respuestas admiten variables de trama recibida y dinámicas y pueden definir su propia codificación; las reglas se aplican por conexión con activación/desactivación, reordenación por arrastre, recuentos de activación y una ejecución de prueba en línea; las reglas se pueden importar/exportar como archivo de paquete de reglas (combinar o sobrescribir) y copiar a otras conexiones con un clic
- **Variables de mensaje**: el cuadro de envío, las tareas programadas y las reglas de respuesta comparten variables generales como `${seq}`, la hora, `${uuid}` y `${random:min:max}`, además de variables de trama recibida `${rx.*}`, acceso a campos JSON `${rx.json:path}`, checksums generados en el momento del envío y `${= expresión }`
- **Tareas de envío y tareas programadas**: envía archivos importados o líneas pegadas, una por línea (con intervalo, repetición y límites de rondas); cada conexión puede añadir una tarea programada para enviar un heartbeat a un intervalo fijo — ambas muestran el progreso en el panel de tareas con pausa/reanudación/detención
- **Envío periódico**: repite el contenido actual del cuadro de envío a un intervalo definido para pruebas de estabilidad de larga duración o simulación de heartbeats de dispositivos
- **Pruebas de carga**: motor de pruebas de carga TCP/UDP de alta concurrencia integrado, consulta [Pruebas de carga TCP/UDP](/es/tcp-stress-test) y la [Guía de pruebas de carga](/es/guide/stress)

![Captura de pantalla de las pruebas de carga](../../assets/screenshots/en/screenshot_stress.png)

## Depuración MQTT

- **Cliente MQTT**: elige MQTT 5.0 (por defecto en conexiones nuevas) o 3.1.1 como versión del protocolo, integrado en el sistema de conexiones del cliente — elige MQTT al crear una conexión y rellena la dirección y el puerto del broker (1883 por defecto), el ID de cliente, el usuario y la contraseña opcionales y el Keep-alive; «Más ajustes» contiene la Sesión limpia y los ajustes de última voluntad (tema / payload / QoS / retain); el Transporte ofrece `mqtt://` (1883), `mqtts://` (8883), `ws://` (8083) y `wss://` (8084), y ws/wss añaden un campo Ruta WebSocket (por defecto `/mqtt`); las conexiones guardadas existentes siguen siendo compatibles sin migración
- **MQTT sobre TLS**: elegir `mqtts://` o `wss://` cifra la conexión tanto en 3.1.1 como en 5.0; la Verificación del certificado tiene tres modos: raíces del sistema (por defecto), CA personalizada (ruta a un archivo PEM, con selector de archivos) y verificación omitida (insegura, solo para pruebas con certificados autofirmados, el tráfico sigue cifrado); un certificado de cliente y una clave privada opcionales (PEM, proporcionados como pareja) habilitan el TLS mutuo; ALPN es opcional, separado por comas y se omite cuando está vacío; los fallos de handshake informan de una causa legible y una solución sugerida
- **MQTT 5.0**: las propiedades de conexión incluyen la caducidad de sesión (segundos, se omite cuando está vacía, 0 caduca al desconectar) y receive maximum (1-65535, se omite cuando está vacío); Clean Start reutiliza el conmutador de Sesión limpia y se fuerza cuando el ID de cliente está vacío; un CONNACK rechazado, un SUBACK fallido y un DISCONNECT iniciado por el broker muestran el código de motivo y la cadena de motivo del broker
- **Gestión de suscripciones**: añade / edita / cancela en tiempo de ejecución sin reconectar; las suscripciones se aplican por conexión y solo las entradas habilitadas se restauran tras una reconexión automática; cada suscripción tiene su propio conmutador que se ilumina solo cuando el broker la confirma (SUBACK) y se desactiva automáticamente con un motivo si falla o tras un tiempo de espera de 10 segundos (MQTT 5 distingue «no autorizado»), con el estado desactivado persistido; la lista ocupa el panel lateral y se desplaza dentro de él, muestra el tema completo al pasar el cursor y copia el tema al hacer doble clic
- **Árbol de temas y filtrado**: el panel lateral de MQTT tiene una vista «Temas» que agrupa por jerarquía `/` los temas vistos en la sesión actual y muestra recuentos de mensajes; con 20 temas o menos el árbol se abre completo; en caso contrario solo se expanden los nodos raíz; al hacer clic en una hoja se filtra el flujo de mensajes por ese tema exacto y al hacer clic en una rama se filtra por prefijo (equivalente a `path/#`), al hacer clic de nuevo o elegir «Todos los temas» se quita el filtro, y el filtro se limpia automáticamente cuando el tema seleccionado sale del límite de mensajes
- **Publicación**: define el tema, el QoS (0/1/2) y retain en el área de envío mientras el payload sigue usando el modo texto / hexadecimal; el desplegable a la derecha del campo de tema reutiliza los temas recientes de esta conexión (con QoS y retain), persistidos por conexión con hasta 20 entradas; los fallos de publicación (QoS 1/2 rechazada por el broker en MQTT 5, o un error de envío local) muestran una notificación en la esquina superior derecha con el tema de destino y el código de motivo, deduplicada a una cada 3 segundos mientras el registro sigue anotando cada entrada; pasa el cursor sobre una etiqueta de QoS para ver su semántica (como mucho una vez / al menos una vez / exactamente una vez)
- **Visualización de mensajes**: cada mensaje lleva una etiqueta de tema (los retenidos se marcan), y hacer doble clic en la etiqueta copia el tema sin procesar; el registro, la búsqueda, la exportación, el formateo JSON y las reglas de respuesta existentes funcionan como antes
- **Respuesta automática**: las respuestas se publican de vuelta en el tema en el que llegó el mensaje; el envío periódico también usa el tema de publicación actual
- **Limitaciones del protocolo**: los decodificadores y el selector de sufijo se ocultan para MQTT, y no se ofrecen pruebas de carga, tareas de envío por líneas ni tareas programadas; MQTT over WebSocket es compatible con ws:// y wss://, pero no se ofrece un cliente independiente de protocolo WebSocket, y las funciones avanzadas de 5.0 (propiedades de usuario, Will Delay, identificadores de suscripción, suscripciones compartidas, etc.) no están disponibles

Para ver los parámetros de conexión completos, la gestión de suscripciones y los límites de las funciones, consulta el [cliente MQTT](/es/mqtt-client).

## Caja de herramientas integrada

Haz clic en el icono de llave inglesa a la derecha de la barra de pestañas para abrir la caja de herramientas. Es una pestaña permanente que no se puede cerrar; los grupos se cambian a la izquierda, cada uno conserva su propia entrada y los resultados aparecen mientras escribes:

- **Convertir**: bloques separados de texto → Hex y Hex → texto
- **Checksum**: escribe bytes hexadecimales y obtén al instante XOR / Sum8 / LRC / CRC16-Modbus / CRC16-CCITT-FALSE / CRC32; consulta [Depuración Modbus TCP](/es/modbus-tcp) para el caso de uso de CRC16
- **Hash**: resúmenes MD5 / SHA-1 / SHA-224 / SHA-256 / SHA-384 / SHA-512; hashes de contraseña bcrypt / Argon2id / PBKDF2-SHA256 (sal aleatoria); resúmenes de archivos (selecciona varios algoritmos, una única lectura) y comparación de hashes (pega un hash para detectar automáticamente el algoritmo por longitud y marcar una coincidencia)
- **Tiempo**: marca de tiempo → fecha (local / UTC, detección automática de segundos y milisegundos), fecha → marca de tiempo (segundos / milisegundos, con día de la semana y tiempo relativo), compatibilidad con ISO 8601 y «Rellenar con ahora»
- **JSON**: embellecer / minificar con un respaldo JSON5 (claves sin comillas, comillas simples, comas finales, comentarios) cuando falla el análisis JSON estricto
- **Codificación**: codificación / decodificación Base64 y codificación / decodificación URL
- **Aleatorio**: UUID v4 (con o sin guiones), cadenas hexadecimales de cualquier longitud (mayúsculas opcionales), dígitos decimales, contraseñas con conjunto de caracteres personalizado (elige dígitos / minúsculas / mayúsculas / símbolos, excluye caracteres ambiguos, presets Contraseña aleatoria / Letras + dígitos), además de pares de claves SM2 y clave + IV SM4; genera de 1 a 100 valores, copia filas individualmente o todas a la vez, y los resultados se conservan hasta que hagas clic en Generar

![Captura de pantalla de la caja de herramientas: hash de archivos con varios algoritmos y comparación](../../assets/screenshots/en/screenshot_toolbox.png)

## Interfaz moderna

- **Modo oscuro**: se adapta automáticamente al tema del sistema para una experiencia nocturna cómoda
- **Gestión de múltiples pestañas**: gestiona varias conexiones a la vez, con cambio y comparación sencillos
- **Vista de mensajes por cliente**: en modo servidor, consulta los mensajes de un cliente concreto
- **Adición manual de clientes para UDP**: en modo servidor UDP, añade direcciones de cliente manualmente para enviar datos de forma proactiva a una dirección concreta
- **Barra de información plegable**: el panel de información se pliega en una barra de iconos de 28px que conserva la insignia del protocolo, el punto de estado de tres estados, los interruptores de registro y respuesta automática, edición, la lista de clientes y las suscripciones; el tooltip explica el estado, el modo plegado se recuerda y los errores aparecen en una capa superpuesta en lugar de perderse
- **Panel de información por bloques**: propiedades, tráfico y funciones se separan en filas etiquetadas, enviado / recibido / total se muestran en números grandes, una conexión activa indica también tiempo conectado y reconexiones, y los tres últimos errores permanecen visibles
- **Atajos de teclado**: `Ctrl+Enter` para enviar, `Ctrl+Tab` / `Ctrl+1..9` / `Ctrl+W` para gestionar pestañas, `Ctrl+F` para buscar mensajes, `Ctrl+N` para una conexión nueva y `Ctrl+K` para enfocar la entrada de mensajes — todos funcionan independientemente del foco actual

## Aspectos técnicos destacados

### ⚡ Rendimiento excepcional

- **Desarrollada en Rust**: abstracciones sin coste, seguridad de memoria, sin recolección de basura
- **Runtime asíncrono Tokio**: bucle de eventos de alto rendimiento basado en epoll/kqueue, compatible con conexiones concurrentes a escala de millones

### 🎨 Interfaz moderna

- **Framework GPUI**: renderizado acelerado por GPU y renderizado de texto, con una experiencia fluida a 60 fps
- **Tema adaptativo**: sigue automáticamente el modo claro/oscuro del sistema
- **Diseño adaptativo**: disposición adaptable que se ajusta a distintos tamaños de pantalla

### 🔧 Arquitectura

- **Motor de carga independiente**: capa de lógica pura sin dependencia de GPUI, fácil de reutilizar y probar; limitación de velocidad basada en token bucket para un control preciso de la tasa de envío
- **Lógica central y UI desacopladas**: los manejadores de mensajes son independientes de la capa de UI; la capa de protocolo de red y la capa de UI están claramente separadas

## Benchmarks

Durante el desarrollo, NetAssistant se sometió a pruebas de carga contra sí mismo con el motor de carga integrado, lo que ayudó a descubrir y optimizar varios cuellos de botella de rendimiento (actualizaciones de mensajes por lotes, escrituras de registro por lotes, etc.):

| Métrica | Resultado |
| ------ | ------ |
| Tiempo de arranque | < 100ms |
| Consumo de memoria | < 20MB |
| Capacidad de respuesta de la UI | renderizado a 60fps |

## Casos de uso

- **Verificación de comunicaciones para desarrolladores**: los desarrolladores de backend simulan el envío de datos de hardware antes de integrarse con él; prueban la lógica de comunicación y los formatos de datos entre cliente y servidor para verificar la corrección y robustez del servidor
- **Pruebas de dispositivos de hardware**: los ingenieros de hardware prueban sensores, controladores y otros dispositivos; los desarrolladores de sistemas embebidos verifican la implementación de la pila de protocolos de red y la eficiencia de transmisión de sistemas con recursos limitados
- **Pruebas de carga del rendimiento de servicios**: evalúa el throughput concurrente, la distribución de latencia y la estabilidad de tu propio servidor, y localiza rápidamente los cuellos de botella de rendimiento

## Páginas relacionadas

- [Descargar NetAssistant](/es/download)
- [Guía de primeros pasos](/es/guide/)
- [Preguntas frecuentes](/es/faq)
- [Registro de cambios](/es/changelog)
