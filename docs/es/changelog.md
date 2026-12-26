---
title: "Registro de cambios"
description: "Registro de cambios de NetAssistant: decodificadores TCP, descubrimiento de dispositivos por difusión UDP, pruebas de carga, interfaz multilingüe y editor hexadecimal en Windows, Linux y macOS."
---

# Registro de cambios

Todas las notas de versión oficiales se publican en la página de [GitHub Releases](https://github.com/sunjary/netassistant/releases).

## v1.6.2 <Badge type="tip" text="2026-12-26" />

Correcciones y mejoras:

- Corregido que la barra de desplazamiento de la lista de mensajes tapara las burbujas enviadas alineadas a la derecha: la lista ahora reserva su propio margen para la barra y el espaciado derecho queda equilibrado

## v1.6.1 <Badge type="tip" text="2026-12-25" />

Correcciones y mejoras:

- Corregido que los popups de selección de campos y de variables dentro de los diálogos quedaran tapados por la capa del diálogo e ignoraran los clics: ahora se muestran por encima del diálogo

## v1.6.0 <Badge type="tip" text="2026-12-21" />

- **Pipeline de visualización de mensajes**: cada conexión de recepción puede ejecutar un pequeño pipeline que convierte la trama bruta en texto legible
  - Pasos por líneas con valor principal implícito, variables `let`, argumentos con nombre y tuberías `|>`; el pipeline solo afecta a la visualización: los bytes en la red y la vista Hex no se modifican
  - 114 funciones integradas: códecs Base64 / Hex / URL / GBK / UTF-8; SM4 / AES / DES3 / ChaCha20 / RC4 en ECB / CBC / CTR / CFB / OFB / GCM con relleno PKCS#7, ceros y sin relleno; SM3 / SHA-1 / SHA-256 / SHA-512 / MD5 / HMAC / CRC16 / CRC32; compresión y descompresión zlib; lectura, escritura y combinación de rutas JSON; análisis y formato de fechas; captura con regex; condiciones y comprobación de tipos
  - La validación al guardar señala funciones desconocidas, nombres o número de argumentos incorrectos, variables sin definir y claves sin registrar, con el paso y la columna; el editor muestra el valor y el tipo de cada paso antes de guardar
- **Editor de pipelines**: editor de dos paneles con lista de funciones con búsqueda (filtros por etiqueta, doble clic para insertar, documentación integrada), pestaña de claves, vista previa paso a paso sobre el mensaje seleccionado y ventana de ayuda del lenguaje
- **Gestión de claves**: claves con nombre referenciadas como `secret.name`
  - Se guardan como texto sin formato y nunca se escriben en el pipeline; se usa el Administrador de credenciales de Windows y el Llavero de macOS cuando están disponibles y, si no, un archivo local con aviso de que no está cifrado
  - Las vistas previas muestran `***` y un pipeline no puede devolver una clave como resultado
- **Modos de visualización y estado**: la lista de mensajes alterna entre la trama bruta y el resultado del pipeline; cada mensaje lleva una insignia de éxito o error, y el error indica el paso y el motivo
- **Gráficos**: convierte los valores del pipeline en una serie temporal en vivo
  - **Ventana de gráfico**: elige x e y con expresiones del pipeline y pruébalas sobre el último mensaje recibido antes de guardar; un error se señala por eje y columna, no por paso del pipeline
  - **Selección de campos y plantillas**: se listan los campos del último mensaje recibido (hojas JSON hasta tres niveles, como máximo 20 por eje) y se insertan como `float(json_parse["a"]["b"])` con un clic; cuatro plantillas y la prueba en vivo evitan escribir ambos ejes
  - **Gráfico desde un mensaje**: el menú contextual de la burbuja permite fijar cualquier campo del mensaje como eje y
  - **Acoplado del gráfico**: permanece bajo la lista de mensajes (240px por defecto), se redimensiona arrastrando el borde superior, se restablece con doble clic y se pliega en una fila de 36px que conserva el sparkline, las estadísticas de tráfico y la insignia de fallo; el eje x muestra los últimos 50 (por defecto), 100, 500 o 2000 puntos
- **Barra lateral de conexiones**: reconstruida con una lista con búsqueda y una barra de información plegable
  - **Búsqueda**: filtra conexiones por nombre, dirección o puerto, con chips de protocolo (Todos más cada protocolo con su recuento) y un estado explícito de «sin conexiones coincidentes»
  - **Barra plegada**: el panel de información se pliega en una barra de iconos de 28px que conserva la insignia del protocolo, el punto de estado de tres estados, los interruptores de registro y respuesta automática, edición, la lista de clientes y las suscripciones; al pasar el cursor el icono explica su estado y el modo plegado se recuerda
  - **Panel de información**: propiedades, tráfico y funciones se separan en filas etiquetadas; enviado / recibido / total se muestran en números grandes, una conexión activa indica también tiempo conectado y reconexiones, y los tres últimos errores permanecen visibles
- **Enlace al changelog**: el aviso de nueva versión abre las notas de la versión en el idioma actual de la interfaz antes de instalar
- **Cobertura completa en siete idiomas**: los errores de validación y ejecución del pipeline, los errores de enlace y envío/recepción de red, las etiquetas de exportación TXT/CSV, el resumen y las cabeceras del CSV del informe de carga, y los resúmenes de reglas de respuesta y el texto de estado en línea siguen ahora el idioma de la interfaz
  - Al cambiar el idioma de la interfaz también se actualiza el marcador de posición del buscador de conexiones de la barra lateral, sin dejar el idioma anterior
  - En interfaces que no son en chino, la ventana de ayuda del pipeline usa la documentación en inglés, y las descripciones y la búsqueda del panel de funciones admiten inglés
- **Documentación**: [referencia del lenguaje](/es/pipeline-language) y un [recetario](/es/pipeline-cookbook) con 8 recetas y una introducción de cinco minutos, todo protegido por pruebas
  - También se incluyen las versiones en inglés de la [referencia del lenguaje](/pipeline-language) y el [recetario](/pipeline-cookbook); la ayuda integrada las usa en interfaces que no son en chino

Correcciones y mejoras:

- El botón del changelog en el diálogo de actualización ya no desaparece mientras se descarga manualmente
- Corregido el recorte del botón de filtro de temas MQTT y de los chips de vista del pipeline en ventanas estrechas o con nombres largos: la cabecera se ajusta en varias líneas, los chips se truncan con puntos suspensivos y muestran el nombre completo al pasar el cursor
- El renderizado se actualiza a gpui-kit 1.1 y recupera el backend gpui-fast, corrigiendo las caídas de fotogramas en Windows

## v1.5.2 <Badge type="tip" text="2026-12-05" />

- **MQTT sobre WebSocket y selector de esquema**: las conexiones MQTT pueden usar WebSocket, elegido desde un nuevo selector de esquema en el diálogo de conexión
  - **Cuatro esquemas**: `mqtt://` (1883), `mqtts://` (8883), `ws://` (8083) y `wss://` (8084); al elegir uno se rellena su puerto predeterminado
  - **Ruta WebSocket**: `ws://` y `wss://` muestran un campo de ruta (predeterminada `/mqtt`); se añade la `/` inicial si falta y se conservan las query strings
  - **TLS sin cambios**: `wss://` reutiliza los mismos modos de raíces del sistema / CA personalizada / omitir verificación y la autenticación mutua que `mqtts://`
  - Las conexiones guardadas siguen usando TCP y no requieren migración
- **Árbol de temas y filtros de MQTT**: el panel lateral alterna entre Suscripciones y Temas, con su recuento
  - Los temas vistos en la sesión actual se agrupan por jerarquía `/`, con el número de mensajes en cada nodo
  - Con 20 temas o menos el árbol se abre completo; por encima solo se expanden los nodos raíz y la flecha abre un nivel cada vez
  - Clic en una hoja filtra por ese tema exacto, clic en una rama filtra por el prefijo (`path/#`); volver a pulsar o elegir Todos los temas lo cancela, y el filtro se restablece solo si el tema seleccionado sale del límite de mensajes
  - El árbol refleja lo recibido y publicado en la sesión actual, no un escaneo completo de temas retenidos del broker
- **Coincidencias resaltadas en las burbujas**: además del resaltado de la fila actual, el texto coincidente se resalta dentro de cada mensaje, hasta 200 coincidencias por mensaje
- **Actualizaciones automáticas en la aplicación**
  - Al iniciar se consulta el manifiesto de actualización (las compilaciones de desarrollo lo omiten) y el paquete se descarga en segundo plano con progreso
  - Las descargas se validan con el SHA-256 del manifiesto y solo se aceptan URL https bajo github.com, objects.githubusercontent.com, release-assets.githubusercontent.com y codeload.github.com
  - La actualización se instala al salir, o de inmediato con Reiniciar y actualizar
  - Cubre Windows x64, macOS universal y Linux x86_64 AppImage; otras plataformas recurren a la descarga manual
  - Un comprobante escrito antes de instalar informa al siguiente inicio «Actualizado a vX» o «La última actualización no se completó»
- **Siete idiomas de interfaz**: 日本語, Deutsch, Русский, Português (Brasil) y Español se suman a chino e inglés; la selección del menú de idioma se guarda

## v1.5.1 <Badge type="tip" text="2026-11-23" />

- **Generación de datos aleatorios**: la caja de herramientas incorpora un grupo Aleatorio para UUID, cadenas aleatorias y claves criptográficas nacionales chinas
  - **UUID / cadenas**: UUID v4 en la forma estándar de 36 caracteres o en la forma de 32 caracteres sin guiones; cadenas hexadecimales (mayúsculas opcionales) y dígitos decimales de 1 a 1024 caracteres; un conjunto de caracteres personalizado elegido con casillas (dígitos / minúsculas / mayúsculas / símbolos) con exclusión de caracteres ambiguos y presets Contraseña aleatoria / Letras + dígitos
  - **Claves SM2 / SM4**: SM2 genera una clave privada (64 caracteres hex) y una clave pública SEC1 sin comprimir (130 caracteres hex, que empieza por 04); SM4 genera una clave y un IV de 16 bytes (32 caracteres hex cada uno)
  - **Lotes y copia**: genera de 1 a 100 valores a la vez y luego copia filas individualmente o todas a la vez; los resultados se conservan y solo se actualizan cuando haces clic en Generar, mientras que cambiar cualquier parámetro borra el resultado anterior
  - Todo usa el CSPRNG del sistema operativo con muestreo por rechazo para evitar el sesgo por módulo; la generación es totalmente offline y nunca escribe en disco
- **Nombres, cambio de nombre y duplicación de conexiones**: los diálogos de creación y edición aceptan un nombre opcional; la lista de conexiones y el título de la pestaña muestran el nombre (la lista muestra `name @ host:port [PROTOCOL]` con puntos suspensivos y una información emergente con el nombre completo); el menú contextual añade «Renombrar conexión» (déjalo vacío para mostrar solo la dirección) y «Duplicar conexión» (rellena previamente la configuración de origen en una conexión nueva, con un ID de cliente nuevo para MQTT para que dos clientes nunca se expulsen mutuamente del mismo broker); el panel de información ahora muestra el nombre de usuario
- **Conmutador por suscripción para MQTT**: cada suscripción se puede activar o desactivar individualmente; se ilumina solo cuando el broker la confirma (SUBACK), y un fallo o un tiempo de espera de 10 segundos desactiva esa entrada con el tema en el mensaje; el estado desactivado se conserva y solo las entradas habilitadas se restauran tras reconectar; en una sesión persistente, una cancelación sin conexión te pide conectarte primero
- **Avisos de fallo de publicación MQTT**: cuando el broker rechaza una publicación QoS 1/2 en MQTT 5, o falla un envío local con cualquier versión del protocolo, una notificación en la esquina superior derecha indica el tema de destino y el código de motivo (MQTT 5 distingue casos como «no autorizado»); las notificaciones idénticas se muestran una vez cada 3 segundos mientras el registro de mensajes sigue anotando cada entrada
- **Las conexiones nuevas usan MQTT 5.0 por defecto**: la versión del protocolo ahora es 5.0 por defecto en las conexiones nuevas, mientras que las configuraciones existentes conservan su versión guardada
- Al pasar el cursor sobre una etiqueta de QoS se muestra su semántica (como mucho una vez / al menos una vez / exactamente una vez), y las filas de la lista de conexiones muestran la etiqueta completa al pasar el cursor

Correcciones y mejoras:

- Las escrituras de configuración ahora son atómicas (archivo temporal + `sync_all` + `rename`) y la geometría de la ventana se ha movido a su propio archivo, de modo que un fallo ya no puede dejar una configuración a medio escribir ni permitir que dos instantáneas en memoria se sobrescriban entre sí
- Las notificaciones de fallo de suscripción y publicación ahora incluyen el tema y están deduplicadas, de modo que las tareas de envío o los rechazos por ACL ya no inundan el área de notificaciones

## v1.5.0 <Badge type="tip" text="2026-11-15" />

- **MQTT sobre TLS**: las conexiones MQTT ahora pueden usar TLS (disponible tanto para 3.1.1 como para 5.0), configurado en la sección MQTT del diálogo de creación / edición de conexión
  - **Tres modos de verificación**: raíces del sistema (por defecto), CA personalizada (ruta a un archivo PEM, con selector de archivos) o verificación omitida (insegura, solo para depuración con certificados autofirmados: el tráfico sigue cifrado)
  - **TLS mutuo**: certificado de cliente y clave privada opcionales (PEM, PKCS#8 / PKCS#1 / SEC1), proporcionados como pareja
  - **ALPN**: opcional y separado por comas, se omite cuando está vacío; la mayoría de los brokers no lo necesitan, solo determinados gateways o balanceadores de carga
  - **Fallos de handshake legibles**: los certificados caducados, los nombres de host que no coinciden y las cadenas no confiables informan de la causa concreta y una solución sugerida en lugar de un código de error sin procesar
  - Solo se guardan las rutas de los archivos de certificado, nunca el contenido PEM, de modo que las configuraciones se pueden exportar o compartir de forma segura; TLS se aplica tanto a 3.1.1 como a 5.0
- **MQTT 5.0**: un nuevo cliente MQTT 5.0 (basado en rumqttc v5) junto al cliente 3.1.1, seleccionable por conexión
  - **Versión del protocolo**: un nuevo selector ofrece 3.1.1 o 5.0; las configuraciones existentes se mantienen en 3.1.1 con un comportamiento sin cambios
  - **Propiedades de conexión de 5.0**: Session Expiry (segundos; déjalo vacío para omitirla, 0 caduca al desconectar) y Receive Maximum (1-65535; déjalo vacío para omitirlo)
  - **Clean Start**: sigue el conmutador de Sesión limpia y se fuerza cuando el ID de cliente está vacío para que los brokers no rechacen un ID vacío con una sesión persistente
  - **Códigos de motivo legibles**: los rechazos de CONNACK, los fallos de SUBACK y los DISCONNECT iniciados por el broker muestran el código de motivo junto con la cadena de motivo del broker
  - La gestión de suscripciones, la publicación (QoS / retain), la última voluntad, el registro de mensajes, la respuesta automática y la restauración de suscripciones tras reconectar se comportan igual que con 3.1.1

Correcciones y mejoras:

- La ruta de recepción de MQTT omite una copia de trama completa, reduciendo el coste de CPU y memoria para payloads grandes
- El instalador ahora requiere Windows 10 versión 1709 (Build 16299) o posterior y muestra un mensaje claro en sistemas no compatibles como Windows Server 2016, en lugar de instalar una aplicación que no puede arrancar

## v1.4.2 <Badge type="tip" text="2026-11-10" />

- **Importación / exportación de reglas de respuesta**: exporta las reglas de respuesta de una conexión como archivo de paquete de reglas, o importa un paquete en la conexión actual; la importación admite combinar o sobrescribir, lo que facilita mover reglas entre máquinas
- **Copiar reglas de respuesta a otra conexión**: copia las reglas de la conexión actual a otras conexiones con un clic en lugar de reconstruirlas una a una; útil cuando varias conexiones comparten la misma lógica de respuesta

## v1.4.1 <Badge type="tip" text="2026-10-31" />

- **La barra de desplazamiento llega al último mensaje**: corregido un problema por el que arrastrar la barra de desplazamiento hasta abajo seguía deteniéndose a mitad del historial cuando las alturas de las burbujas superaban la altura de fila estimada (JSON de varias líneas, payloads largos), dejando los mensajes más recientes inaccesibles — ahora el control ancla el último mensaje en la parte inferior de la pista sin cambiar el conmutador de desplazamiento automático
- **Lista de suscripciones de MQTT**: la vista general de suscripciones ahora ocupa el alto restante del panel lateral (como la lista de «conexiones de clientes» del servidor) y se desplaza dentro del cuadro en lugar de agrandar el panel; al pasar el cursor se abre una tarjeta sobre la fila con el tema completo (los temas largos se truncan en línea y la información emergente ya no queda recortada por el contenedor de desplazamiento), y al hacer doble clic se copia el tema
- **Burbujas de mensaje más anchas**: las burbujas ahora ocupan hasta el 75% del área de mensajes en lugar de un ancho fijo, por lo que los payloads largos y el JSON de varias líneas se ajustan menos
- **Confirmación de copia**: hacer doble clic en una dirección de origen `ip:port` o en un tema MQTT ahora muestra un aviso de «copiado al portapapeles» en la esquina superior derecha
- **Los menús contextuales permanecen a la vista**: los menús contextuales de las filas de conexión y de suscripción ahora usan el componente de menú compartido y permanecen dentro de la ventana; el panel de favoritos se limita a los límites de la ventana para que ya no quede recortado en los bordes
- Las indicaciones de reconexión y «resuscrito tras reconectar» ahora se muestran en un color de éxito y desaparecen a los 5 segundos en lugar de quedarse en rojo; las indicaciones obsoletas también se borran cuando una conexión se establece, se cierra, empieza a escuchar o da error

## v1.4.0 <Badge type="tip" text="2026-10-24" />

- **Cliente MQTT**: un nuevo cliente MQTT 3.1.1 (basado en rumqttc) que reutiliza por completo el flujo de depuración existente
  - **Ajustes de conexión**: crea/edita conexiones con el protocolo MQTT, configurando la dirección y el puerto del broker (1883 por defecto), el ID de cliente, el usuario/contraseña, el Keep-alive, la Sesión limpia y un mensaje de última voluntad (tema / payload / QoS / retain)
  - **Gestión de suscripciones**: añade / edita / cancela en tiempo de ejecución sin reconectar; las suscripciones se aplican por conexión y se restauran automáticamente tras una reconexión automática
  - **Publicación**: el área de envío admite tema, QoS 0/1/2 y retain mientras el payload sigue usando el modo texto / hexadecimal; el desplegable a la derecha del campo de tema reutiliza los temas recientes de esta conexión (con QoS / retain), persistidos por conexión con hasta 20 entradas
  - **Mensajes y respuesta automática**: los mensajes muestran una etiqueta de tema (los retenidos se marcan aparte), y hacer doble clic en ella copia el tema sin procesar; las respuestas automáticas se publican de vuelta en el tema en el que llegó el mensaje; el envío periódico usa el tema de publicación actual
  - **Limitaciones del protocolo**: los decodificadores y el selector de sufijo se ocultan para MQTT, y no se ofrecen pruebas de carga, tareas de envío por líneas ni tareas programadas; la primera versión no admite TLS, MQTT 5.0 ni MQTT over WebSocket
- **Caja de herramientas integrada**: ábrela desde el icono de llave inglesa a la derecha de la barra de pestañas — una pestaña de herramientas permanente con los grupos Convertir / Checksum / Hash / Tiempo / JSON / Codificación; cada grupo conserva su propia entrada, los resultados aparecen mientras escribes y cada fila de resultado tiene un botón de copia
  - **Convertir**: bloques separados de texto → Hex y Hex → texto
  - **Checksum**: XOR, Sum8, LRC, CRC16-Modbus, CRC16-CCITT-FALSE y CRC32
  - **Hash**: MD5 / SHA-1 / SHA-224 / SHA-256 / SHA-384 / SHA-512; hashes de contraseña bcrypt / Argon2id / PBKDF2-SHA256 (sal aleatoria); resúmenes de archivos (varios algoritmos, una única lectura) y comparación de hashes (detecta automáticamente el algoritmo por longitud y marca una coincidencia)
  - **Tiempo**: conversión bidireccional marca de tiempo ⇄ fecha (segundos / milisegundos, local / UTC, ISO 8601, día de la semana y tiempo relativo)
  - **JSON**: embellecer / minificar con un respaldo JSON5 cuando falla el análisis JSON estricto
  - **Codificación**: codificación/decodificación Base64 y URL
- **Texto de mensaje seleccionable con herramientas contextuales**: arrastra para seleccionar, haz doble clic en una palabra o triple clic en una línea de una burbuja y copia con `Ctrl/Cmd+C`; el menú contextual copia la selección o el mensaje completo y ejecuta la conversión texto ⇄ Hex o seis algoritmos de checksum sobre la selección (o el mensaje completo); el resaltado de la selección sigue al ratón en vivo y se lee con claridad en temas claros
- **Condiciones de campos JSON en las reglas de respuesta**: un nuevo predicado de campo JSON admite rutas como `data.items[0].temp` con `== / != / > / >= / < / <= / contains / exists`; las variables de mensaje incorporan `${rx.json:path}`
- **Interacción con la lista de mensajes**: las burbujas de mensaje se animan al aparecer, la lista sigue la cola con más suavidad y el control de la barra de desplazamiento es más estable; hacer doble clic en una dirección de origen copia `ip:port` (en MQTT, hacer doble clic en la etiqueta del tema copia el tema)
- **Rendimiento**: `TCP_NODELAY` está habilitado para clientes y servidores TCP y conexiones de carga; el volcado de respaldo de media trama baja de 50ms a 10ms, reduciendo los picos de RTT en las pruebas de carga de ida y vuelta; gpui-kit actualizado a 0.8 con gpui-fast habilitado

Correcciones y mejoras:

- Los archivos de configuración ilegibles ya no provocan pánico, y las configuraciones de conexión no reconocidas se conservan para evitar la pérdida de datos
- Los formularios de creación/edición de conexión ofrecen validación instantánea y se ha corregido el análisis de direcciones UDP
- El búfer de recepción UDP se eleva a 64 KiB, corrigiendo que los datagramas de más de 1024 bytes se truncaran o mataran el bucle de lectura; los datagramas de más de 65507 bytes se rechazan con un mensaje claro antes de enviarlos, y los fallos de envío ahora muestran una confirmación explícita
- Corregidas las escrituras obsoletas de resultados de hash de la caja de herramientas y el bloqueo del hilo principal por el hashing de contraseñas (KDF)

## v1.3.0 <Badge type="tip" text="2026-10-09" />

- **Reglas de respuesta personalizadas**: la antigua «respuesta automática» fija es ahora un motor de reglas — cada regla es una condición de coincidencia más una acción de respuesta, que hace coincidir las tramas entrantes y responde automáticamente
  - **Condiciones de coincidencia**: anidamiento arbitrario de «todas / alguna / ninguna», además de una serie de predicados atómicos — contiene bytes, exacto fijo, fijo enmascarado, prefijo + rango de longitud (con restricciones de posición opcionales), rango de longitud de trama, byte en desplazamiento, entero en desplazamiento, sufijo, regex, dirección de origen (con CIDR permitido), valor de campo y validación de checksum
  - **Acción de respuesta**: el contenido puede usar variables de trama recibida `${rx.*}` y variables generales; cada regla puede definir su propia codificación (Sin procesar / añadir LF / añadir CRLF / heredar de la conexión) — elige «Sin procesar» para protocolos binarios para que no se añada salto de línea y el checksum siga siendo válido
  - **Aplicación por conexión**: una regla solo se aplica a su propia conexión, y el conmutador «Respuesta automática» de la página de la conexión es la puerta maestra de esa conexión; admite activación/desactivación, duplicación, reordenación por arrastre (de arriba a abajo, gana la primera coincidencia), recuentos de activación y reinicio
  - **Ejecución de prueba en línea**: introduce una trama de prueba en el editor para ver al instante si coincide, la primera condición no cumplida, la respuesta generada y las variables de trama recibida que usa
  - El contenido antiguo de respuesta automática fija se puede migrar a una regla equivalente con un clic
- **Variables de mensaje**: el cuadro de envío, las tareas programadas y las reglas de respuesta admiten variables — además de las existentes `${seq}` / `${timestamp}` / `${uuid}` / `${random:min:max}`, nuevas variables de trama recibida `${rx.*}` (`raw` / `hex` / `ascii` / `base64` y accesores enteros como `u8` / `u16be` / `i32le`), checksums generados en el momento del envío (`${crc16modbus:off:len}` y otros) y `${= expresión }`; en modo Hex las variables numéricas se convierten automáticamente a hexadecimal
- **Tareas de envío (línea por línea)**: importa un archivo o pega varias líneas para enviarlas una por línea, con un intervalo por línea, repetición y un número máximo de rondas; el panel de tareas muestra el progreso en vivo y admite pausa / reanudación / detención / eliminación
- **Tareas programadas (heartbeat)**: cada conexión admite una tarea programada que repite un único mensaje a un intervalo fijo, con la opción de iniciarse automáticamente con la conexión; visible en el panel de tareas, con un intervalo que puedes editar y aplicar de inmediato
- **Carácter final (LF / CRLF)**: un nuevo selector de «Sufijo» en el área de envío (Ninguno / LF / CRLF) se aplica a cada mensaje saliente, y también a las tareas de envío por líneas y a la respuesta automática; la configuración de la prueba de carga tiene su propia opción «Trailer» (Heredar / Ninguno / LF / CRLF) que se añade a cada paquete al enviar, donde «Heredar» sigue el ajuste de sufijo del panel de mensajes
- **Menú contextual de entrada hexadecimal**: añadidos cortar / copiar / pegar / seleccionar todo, además de herramientas de checksum que calculan XOR, Sum8, Modbus LRC, CRC16-Modbus, CRC16-CCITT-FALSE y CRC32 directamente sobre la entrada
- **Paquete deb para Linux**: nuevo empaquetado deb para x86_64 y ARM64 — Debian/Ubuntu y derivados pueden instalar con `sudo apt install ./netassistant-*.deb`, que resuelve las dependencias automáticamente

Correcciones y mejoras:

- Dependencias migradas a gpui-kit

## v1.2.0 <Badge type="tip" text="2026-09-23" />

- **Atajos de teclado**: nuevos atajos a nivel de aplicación — `Ctrl+Enter` para enviar, `Ctrl+Tab` / `Ctrl+Shift+Tab` y `Ctrl+PageDown/PageUp` para recorrer pestañas, `Ctrl+1..9` para saltar a una pestaña, `Ctrl+W` para cerrar una pestaña, `Ctrl+N` para una conexión nueva, `Ctrl+K` para enfocar la entrada de mensajes, `Ctrl+F` para la búsqueda de mensajes; funcionan tanto si el foco está en una entrada como en un espacio vacío
- **Búsqueda de mensajes**: abre una ventana de búsqueda no modal desde la lupa de la barra de herramientas o con `Ctrl+F`, con un contador de coincidencias `i/n` en vivo; salta en bucle con `Enter` / `Shift+Enter` o los botones arriba/abajo, con la fila coincidente resaltada y desplazada a la vista; `Esc` la cierra, y al saltar se desactiva el desplazamiento automático para mantener la posición estable
- **Conversión ASCII ↔ Hex**: al alternar entre modo texto y hexadecimal se convierte el contenido como UTF-8; «Convertir a Hex / Convertir a texto» del menú contextual muestra el resultado en una ventana de solo lectura con un botón de copia sin reescribir la entrada; los bytes no imprimibles se escapan como `\n` `\r` `\t` `\\` y `\xNN`, de modo que `Hex → Texto → Hex` es byte a byte; la salida hex es siempre en mayúsculas
- **Origen de datos desde archivo**: el botón «Abrir archivo» de la barra de herramientas carga un archivo local en el cuadro de envío, con selección de codificación UTF-8 / GBK / ANSI, vista previa del contenido, tamaño de archivo legible y un límite de 1 MiB; el modo hexadecimal importa los bytes sin procesar, y el contenido demasiado grande recurre a la edición de texto
- **Límite de mensajes (conservar los últimos N)**: un nuevo campo numérico junto al desplazamiento automático (por defecto 10000, `0` = ilimitado) descarta los mensajes más antiguos una vez superado para acotar el uso de memoria; está vinculado al desplazamiento automático — desactivarlo lo pone en `0` y detiene el descarte, y volver a activarlo restaura el valor anterior. Con el descarte desactivado (`0` o desplazamiento automático apagado) los mensajes siguen acumulándose, por lo que la memoria crece con tráfico intenso o de larga duración; borrar los mensajes o reducir el límite descarta el exceso de inmediato y reduce la memoria

Correcciones y mejoras:

- Los recursos de red y las suscripciones ahora se limpian al cerrar una pestaña, evitando fugas
- Corregido el cursor que se reiniciaba y una nueva línea sobrante que quedaba tras enviar con `Ctrl+Enter` en la entrada de varias líneas
- Las pestañas ahora se ordenan por hora de apertura; actualizaciones de dependencias (reqwest 0.13 y otras, los certificados raíz TLS ahora vienen del almacén del sistema)

## v1.1.2 <Badge type="tip" text="2026-09-17" />

- **Instalador para Windows**: nuevo instalador oficial de Inno Setup (`netassistant-windows-x86_64-setup.exe`) que crea accesos directos en el menú Inicio y el escritorio automáticamente, y admite instalación y actualización automática con winget
- **Rendimiento de las pruebas de carga**: separados los eventos de red de los eventos de UI y procesados por lotes, manteniendo sincronizada la lista de mensajes del servidor durante flujos intensos y reduciendo el uso de memoria y la fluidez de la UI
- **Optimización de la ruta TCP/UDP**: rehacido el flujo de envío/recepción y decodificación para mejorar el throughput y la estabilidad

## v1.1.1 <Badge type="tip" text="2026-09-13" />

- **Vinculación de dirección/puerto local del cliente**: especifica la IP local y el puerto local en «Más ajustes» al crear/editar una conexión, para configuraciones con varias NIC o interlocutores que filtran por dirección de origen; el endpoint local efectivo se muestra en el panel de información una vez conectado
- **Refactorización de la escucha TCP**: rehacida la implementación de escucha TCP y corregidos problemas de recepción de mensajes TCP
- Mejoras de rendimiento: volcado de registros por lotes, recálculo perezoso de la visualización de mensajes, histograma de latencia de carga y editor HEX más rápidos
- Corregida la fuga de sockets UDP al detener y la notificación de errores de vinculación de puerto

## v1.1.0 <Badge type="tip" text="2026-08-31" />

- **Interfaz multilingüe (i18n)**: compatibilidad con varios idiomas basada en rust-i18n, con internacionalización completa de los textos de UI, diálogos y paneles
- **Editor HEX**: nuevo editor hexadecimal con vistas duales hex/texto para editar payloads
- **Panel de carga**: panel desplazable e interacciones de diálogo mejoradas

## v1.0.1 <Badge type="tip" text="2026-08-25" />

- **Plantillas de variables en las configuraciones de carga**: inserta variables dinámicas en los payloads de los mensajes
- Corregido un problema de lentitud de la UI en las pruebas de carga
- **Compilación AppImage para Linux**: corregidos los problemas de dependencias de AppRun / GTK, distribución AppImage para Linux

## v1.0.0 <Badge type="tip" text="2026-08-13" />

Primera versión estable. Capacidades principales:

- Cliente y servidor TCP/UDP con pila dual IPv4/IPv6
- Cuatro decodificadores TCP (sin procesar / delimitado por líneas / prefijo de longitud / JSON) que resuelven los paquetes pegados
- Registro de mensajes tipo chat con favoritos, notas y búsqueda por palabra clave
- Exportación de mensajes (TXT/JSON/CSV) y registro en tiempo real
- Respuesta automática y envío periódico
- Visualización inteligente de respuestas de difusión UDP para depurar el descubrimiento de dispositivos IoT
- Motor de carga TCP/UDP de alta concurrencia integrado (QPS, percentiles de latencia, desglose de fallos, informes CSV)
- Modo oscuro, múltiples pestañas, interfaz multilingüe
- Editor HEX

Novedades destacadas de esta versión:

- **Pruebas de carga TCP/UDP**: nuevo motor de carga, diálogo de configuración y panel de carga
- Optimizaciones del decodificador TCP y del decodificador JSON
- Renderizado de la lista de mensajes optimizado con menor uso de memoria
- Corregidos problemas como la salida anormal de la aplicación

## v0.9.1 <Badge type="tip" text="2026-08-07" />

- Pulido general de la UI: ajustes de color del tema y cambios en los niveles de registro

## v0.9.0 <Badge type="tip" text="2026-08-02" />

- **Edición de conexiones**: edita configuraciones de conexión guardadas existentes
- **Formateo JSON**: visualización embellecida de JSON para el contenido de los mensajes
- Fuente monoespaciada en el área de mensajes, más fácil de leer
- Actualizada la versión del framework GPUI

## v0.8.0 <Badge type="tip" text="2026-07-22" />

- **Resaltado de origen inesperado**: cuando el servidor UDP recibe respuestas, las direcciones de origen inesperadas se resaltan para detectar remitentes anómalos
- **Adición manual de clientes**: añade direcciones de cliente manualmente en modo servidor UDP

## v0.7.1 <Badge type="tip" text="2026-07-21" />

- Corregido el problema de filtrado de direcciones de origen del cliente UDP para recibir correctamente las respuestas de difusión

## v0.7.0 <Badge type="tip" text="2026-07-15" />

- **Exportación de mensajes**: exporta el historial de mensajes (TXT/JSON/CSV) con registro en tiempo real a archivo

## v0.6.1 <Badge type="tip" text="2026-06-05" />

- Corregido el arrastre de la ventana en GNOME (cambiado al componente TitleBar)

## v0.6.0 <Badge type="tip" text="2026-05-20" />

- **Favoritos de mensajes**: guarda en favoritos los mensajes de uso frecuente con notas para reutilizarlos rápidamente

## v0.5.1 <Badge type="tip" text="2026-05-11" />

- Corregido que las conexiones no se cerraran correctamente al desconectar

## v0.5.0 <Badge type="tip" text="2026-03-15" />

- **Reescritura de la lista de mensajes**: reconstruidas la lista de mensajes y la barra de desplazamiento sobre GPUI List para un desplazamiento más fluido en listas largas
- Soporte de compilación para Ubuntu 22

## v0.4.5 <Badge type="tip" text="2026-03-10" />

- **Compatibilidad con IPv6**: las conexiones TCP/UDP ahora admiten IPv6
- **Envío de mensajes desde el servidor**: los servidores TCP/UDP pueden enviar mensajes de forma proactiva a los clientes
- **Opción de desplazamiento automático**: el desplazamiento automático de la lista de mensajes ahora es configurable
- Versión actual mostrada en la UI

## v0.4.4 <Badge type="tip" text="2026-03-01" />

- Corregidos problemas de envío de mensajes y mejorada la disposición adaptativa de la UI
- Cambiado a `smol::channel` para evitar la lentitud de la UI con gran carga de mensajes

## v0.4.3 <Badge type="tip" text="2026-02-16" />

- **Sistema de decodificadores TCP mejorado**: nuevo diálogo de selección de decodificador con varias opciones de decodificación
- Corregidos problemas de actualización de mensajes en tiempo real y del tema

## v0.4.2 <Badge type="tip" text="2026-02-12" />

- **Copiar / borrar mensajes**: copia un solo mensaje o borra toda la lista a la vez
- **Respuesta automática hexadecimal**: la respuesta automática ahora admite contenido hexadecimal
- Añadida una barra de desplazamiento a la lista de mensajes; rehacidas la UI de red de conexiones y el emisor de mensajes
- Actualizaciones de tema y color

## v0.4.1 <Badge type="tip" text="2026-01-31" />

- Corregido que el receptor TCP dividiera un único mensaje en varios mensajes
- Corregidos problemas del modo oscuro; el flujo de publicación ahora incluye el registro de commits

## v0.4.0 <Badge type="tip" text="2026-01-27" />

- **Modo oscuro**: cambio de tema claro/oscuro
- Corregida la compilación de macOS

## v0.3.0 <Badge type="tip" text="2026-01-20" />

- Corregida la discordancia entre conexión y pestaña introduciendo IDs de conexión; admitidas pestañas de varias líneas

## v0.2.0 <Badge type="tip" text="2026-01-20" />

- Corregido que las conexiones no se cerraran al cerrar una pestaña

## v0.1.0 <Badge type="tip" text="2026-01-20" />

- Primera versión pública: cliente y servidor TCP/UDP, múltiples pestañas, configuraciones de conexión persistentes, respuesta automática

## Hoja de ruta

- [x] Interfaz multilingüe (v1.1.0)
- [x] Origen de datos desde archivo (v1.2.0)
- [ ] Depuración SSE
- [ ] Más códecs de formatos de datos
- [x] MQTT sobre WebSocket (v1.5.2)
- [x] Pipeline de visualización de mensajes y gráficos (v1.6.0)
- [ ] Cliente independiente del protocolo WebSocket
