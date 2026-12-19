---
title: Referencia del lenguaje de pipeline de visualización de mensajes - NetAssistant
description: "Sintaxis, tipos de valores, las 114 funciones integradas, referencias de claves y semántica de gráficos del pipeline de visualización de mensajes de NetAssistant."
---

# Referencia del lenguaje de pipelines de visualización de mensajes

Este documento es el **contrato de capacidades del lenguaje de pipelines** y se corresponde uno a uno con `src/pipeline/registry.rs`:
las funciones registradas en el registro deben aparecer en este archivo (hay una prueba de guarda, `doc_covers_all_functions`),
y las funciones listadas aquí deben estar implementadas en el registro (de lo contrario, la validación al guardar informa de «función desconocida»).

¿Es tu primera vez? Te recomendamos empezar por [Primeros pasos y recetas](pipeline-cookbook.md) y crear tu primer gráfico a partir de un mensaje real.

**Versión aplicable**: desde v1.6.0. Cada función y cada accesor de trama recibida indica la versión inicial
`(desde vX.Y.Z)`, es decir, desde qué versión está disponible la capacidad; al añadir una función hay que añadir también su entrada
y escribir el número de versión de publicación correspondiente (consulta `skills/seo-docs/SKILL.md`).

**Versión en línea**: <https://netassistant.trydo.top/zh/pipeline-language> (la «Ayuda de sintaxis» de la aplicación
muestra este mismo archivo, que se distribuye con el instalador y funciona sin conexión).

Ubicaciones de uso:

- la «Vista de datos» de la lista de mensajes (descifrar / analizar / extraer valor / dar formato)
- las expresiones de eje horizontal y eje vertical del diálogo de gráficos

La trama original es siempre la única fuente de verdad; la salida del pipeline es solo una vista derivada que puedes descartar y recalcular
cuando quieras. Los registros, la exportación, la búsqueda, los favoritos y las reglas de respuesta se basan en los bytes originales y
no se ven afectados por el pipeline.

## 1. Pasos y sintaxis

Una línea por paso; `steps` es un arreglo de cadenas. Se ignoran las líneas vacías y las que empiezan por `#` o `//`.

```
let nombre = expresión   vincula una variable, el valor principal no cambia
set("/a/b", expresión)   escribe en el valor principal (debe ser JSON; el texto se intenta analizar primero)
expresión                el resultado de la evaluación pasa a ser el nuevo valor principal
```

Las expresiones admiten:

- literales: enteros (incluidos `0x1F`, `0b1010`), decimales, cadenas (comillas simples o dobles, con `\n`, `\x41`), `true`, `false`, `null`
- variables: `self` (el valor principal actual), los nombres vinculados con `let`, `secret.nombre` (clave), `rx.received_at`, `rx.len`, `rx.data`
- llamadas a funciones: argumentos posicionales y con nombre, por ejemplo `aes_decrypt(key: hex_decode(secret.device_key), mode: "cbc")`
- índices: `split(self, ",")[1]`; funciona con arreglos y objetos JSON, con texto y con bytes
- tubería: `valor |> función(argumentos)`; el valor de la izquierda pasa automáticamente a ser el primer argumento; el primer argumento de
  `get` / `set` / `del` / `has` es una ruta JSON, y en la forma de tubería el valor de la izquierda actúa como «objeto consultado»: `json_parse |> get("/a")`
- operaciones: `+ - * / %`, comparación, `&& || !`, ternario `? :`, paréntesis; `+` concatena **texto**
  y une **bytes** de extremo a extremo (`hex_decode(secret.mk) + hex_decode(factor)` = `MK‖factor`)

Ejemplo (un dispositivo informa: el paquete Base64 contiene un cifrado AES-CBC de una sola capa, que al descifrarse es JSON; después se añade una columna con la latencia de almacenamiento):

```
# Una línea completa que empieza por # o // es un comentario
base64_decode
aes_decrypt(key: hex_decode(secret.device_key), mode: "cbc", iv_hex: "000102030405060708090a0b0c0d0e0f", padding: "pkcs7")
json_parse
let t = get("/ts")
let delay = seconds_between(rx.received_at, parse_time(t, "%Y-%m-%d %H:%M:%S"))
set("/delay_s", delay)
```

## 2. Tipos de valor

El tipo del valor principal cambia según el paso; no se fuerza a JSON:

| Tipo | Descripción | Origen típico |
|---|---|---|
| `bytes` | bytes originales | inicio del pipeline, resultado de descifrado/decodificación |
| `secret` | texto original de la clave (sensible) | `secret.nombre`; usa `hex_decode` para pasarlo a bytes |
| `text` | texto UTF-8 | `base64_decode`, `decode_charset`, `time_format` |
| `json` | JSON estructurado | `json_parse`, `get`, `set`, `jwt_decode` |
| `number` | valor numérico (f64) | lectura binaria, aritmética, diferencia de tiempo |

Funciones de conversión (en ambos sentidos): `json_parse`, `json_stringify`, `text_of`, `bytes_of`, `json_wrap`, `typeof`.

## 3. Accesores de la trama recibida

| Nombre | Descripción |
|---|---|
| `rx.received_at` | instante de recepción (segundos epoch; sirve para diferencias de tiempo y para el eje horizontal de gráficos) (desde v1.6.0) |
| `rx.len` | número de bytes de la trama original (desde v1.6.0) |
| `rx.data` | bytes de la trama original (desde v1.6.0) |
| `rx.u8(offset)` / `rx.i8(offset)` | 8 bits en el desplazamiento indicado (desde v1.6.0) |
| `rx.u16be(offset)` / `rx.u16le(offset)` | 16 bits (big-endian/little-endian) (desde v1.6.0) |
| `rx.i16be(offset)` / `rx.i16le(offset)` | 16 bits con signo (desde v1.6.0) |
| `rx.u32be(offset)` / `rx.u32le(offset)` | 32 bits (desde v1.6.0) |
| `rx.i32be(offset)` / `rx.i32le(offset)` | 32 bits con signo (desde v1.6.0) |
| `rx.u64be(offset)` / `rx.u64le(offset)` | 64 bits (desde v1.6.0) |
| `rx.i64be(offset)` / `rx.i64le(offset)` | 64 bits con signo (desde v1.6.0) |
| `rx.f32be(offset)` / `rx.f32le(offset)` | coma flotante de 32 bits (desde v1.6.0) |
| `rx.f64be(offset)` / `rx.f64le(offset)` | coma flotante de 64 bits (desde v1.6.0) |
| `rx.bit(index)` | un bit concreto (0/1) (desde v1.6.0) |
| `rx.bits(start, width)` | campo de bits (desde v1.6.0) |

Las lecturas binarias siempre leen los bytes originales de `rx`, nunca la cadena hexadecimal mostrada (la proyección de visualización es derivada).

## 4. Tabla de funciones

### Conversión de tipos

- `json_parse` — analiza texto/bytes como JSON; el valor principal pasa a ser JSON (desde v1.6.0)
- `json_stringify` — serializa el valor principal a texto JSON (el segundo argumento `true` lo embellece) (desde v1.6.0)
- `text_of` — obtiene texto: `text_of()` devuelve el texto del valor principal y `text_of(path)` el texto de un campo JSON (desde v1.6.0)
- `bytes_of` — convierte el valor principal a bytes para cifrado, verificación o salida hexadecimal (desde v1.6.0)
- `json_wrap` — envuelve cualquier valor en un objeto JSON: `json_wrap("data", self)` (desde v1.6.0)
- `typeof` — devuelve el nombre del tipo del valor: bytes/text/json/number (desde v1.6.0)

### Codificación y decodificación

- `base64_encode` — codificación Base64 (segundo argumento standard/url/nopad) (desde v1.6.0)
- `base64_decode` — decodificación Base64 (tolera saltos de línea y relleno ausente) (desde v1.6.0)
- `hex_encode` — codificación hexadecimal (segundo argumento `false` para salida en minúsculas) (desde v1.6.0)
- `hex_decode` — decodificación hexadecimal, tolera separadores de espacio/0x/dos puntos/guion (desde v1.6.0)
- `decode_charset` — decodifica según el juego de caracteres: `decode_charset(data, "gbk")` (desde v1.6.0)
- `encode_charset` — codifica según el juego de caracteres: `encode_charset(text, "gbk")` (desde v1.6.0)
- `url_encode` — codificación porcentual de URL (desde v1.6.0)
- `url_decode` — decodificación porcentual de URL (desde v1.6.0)
- `bcd_decode` — decodificación BCD (si el segundo argumento es `high` / `high_first` / `ab`, el nibble alto va primero; en los demás casos el bajo va primero) (desde v1.6.0)
- `bcd_encode` — codificación BCD (segundo argumento `true` para nibble bajo primero; omitido o `false` para nibble alto primero) (desde v1.6.0)
- `gzip_decode` — descompresión gzip (desde v1.6.0)
- `zlib_decode` — descompresión zlib (desde v1.6.0)
- `deflate_decode` — descompresión deflate (desde v1.6.0)
- `gzip_encode` — compresión gzip (desde v1.6.0)
- `unescape_c` — restaura escapes de estilo C (`\x41`, `\r\n`); `\xNN` es un byte original, así que
  si el resultado no es UTF-8 válido se mantiene como `bytes` (puedes seguir con `decode_charset` / `hex_encode`) (desde v1.6.0)
- `jwt_decode` — decodifica un JWT en `{header, payload}` (solo decodifica, no verifica la firma) (desde v1.6.0)

### Cifrado y descifrado simétrico

### Referencias a claves (`secret.nombre`)

Las claves se guardan en el llavero del sistema; lo que obtienes en el pipeline con `secret.nombre` es el **texto original de la clave**
y cómo se interprete lo decide la forma explícita que escribas en el pipeline (no se adivina el formato y no hay prefijos):

```
sm4_decrypt(c1, key: hex_decode(secret.device_kp), mode: "cbc", iv_hex: "0000…", padding: "pkcs7")
let kout = slice(hex_decode(sm3(hex_decode(secret.mk) + hex_decode(f))), 0, 16)
```

Con una contraseña de texto se pasa directamente: `sm4_decrypt(…, key: secret.passphrase, …)` (el texto se toma como bytes UTF-8).

- el llavero solo guarda cadenas: lo que escribas en la caja de texto es exactamente lo que devuelve `secret.nombre`
- los valores de clave solo sirven para calcular: la vista previa intermedia muestra `***` y **no pueden ser la salida final del pipeline** (daría error);
  en cuanto participan en una operación (`hex_decode`, `bytes_of`, concatenación, etc.) se tratan como un valor normal, lo que equivale a desreferenciarlas de forma explícita
- `len(secret.x)` es el **número de caracteres**; para obtener bytes escribe `len(hex_decode(secret.x))`
- las claves referenciadas pero no registradas aparecen en el aviso fijado de la pestaña «Claves» de la columna derecha del editor y, en ejecución, producen el aviso
  `密钥 'x' 未设置`

Las funciones de cifrado y descifrado aceptan argumentos con nombre:

- `key`: la clave (bytes, o texto como UTF-8; en hexadecimal escribe `hex_decode(...)`)
- `mode`: `ecb` / `cbc` / `ctr` / `cfb` / `ofb` / `gcm`
- `padding`: `pkcs7` / `zero` / `none` (ECB/CBC usan pkcs7 por defecto y el resto none;
  `ctr` / `cfb` / `ofb` / `gcm` no aceptan un relleno distinto de `none` y dan error si lo escribes)
- `iv` / `iv_hex` / `nonce` / `nonce_hex`: IV de CBC/CTR/CFB/OFB y nonce de GCM
- `aad` / `aad_hex`: datos de autenticación adicionales de GCM
- `tag` / `tag_len`: etiqueta de autenticación GCM (16 bytes por defecto, al final del texto cifrado; `tag` siempre se interpreta
  como hexadecimal y su longitud debe coincidir con `tag_len`)
- `data`: el primer argumento posicional (si se omite, el valor principal)

| Función | Descripción |
|---|---|
| `sm4_encrypt` | cifrado SM4 (clave de 16 bytes) (desde v1.6.0) |
| `sm4_decrypt` | descifrado SM4 (desde v1.6.0) |
| `aes_encrypt` | cifrado AES (clave de 16/24/32 bytes) (desde v1.6.0) |
| `aes_decrypt` | descifrado AES (desde v1.6.0) |
| `des3_encrypt` | cifrado 3DES (ECB/CBC) (desde v1.6.0) |
| `des3_decrypt` | descifrado 3DES (desde v1.6.0) |
| `chacha20_encrypt` | cifrado ChaCha20 (nonce de 12 bytes) (desde v1.6.0) |
| `chacha20_decrypt` | descifrado ChaCha20 (desde v1.6.0) |
| `chacha20_poly1305_encrypt` | cifrado autenticado ChaCha20-Poly1305 (etiqueta de 16 bytes tras el texto cifrado) (desde v1.6.0) |
| `chacha20_poly1305_decrypt` | descifrado autenticado ChaCha20-Poly1305 (desde v1.6.0) |
| `derive_key` | derivación de claves: `derive_key("sha256", contraseña, 16)` (desde v1.6.0) |

### Resúmenes y verificación

- `md5` — resumen MD5 (hexadecimal en minúsculas) (desde v1.6.0)
- `sha1` — resumen SHA1 (hexadecimal en minúsculas) (desde v1.6.0)
- `sha256` — resumen SHA256 (hexadecimal en minúsculas) (desde v1.6.0)
- `sha512` — resumen SHA512 (hexadecimal en minúsculas) (desde v1.6.0)
- `sm3` — resumen SM3 (hexadecimal en minúsculas) (desde v1.6.0)
- `hmac_sha256` — HMAC-SHA256(key, data) (desde v1.6.0)
- `hmac_sha1` — HMAC-SHA1(key, data) (desde v1.6.0)
- `hmac_sm3` — HMAC-SM3(key, data) (desde v1.6.0)
- `crc32` — CRC32/ISO-HDLC (hexadecimal en minúsculas) (desde v1.6.0)
- `crc16_modbus` — CRC16/MODBUS (hexadecimal en minúsculas) (desde v1.6.0)
- `crc16_ccitt` — CRC16/CCITT-FALSE (hexadecimal en minúsculas) (desde v1.6.0)
- `xor_sum` — suma XOR (BCC, hexadecimal en minúsculas) (desde v1.6.0)
- `sum8` — suma acumulada (hexadecimal en minúsculas) (desde v1.6.0)
- `lrc` — Modbus LRC (hexadecimal en minúsculas) (desde v1.6.0)

### Cadenas

- `trim` — elimina los espacios en blanco iniciales y finales (desde v1.6.0)
- `ltrim` — elimina los espacios en blanco iniciales (desde v1.6.0)
- `rtrim` — elimina los espacios en blanco finales (desde v1.6.0)
- `upper` — convierte a mayúsculas (desde v1.6.0)
- `lower` — convierte a minúsculas (desde v1.6.0)
- `split` — divide por un separador en un arreglo JSON: `split(self, ",")` (desde v1.6.0)
- `join` — une un arreglo JSON en texto: `join(arr, ",")` (desde v1.6.0)
- `substr` — `substr(s, start, len?)` (desde v1.6.0)
- `replace` — `replace(s, texto_original, texto_nuevo)` (desde v1.6.0)
- `contains` — comprueba si contiene (devuelve 0/1) (desde v1.6.0)
- `starts_with` — comprueba el prefijo (devuelve 0/1) (desde v1.6.0)
- `ends_with` — comprueba el sufijo (devuelve 0/1) (desde v1.6.0)
- `regex_match` — si la expresión regular coincide (devuelve 0/1) (desde v1.6.0)
- `regex_capture` — obtiene el grupo de captura N de la expresión regular (1 por defecto) (desde v1.6.0)
- `regex_replace` — reemplazo con expresión regular (desde v1.6.0)
- `format` — da formato con marcadores `{}`: `format("t={}", x)` (desde v1.6.0)
- `pad` — `pad(s, ancho, carácter de relleno)` (desde v1.6.0)

### Números

- `int` — convierte a entero: `int(v)` o `int(v, 16)` (desde v1.6.0)
- `float` — convierte a número (desde v1.6.0)
- `to_hex` — convierte un número a texto hexadecimal (mayúsculas) (desde v1.6.0)
- `round` — redondeo al entero más cercano (desde v1.6.0)
- `floor` — redondeo hacia abajo (desde v1.6.0)
- `ceil` — redondeo hacia arriba (desde v1.6.0)
- `abs` — valor absoluto (desde v1.6.0)
- `min` — el menor de los valores (desde v1.6.0)
- `max` — el mayor de los valores (desde v1.6.0)
- `clamp` — `clamp(x, mínimo, máximo)` (desde v1.6.0)
- `scale` — conversión lineal: `scale(x, k, b) = x*k + b` (desde v1.6.0)

### Binario

- `len` — número de bytes / de caracteres / longitud del arreglo (desde v1.6.0)
- `at` — obtiene el byte i: `at(i)` o `at(data, i)` (desde v1.6.0)
- `slice` — recorta bytes: `slice(start, end)` o `slice(data, start, end)` (desde v1.6.0)
- `u8` — 8 bits sin signo en el desplazamiento indicado (desde v1.6.0)
- `i8` — 8 bits con signo en el desplazamiento indicado (desde v1.6.0)
- `u16be` — 16 bits sin signo big-endian (desde v1.6.0)
- `u16le` — 16 bits sin signo little-endian (desde v1.6.0)
- `i16be` — 16 bits con signo big-endian (desde v1.6.0)
- `i16le` — 16 bits con signo little-endian (desde v1.6.0)
- `u32be` — 32 bits sin signo big-endian (desde v1.6.0)
- `u32le` — 32 bits sin signo little-endian (desde v1.6.0)
- `i32be` — 32 bits con signo big-endian (desde v1.6.0)
- `i32le` — 32 bits con signo little-endian (desde v1.6.0)
- `u64be` — 64 bits sin signo big-endian (desde v1.6.0)
- `u64le` — 64 bits sin signo little-endian (desde v1.6.0)
- `i64be` — 64 bits con signo big-endian (desde v1.6.0)
- `i64le` — 64 bits con signo little-endian (desde v1.6.0)
- `f32be` — coma flotante de 32 bits big-endian (desde v1.6.0)
- `f32le` — coma flotante de 32 bits little-endian (desde v1.6.0)
- `f64be` — coma flotante de 64 bits big-endian (desde v1.6.0)
- `f64le` — coma flotante de 64 bits little-endian (desde v1.6.0)
- `bit` — obtiene un bit (`bit(3)` o `bit(data, 3)`) (desde v1.6.0)
- `bits` — obtiene un campo de bits (`bits(value, start, width)`) (desde v1.6.0)

### JSON

- `get` — obtiene un valor por ruta RFC 6901: `get("/data/temp")` (desde v1.6.0)
- `set` — escribe en el JSON: `set("/data/x", 1)` (el nodo padre debe existir) (desde v1.6.0)
- `del` — elimina un campo JSON (desde v1.6.0)
- `has` — si la ruta existe (devuelve 0/1) (desde v1.6.0)
- `keys` — arreglo con los nombres de las claves del objeto (desde v1.6.0)
- `merge` — combinación superficial de dos objetos JSON (desde v1.6.0)

Escapes de RFC 6901: `~1` representa `/` y `~0` representa `~`.

### Tiempo

- `now` — hora actual (segundos epoch) (desde v1.6.0)
- `parse_time` — analiza una hora según un formato: `parse_time(text, "%Y-%m-%d %H:%M:%S")` (desde v1.6.0)
- `time_format` — genera el texto de la hora local según un formato (desde v1.6.0)
- `minutes_between` — diferencia de tiempo (minutos, a - b) (desde v1.6.0)
- `seconds_between` — diferencia de tiempo (segundos, a - b) (desde v1.6.0)
- `epoch_ms` — convierte a milisegundos epoch (desde v1.6.0)
- `fmt_delta` — texto de la diferencia de tiempo (p. ej. 1m 5s) (desde v1.6.0)
- `today_at` — instante de hoy a la hora local h:m (segundos epoch) (desde v1.6.0)

Los valores de tiempo pueden ser segundos epoch (numéricos) o texto de hora reconocible (RFC3339, `%Y-%m-%d %H:%M:%S`, etc.).

### Lógica

- `if` — `if(condición, valor_verdadero, valor_falso)` (desde v1.6.0)
- `coalesce` — devuelve el primer valor evaluable y no vacío (desde v1.6.0)

### Índice de etiquetas

El panel de funciones filtra las funciones por etiquetas; al seleccionar varias se aplica la **unión** y después se cruza con el término de búsqueda;
por defecto solo se muestran las primeras etiquetas (primero las seleccionadas) y la flecha al final de la fila despliega todas:

`解密`, `加密`, `压缩`, `校验和`, `JSON`, `正则`, `时间`, `取字节`.

| Etiqueta | Funciones incluidas |
|---|---|
| `解密` | `sm4_decrypt`, `aes_decrypt`, `des3_decrypt`, `chacha20_decrypt`, `chacha20_poly1305_decrypt` |
| `加密` | `sm4_encrypt`, `aes_encrypt`, `des3_encrypt`, `chacha20_encrypt`, `chacha20_poly1305_encrypt` |
| `压缩` | `gzip_decode`, `zlib_decode`, `deflate_decode`, `gzip_encode` |
| `校验和` | `crc32`, `crc16_modbus`, `crc16_ccitt`, `xor_sum`, `sum8`, `lrc` |
| `JSON` | `json_parse`, `json_stringify`, `json_wrap`, `jwt_decode`, `get`, `set`, `del`, `has`, `keys`, `merge` |
| `正则` | `regex_match`, `regex_capture`, `regex_replace` |
| `时间` | `now`, `parse_time`, `time_format`, `minutes_between`, `seconds_between`, `epoch_ms`, `fmt_delta`, `today_at` |
| `取字节` | `len`, `at`, `slice`, `u8`…`f64le` (todas las lecturas de ancho fijo), `bit`, `bits` |

Las etiquetas solo afectan a «cómo encontrar una función» y no cambian la semántica de la evaluación; al hacer doble clic en un nombre de función se inserta
la plantilla de llamada en el cursor, y las funciones de cifrado y descifrado además rellenan `key: hex_decode(secret.)` y dejan el cursor después del punto.

## 5. Tabla de capacidades de algoritmos

Las combinaciones de algoritmo × modo × relleno están restringidas por la tabla estática de `src/pipeline/codec/algo.rs` y se validan al guardar.

| Algoritmo | Modo | Relleno | Longitud de clave | Nivel |
|---|---|---|---|---|
| SM4 | ecb / cbc / ctr / cfb / ofb / gcm | pkcs7 / zero / none | 16 | P0 |
| AES | ecb / cbc / ctr / cfb / ofb / gcm | pkcs7 / zero / none | 16 / 24 / 32 | P0 |
| 3DES | ecb / cbc | pkcs7 / zero / none | 24 | P1 |
| ChaCha20 | cifrado de flujo (nonce de 12 bytes) | — | 32 | P1 |
| ChaCha20-Poly1305 | AEAD (nonce de 12 bytes) | — | 32 | P1 |

GCM no acepta relleno de bloque y la etiqueta es de 16 bytes por defecto; al descifrar, la etiqueta puede estar al final del texto cifrado o indicarse aparte con `tag`.

## 6. Claves

- el archivo de configuración (`netassistant_config.json`) solo guarda los **nombres de las claves** (`key_names`), nunca el material de la clave.
- las claves son **globales**: no están vinculadas a una conexión y la misma clave puede referenciarse con `secret.nombre` en el pipeline de cualquier conexión;
  eliminar una conexión tampoco borra sus claves.
- las claves se almacenan en el llavero del sistema: Administrador de credenciales de Windows / Keychain de macOS, con la entrada `NetAssistant/{nombre_de_la_clave}`.
- en entornos sin llavero se degrada a un `secrets.json` en claro dentro del directorio de configuración, y la interfaz y los registros muestran un aviso explícito.
- el contenido de la clave se guarda tal cual: si es hexadecimal, usa `hex_decode(secret.nombre)` para decodificarlo; si es una contraseña, pásala directamente;
  no hay prefijos como `hex:` / `text:`
- se recomienda que el nombre de la clave use solo letras, dígitos y guiones bajos: `secret.nombre` debe poder escribirse como un identificador,
  y los nombres con espacios o caracteres chinos no se pueden referenciar en el pipeline.
- la pestaña «Claves» de la columna derecha del editor de pipelines permite registrar / sobrescribir / eliminar claves, y fija en la parte superior los nombres de clave
  «referenciados en los pasos pero aún no registrados»; basta un clic para completarlos.
- una clave referenciada pero no registrada no impide guardar; el fallo se produce al ejecutar ese paso.
- la lista de nombres de claves solo sirve para mostrarse en la interfaz y la configuración exportada nunca contiene material de claves.

## 7. Los tres estados y el criterio de los gráficos

- los estados se cuentan sobre la **ventana de retención actual** y solo para la **dirección de recepción**: correcto / fallido (paso N) / no procesado.
- «no procesado» incluye: pipeline desactivado, la protección contra inundación cuando un lote supera los 1000 mensajes y la dirección de envío.
- la serie de un gráfico es un búfer circular independiente que no se elimina con la ventana de retención de mensajes (`keep_last`); su capacidad la determina el «número máximo de puntos» del gráfico.
- `x` / `y` del gráfico también son expresiones: `self` es el valor principal del pipeline y `rx` son los bytes originales; una ruta JSON es solo azúcar sintáctico de `get()`.
- al cambiar de pipeline, modificar una clave o editar pasos se recalculan la ventana de mensajes y la serie del gráfico (los puntos antiguos se descartan según su huella).

### 7.1 Relación entre las expresiones de gráfico y el pipeline

Gráficos y pipelines son **el mismo lenguaje**: el mismo analizador, la misma tabla de funciones y los mismos `self` / `rx.*` / índices / `|>`.
Solo hay dos diferencias:

| Diferencia | Pipeline | Gráfico x / y |
|---|---|---|
| Estructura | varios pasos, admite `let` / `set` | **una sola expresión**, sin `let` y sin varias líneas |
| Localización del error | `paso N, columna M: …` | `eje horizontal / eje vertical, columna M: …` (sin número de paso) |

Por eso, si en el gráfico quieres «primero analizar y luego leer un campo», usa una **expresión de pipeline** en lugar de varios pasos:

```
float(json_parse["a"])            # el valor principal es el texto {"a":67}
float(json_parse["data"]["temp"]) # los campos anidados van nivel a nivel con []
float(get("/data/temp"))          # equivalente cuando el valor principal ya es JSON
```

El acceso a miembros como `self.a` **no existe**: devuelve «identificador no definido (no se admite el acceso a miembros)».

### 7.2 Configuración sin escribir nada

En el diálogo de gráficos todo se puede montar sin teclear:

- **Campos**: cada eje tiene su propio «Campos», que agrupa la hora y el índice, el valor principal, los desplazamientos en los bytes originales
  y los campos JSON del **último mensaje recibido**; un clic lo inserta en el cursor (tras insertar un accesor de bytes, el cursor queda en el desplazamiento).
- **Plantillas**: valor único / campo JSON / binario de 16 bits / longitud de la trama; un clic rellena las dos columnas.
- **Prueba de cálculo**: evalúa al instante con el último mensaje recibido y muestra el valor obtenido, el instante y el origen del dato, o el motivo del fallo.
- **Ayuda de sintaxis**: comparte el mismo documento que el editor de pipelines (este archivo, integrado sin conexión).
- **Clic derecho**: clic derecho en una burbuja de mensaje → «Definir como eje Y del gráfico», para elegir directamente entre los campos de ese mensaje.

## 8. Reservado para P2 (v1.1, no disponible)

Las siguientes funciones solo están registradas, no implementadas; usarlas en un pipeline produce el error «capacidad reservada para P2» al guardar:

`sm2_decrypt`, `sm2_sign`, `zuc_encrypt`, `rc4`, `rsa_decrypt`, `hkdf`, `pbkdf2`,
`base32_decode`, `base58_decode`, `cbor_decode`, `msgpack_decode`, `der_fields`,
`to_tz`, `map`, `filter`, `pluck`, `sort`.

No se admite explícitamente: SM1 (no hay algoritmo público), SM9 (criptografía basada en identidad, sin implementación pura en Rust) y Protobuf (requiere un esquema externo).
