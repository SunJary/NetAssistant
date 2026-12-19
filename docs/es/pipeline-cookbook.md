---
title: Primeros pasos y recetas de pipeline - NetAssistant
description: "Aprende el pipeline de visualización de mensajes desde cero: inicio en cinco minutos, nueve recetas ejecutables con datos reales, tabla de errores y resumen de sintaxis."
---

# Primeros pasos y recetas de procesamiento de mensajes

Este documento está pensado para quien escribe su primer pipeline: parte de un mensaje, construye los gráficos paso a paso y después consulta recetas listas según el escenario.
La entrada, los pasos y la salida de cada ejemplo pasan por pruebas de regresión (las pruebas `cookbook_cases` / `cookbook_errors` de
`src/pipeline/tests_vectors.rs`), así que puedes copiarlos directamente en el editor de pipelines para reproducirlos.

La sintaxis completa y la tabla de funciones están en la [referencia del lenguaje](pipeline-language.md).

## Entiende primero una cosa: el valor principal `self`

Un pipeline es **una línea de procesamiento de datos**: cada paso recibe el resultado del anterior (llamado «valor principal», escrito `self`),
lo procesa y lo pasa al siguiente. Cualquier llamada a función sin argumentos procesa `self` de forma predeterminada:

```
base64_decode      ← es decir, base64_decode(self)
```

Por eso un pipeline corto puede ir línea a línea sin escribir argumentos; cuando necesites conservar un resultado intermedio, dale un nombre con `let`.
El trace de la vista previa del editor muestra el tipo y el contenido del valor principal de cada paso: si te atascas, míralo primero.

## En cinco minutos: obtener la temperatura de un mensaje Base64

**Entrada** (contenido de la trama recibida):

```
eyJkZXZpY2VJZCI6IlNOLTAwMDEiLCJkYXRhIjp7InRlbXAiOjI1LjV9fQ==
```

**Pipeline**:

```
base64_decode
json_parse
get("/data/temp")
float(self)
```

**Salida**: `25.5`

Evolución del valor principal:

| Paso | Tipo del valor principal | Contenido |
|---|---|---|
| Inicio | bytes | texto Base64 |
| `base64_decode` | bytes | `{"deviceId":"SN-0001","data":{"temp":25.5}}` |
| `json_parse` | json | el objeto JSON anterior |
| `get("/data/temp")` | json | `25.5` (valor numérico) |
| `float(self)` | number | `25.5` |

Llegados aquí, ya puedes usar este paso como eje vertical en «Gráficos».

## Dibujar una curva con un campo de un mensaje JSON

**Entrada**: `{"a":67}` (un número por trama, por ejemplo una temperatura que informa el dispositivo)

En el diálogo «Gráficos», pulsa «Campos» en el eje vertical → «Campo JSON» → `a`, y las dos columnas quedan así:

| Columna | Expresión | Significado |
|---|---|---|
| Eje horizontal | `rx.received_at` | instante de recepción (segundos epoch) |
| Eje vertical | `float(json_parse["a"])` | analiza el valor principal como JSON, saca `a` y lo convierte a número |

Escribirlo a mano es igual: `json_parse` sin paréntesis significa «procesa el valor principal actual» y `["a"]` es un acceso por índice a un campo.
Los campos anidados se escriben nivel a nivel: `float(json_parse["data"]["temp"])`.

Dos avisos:

- x / y del gráfico es **una sola expresión**: no admite `let` ni varias líneas (el error solo da la columna, sin «paso N»).
- el lenguaje no tiene acceso a miembros, `self.a` devuelve «identificador no definido».

Si antes hay que descifrar o decodificar Base64, elige un pipeline en la «Vista de datos» y deja que el pipeline haga la decodificación y el análisis:
el eje vertical sigue siendo solo `float(json_parse["a"])`, porque en ese caso `self` es la salida del pipeline.

Al terminar, mira la línea «Prueba de cálculo»: calcula una vez con el último mensaje recibido y muestra el valor obtenido, el instante y el origen del dato
(trama original / nombre del pipeline), y si falla indica el motivo directamente. También puedes hacer clic derecho en una burbuja de mensaje →
«Definir como eje Y del gráfico» y elegir entre los campos de ese mensaje.

## Recetas

### 1. Trama binaria: leer la longitud y recortar campos

**Entrada** (hexadecimal): `00 05 48 65 6C 6C 6F`

```
let frame = self
let len = int(u16be(frame, 0))
text_of(slice(frame, 2, 2 + len))
```

**Salida**: `Hello`

Puntos clave: `u16be(frame, 0)` lee 16 bits big-endian desde el desplazamiento 0; `slice(datos, inicio, fin)` usa un intervalo cerrado por la izquierda y abierto por la derecha.
Guarda primero la trama original con `let frame = self`, porque si el valor principal se sobrescribe ya no podrás recuperar los bytes originales.

### 2. Verificación CRC16/MODBUS

**Entrada** (hexadecimal): `31 32 33 34 35 36 37 38 39` (ASCII `123456789`)

```
crc16_modbus
```

**Salida**: `4b37`

Este es el valor de verificación estándar de CRC16/MODBUS, `0x4B37`. `crc16_modbus` devuelve texto hexadecimal,
así que para compararlo con el campo de verificación de la trama, recorta el mismo fragmento de datos, calcula cada uno por separado y compara los textos con `==`.

### 3. Descifrado AES-128-CBC

**Entrada** (texto cifrado Base64): `DYWqPAMQHEk7O2nSn7yGTQ==`

```
base64_decode
aes_decrypt(key: hex_decode("000102030405060708090a0b0c0d0e0f"), mode: "cbc", iv_hex: "101112131415161718191a1b1c1d1e1f", padding: "pkcs7")
```

**Salida**: `hello pipeline!`

Puntos clave: `iv_hex` recibe texto hexadecimal; `key:` recibe bytes, así que la clave se decodifica primero con `hex_decode`.
En uso real, sustituye `hex_decode("…")` por `hex_decode(secret.nombre)` y la clave dejará de estar escrita en el pipeline.

### 4. Normalizar una marca de tiempo en milisegundos a segundos

**Entrada**:

```json
{"timestamp":1797504000000}
```

```
json_parse
get("/timestamp")
self / 1000
```

**Salida**: `1797504000`

El eje horizontal de los gráficos necesita segundos epoch, así que este tipo de marcas de tiempo en milisegundos se divide por 1000 antes de entrar en el gráfico.

### 5. Extraer campos de un registro con expresión regular

**Entrada** (texto): `temp=25.5 hum=61.2`

```
regex_capture(self, "temp=([0-9.]+)")
float(self)
```

**Salida**: `25.5`

`regex_capture(texto, regex, grupo?)` toma el primer grupo de captura de forma predeterminada; si la expresión regular está mal escrita se produce directamente el error
`正则未匹配` en lugar de devolver un valor vacío en silencio.

### 6. Valor por defecto cuando falta un campo

**Entrada**:

```json
{"a":1}
```

```
json_parse
if(has("/b"), get("/b"), 0)
```

**Salida**: `0`

`has` devuelve 0/1 y `if` solo evalúa la rama que se cumple, así que `get("/b")` no falla porque el campo no exista.
Ojo: `coalesce(get("/b"), 0)` **no** sirve para esto, porque `0` se considera un valor vacío y al final se produce el error
`coalesce 没有任何可用值`.

### 7. Reordenar JSON en un campo nuevo

**Entrada**:

```json
{"temp":25.5}
```

```
json_parse
set("/value", get("/temp"))
json_stringify
```

**Salida**: `{"temp":25.5,"value":25.5}`

`set` solo puede escribir en un nodo padre que ya exista; para crear un campo de nivel superior, envuélvelo directamente con `json_wrap`.

### 8. Sobre de dos capas: derivar Kout con SM3 y descifrar dos capas SM4-CBC

**Entrada** (el JSON del sobre en la trama recibida):

```json
{"cipher":"k6a9QWMeD+vaUy2gVD+3ejZaBxo2nA8gT5bPzsElyMHifQJLJjlBlVxmO+SwGWHmTv2n881gZBEbMCwdvzoky7leR9wSbIMk+g36SX5YIDuT+tJR/edD0Ec55zpb4fsL6IlxFeZbmlD+mckTj/MrecwfUt2GOffH3j4/uX3BvwEdaSESJ2/Irn0UVZ3XRSabpXSBDgFiYlseBaEVtbrdH0UrR3b1/adU1Z8IyHsbqv9PMt2LcImtKTq8LiTS4Wt0o/HYhdZWHi6Q3S3AW9KSyqJ0GthYldZwTJQDenYk4TbKbbM6QsGMtjlzAgDF/rRDTzNx09Ihk6J33u8/N0eZ/FhaJokmKPlC85l1eKDOHvSe4ywDCe+cFyLvpnfvJdLXVeRWSvGqDwQS7lbH3gwIaQ==","factor":"b5b442d744a2a2ce8262637b0389b244"}
```

```
json_parse
let c2 = base64_decode(get("/cipher"))
let f = text_of(get("/factor"))
let kout = slice(hex_decode(sm3(hex_decode("85c85f483cdade5394da2cdb756241ec") + hex_decode(f))), 0, 16)
let c1 = sm4_decrypt(c2, key: kout, mode: "cbc", iv_hex: "00000000000000000000000000000000", padding: "pkcs7")
sm4_decrypt(c1, key: hex_decode("b0142795d3e7f2f58d54ed2bd1ea4e93"), mode: "cbc", iv_hex: "00000000000000000000000000000000", padding: "pkcs7")
```

**Salida**:

```json
{"timestamp":1797504000000,"messageId":"1fb34f59-aa37-4546-8c74-c8d2c77fac76","deviceId":"370000","data":[{"orderId":"ORD202612170001","droneId":"DRONE-370000-0001","longitude":117.000923,"latitude":36.675807,"height":120.5,"ifRegistration":"未知","registrationId":""}]}
```

Puntos clave:

- `sm3(...)` devuelve **texto hexadecimal**, así que primero hay que aplicar `hex_decode` y después `slice` para tomar los primeros 16 bytes;
- las dos capas son CBC con IV de ceros y PKCS7;
- `MK` y `PK` se escriben como literales solo para facilitar la reproducción; en producción se sustituyen por `hex_decode(secret.mk)` y
  `hex_decode(secret.pk)`, con los nombres registrados en la pestaña «Claves» de la columna derecha del editor.

## Cómo se usan las claves

- el llavero guarda solo el **texto original**: si registras `85c85f…41ec`, `secret.mk` devuelve exactamente esa cadena;
- una clave hexadecimal debe decodificarse de forma explícita: `key: hex_decode(secret.pk)`;
- una contraseña de texto se pasa directamente: `key: secret.passphrase` (como bytes UTF-8);
- una clave no puede ser la salida final del pipeline y en la vista previa se muestra `***`; `len(secret.x)` es el número de caracteres.

## Errores frecuentes

| Error | Causa | Solución |
|---|---|---|
| `PKCS#7 填充非法（末字节 185）` | la clave, el IV o el modo no son correctos y el resultado son bytes aleatorios | revisa los parámetros del algoritmo; valida primero el mismo texto cifrado con una herramienta conocida |
| `SM4 密钥长度不符：需要 16 字节，实际 24 字节` | la clave no tiene la longitud que exige el algoritmo | SM4/AES usan 16/24/32 bytes; para las contraseñas aplica antes `derive_key` |
| `JSON 路径不存在: /nope` | la ruta está mal escrita, o el paso anterior no era JSON | aplica antes `json_parse`; comprueba con `has("/nope")` antes de leer |
| `密钥 'missing' 未设置（请在管道编辑器中录入该密钥）` | el pipeline referencia un nombre que no está en el llavero | regístralo en la pestaña «Claves» de la columna derecha, o cambia el nombre para que coincida con el del pipeline |
| `正则未匹配: temp=...` | la expresión regular no coincide con la entrada | valida primero con `regex_match` y después toma el grupo de captura |

Orden de diagnóstico: mira primero en el trace de la vista previa **en qué paso cambió de tipo el valor principal y a qué tipo**, y después en qué paso se detiene el error:
los errores de relleno o de clave siempre ocurren en el paso de cifrado o descifrado, nunca en el procesamiento JSON posterior.

## Referencia rápida de sintaxis

| Forma | Significado |
|---|---|
| `base64_decode` | llamada sin argumentos que procesa el valor principal, equivalente a `base64_decode(self)` |
| `let x = expr` | registra un valor intermedio; el valor principal no cambia |
| `f(a, b)` | argumentos posicionales |
| `f(key: ..., mode: ...)` | argumentos con nombre |
| `a \|> f` | pasa `a` como entrada de `f` |
| `+` | concatenación de texto / concatenación de bytes (mismo tipo), suma de números |
| `hex_decode` / `bytes_of` / `text_of` | conversión explícita: hexadecimal→bytes, cualquier valor→bytes, cualquier valor→texto |
