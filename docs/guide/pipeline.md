---
title: Pipeline Editor - Turn Frames into Readable Messages and Charts
description: "Use the NetAssistant display pipeline: open the editor, write steps, store keys, preview every step, switch display modes and plot pipeline values as charts, with a runnable cookbook."
---

# Pipeline Editor

A pipeline turns a received frame into readable text and numbers. It is **display-only**:
the bytes on the wire, the Hex view and the exported raw data are never modified.

Pipelines are configured per connection. Connections without a pipeline show the raw frame
exactly as before.

## Open the editor

Open the connection's context menu and choose the pipeline entry, or use the pipeline button
in the message toolbar. The editor is split in two panes: steps on the left, tools on the right.

![Pipeline editor screenshot](../../assets/screenshots/en/screenshot_pipeline_editor.png)

## Write steps

Each line is one step. A step without an argument works on the **main value** (`self`),
which starts as the received bytes:

```
base64_decode
json_parse
get("/data/temp")
float(self)
```

- `let name = expression` records an intermediate value without changing the main value;
- `function(a, b)` passes positional arguments;
- `function(key: ..., mode: ...)` passes named arguments;
- `value |> function` pipes a value into a function.

Press Help in the editor for the built-in language cheat sheet, or read the full
[language reference](/pipeline-language).

## Manage keys

Secrets never belong in the pipeline text. Store them in the **Keys** tab and reference them
by name:

```
sm4_decrypt(key: hex_decode(secret.pk), mode: "cbc", iv_hex: "00000000000000000000000000000000", padding: "pkcs7")
```

- Keys are saved in the OS keychain (Windows Credential Manager / macOS Keychain); when no
  keychain is available, they fall back to a local file and the editor shows an unprotected
  warning;
- The store keeps text as typed: an hexadecimal key needs `hex_decode`, a passphrase is used
  as UTF-8 bytes;
- Previews show `***`, and a pipeline cannot output a bare key.

## Preview before saving

The preview pane runs the pipeline against the **selected message** and shows every step's
value and type, so a wrong decode is visible before it reaches the message list.

Validation errors name the failing step and column:

- unknown function or wrong argument name/count;
- undefined variable;
- unset key (record it in the Keys tab, or fix the name).

Saving is blocked while an error remains, so a broken pipeline cannot hide messages.

## Display modes and failure badges

The message list can show the **raw frame** or the **pipeline result**. When a pipeline fails
on a message, that message keeps a failure badge; hover it to see the failing step and reason.
The raw frame is always available, so a bug in the pipeline never loses data.

## Charts

Chart axes are pipeline expressions too: set `x` (time or index) and `y` (value) in the chart
configuration, choose the display mode, then open the chart window to see the selected series
as a time line. Values come from the same pipeline output shown in the message list.

![Chart dialog screenshot](../../assets/screenshots/en/screenshot_chart_dialog.png)

Neither expression has to be typed by hand:

- **Fields** next to each axis lists the latest received message's JSON leaves, raw-byte offsets
  and the main value, and inserts the right expression at the cursor;
- **Templates** fill both axes for the common cases (single value, JSON field, 16-bit binary, frame length);
- **Probe** evaluates the y expression against that message and shows the value, time and source,
  or the failure reason, before you save;
- right-clicking a message bubble offers **Plot as chart Y** for the same field list.

Validation errors name the axis and column (`Y column 5: …`) — chart expressions are a single
expression, so there is no step number.

## Where to go next

- [Pipeline cookbook](/pipeline-cookbook): nine runnable recipes from Base64 to a double
  SM4 envelope, plus a troubleshooting table;
- [Language reference](/pipeline-language): every function, key rules and chart semantics.
