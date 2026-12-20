---
title: "Editor de pipelines: convierte tramas en mensajes legibles y gráficos"
description: "Usa el pipeline de visualización de NetAssistant: abre el editor, escribe pasos, guarda claves, previsualiza cada paso, cambia los modos de visualización y representa los valores del pipeline como gráficos, con un recetario ejecutable."
---

# Editor de pipelines

Un pipeline convierte una trama recibida en texto y números legibles. Es **solo de visualización**:
los bytes en la red, la vista hexadecimal y los datos sin procesar exportados nunca se modifican.

Los pipelines se configuran por conexión. Las conexiones sin pipeline muestran la trama original
exactamente como antes.

## Abrir el editor

Abre el menú contextual de la conexión y elige la entrada del pipeline, o usa el botón de pipeline
de la barra de herramientas de mensajes. El editor se divide en dos paneles: los pasos a la izquierda y las herramientas a la derecha.

![Captura de pantalla del editor de pipelines](../../../assets/screenshots/en/screenshot_pipeline_editor.png)

## Escribir pasos

Cada línea es un paso. Un paso sin argumentos trabaja sobre el **valor principal** (`self`),
que empieza siendo los bytes recibidos:

```
base64_decode
json_parse
get("/data/temp")
float(self)
```

- `let nombre = expresión` registra un valor intermedio sin cambiar el valor principal;
- `function(a, b)` pasa argumentos posicionales;
- `function(key: ..., mode: ...)` pasa argumentos con nombre;
- `valor |> function` pasa un valor a una función.

Pulsa Ayuda en el editor para ver la chuleta de sintaxis integrada, o lee la
[referencia del lenguaje](/es/pipeline-language) completa.

## Gestionar claves

Las claves nunca deben estar en el texto del pipeline. Guárdalas en la pestaña **Claves** y referéncialas
por su nombre:

```
sm4_decrypt(key: hex_decode(secret.pk), mode: "cbc", iv_hex: "00000000000000000000000000000000", padding: "pkcs7")
```

- las claves se guardan en el llavero del sistema operativo (Administrador de credenciales de Windows / Keychain de macOS); cuando no hay
  llavero disponible, se guardan en un archivo local y el editor muestra un aviso de falta de protección;
- el almacén conserva el texto tal como se escribió: una clave hexadecimal necesita `hex_decode` y una contraseña se usa
  como bytes UTF-8;
- las vistas previas muestran `***` y un pipeline no puede generar una clave sin procesar como salida.

## Previsualizar antes de guardar

El panel de vista previa ejecuta el pipeline sobre el **mensaje seleccionado** y muestra el valor y el tipo de cada paso,
de modo que una decodificación incorrecta se ve antes de llegar a la lista de mensajes.

Los errores de validación indican el paso y la columna donde se produce el fallo:

- función desconocida o nombre/cantidad de argumentos incorrectos;
- variable no definida;
- clave sin configurar (regístrala en la pestaña Claves o corrige el nombre).

El guardado se bloquea mientras quede algún error, de modo que un pipeline roto no puede ocultar mensajes.

## Modos de visualización e insignias de fallo

La lista de mensajes puede mostrar la **trama original** o el **resultado del pipeline**. Cuando un pipeline falla
en un mensaje, ese mensaje conserva una insignia de fallo; pasa el cursor por encima para ver el paso y el motivo del fallo.
La trama original siempre está disponible, así que un error en el pipeline nunca pierde datos.

## Gráficos

Los ejes de los gráficos también son expresiones de pipeline: define `x` (tiempo o índice) e `y` (valor) en la configuración del gráfico,
elige el modo de visualización y abre después la ventana del gráfico para ver la serie seleccionada
como una línea temporal. Los valores proceden de la misma salida del pipeline que se muestra en la lista de mensajes.

![Captura de pantalla del diálogo de gráficos](../../../assets/screenshots/en/screenshot_chart_dialog.png)

Ninguna de las dos expresiones tiene que escribirse a mano:

- **Campos**, junto a cada eje, lista los campos JSON del último mensaje recibido, los desplazamientos en los bytes originales
  y el valor principal, e inserta la expresión correspondiente en el cursor;
- **Plantillas** rellenan los dos ejes para los casos habituales (valor único, campo JSON, binario de 16 bits, longitud de la trama);
- **Prueba de cálculo** evalúa la expresión del eje vertical con ese mensaje y muestra el valor, el instante y el origen del dato,
  o el motivo del fallo, antes de guardar;
- hacer clic derecho en una burbuja de mensaje ofrece **Definir como eje Y del gráfico** con esa misma lista de campos.

Los errores de validación indican el eje y la columna (`eje vertical, columna 5: …`): las expresiones de gráfico son una sola expresión,
así que no hay número de paso.

## Siguientes pasos

- [Recetario de pipelines](/es/pipeline-cookbook): nueve recetas ejecutables, desde Base64 hasta un sobre
  SM4 de dos capas, más una tabla de solución de problemas;
- [Referencia del lenguaje](/es/pipeline-language): todas las funciones, las reglas de las claves y la semántica de los gráficos.
