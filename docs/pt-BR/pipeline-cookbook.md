---
title: Primeiros passos e receitas de pipeline - NetAssistant
description: "Aprenda o pipeline de exibição de mensagens do zero: início em cinco minutos, nove receitas executáveis com dados reais, tabela de erros e resumo de sintaxe."
---

# Primeiros passos e receitas de processamento de mensagens

Este documento é para quem vai escrever um pipeline pela primeira vez: começa com um frame, avança passo a passo até um gráfico e depois consulta receitas prontas por cenário.
A entrada, os passos e a saída de cada exemplo passaram por testes de regressão (`cookbook_cases` / `cookbook_errors` em
`src/pipeline/tests_vectors.rs`), então dá para copiá-los direto no editor de pipeline e reproduzir.

A sintaxe completa e a tabela de funções estão na [referência da linguagem](/pt-BR/pipeline-language).

## Antes de tudo: entenda o valor principal `self`

O pipeline é **uma linha de montagem de dados**: cada passo recebe o resultado do passo anterior (chamado de "valor principal", escrito `self`),
processa e entrega ao próximo. Qualquer chamada de função sem argumentos, por padrão, está processando o `self`:

```
base64_decode      ← 也就是 base64_decode(self)
```

Por isso pipelines curtos podem ter uma linha por passo, sem escrever argumentos; quando você precisa guardar resultados intermediários, dê um nome com `let`.
O trace na prévia do editor mostra o tipo e o conteúdo do valor principal em cada passo — se travar, olhe ele primeiro.

## Primeiros cinco minutos: extrair a temperatura de um frame Base64

**Entrada** (conteúdo do frame recebido):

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

**Saída**: `25.5`

Como o valor principal muda:

| Passo | Tipo do valor principal | Conteúdo |
|---|---|---|
| início | bytes | texto Base64 |
| `base64_decode` | bytes | `{"deviceId":"SN-0001","data":{"temp":25.5}}` |
| `json_parse` | json | o mesmo objeto JSON acima |
| `get("/data/temp")` | json | `25.5` (numérico) |
| `float(self)` | number | `25.5` |

Com isso já é possível definir esse passo como eixo Y em "Gráficos".

## Desenhar uma curva com campos de um frame JSON

**Entrada**: `{"a":67}` (um número por frame, por exemplo a temperatura reportada pelo dispositivo)

Na caixa de diálogo "Gráficos", clique em "Campos" do eixo Y → "Campos JSON" → `a`, e as duas colunas ficam assim:

| Coluna | Expressão | Significado |
|---|---|---|
| Eixo X | `rx.received_at` | instante de recebimento (epoch em segundos) |
| Eixo Y | `float(json_parse["a"])` | analisa o valor principal como JSON, extrai `a` e converte em número |

Escrever à mão dá no mesmo: `json_parse` sem parênteses "processa o valor principal atual", e `["a"]` é um índice que extrai o campo.
Campos aninhados são escritos nível a nível: `float(json_parse["data"]["temp"])`.

Atenção a dois pontos:

- x / y do gráfico são **uma única expressão**: nada de `let` e nada de várias linhas (o erro também só informa a coluna, sem "N-ésimo passo").
- a linguagem não tem acesso a membro; `self.a` gera "identificador não definido".

Quando for preciso descriptografar / decodificar Base64 antes, escolha um pipeline em "Visão de dados" e deixe o pipeline cuidar da
decodificação e da análise; o eixo Y continua sendo apenas `float(json_parse["a"])` — nesse caso `self` é a saída do pipeline.

Depois de escrever, olhe a linha "Teste rápido": ela calcula uma vez com a última mensagem recebida e mostra o valor obtido, o instante
e a origem dos dados (frame original / nome do pipeline); em caso de falha, o motivo aparece direto. Também é possível clicar com o
botão direito em uma bolha de mensagem → "Definir como eixo Y do gráfico" e escolher entre os campos dessa mensagem.

## Receitas

### 1. Frame binário: ler o comprimento e cortar os campos

**Entrada** (hexadecimal): `00 05 48 65 6C 6C 6F`

```
let frame = self
let len = int(u16be(frame, 0))
text_of(slice(frame, 2, 2 + len))
```

**Saída**: `Hello`

Pontos-chave: `u16be(frame, 0)` lê 16 bits big-endian a partir do deslocamento 0; `slice(dados, início, fim)` usa intervalo fechado no início e aberto no fim.
Guarde o frame original com `let frame = self` primeiro; caso contrário, depois que o valor principal é sobrescrito não há como recuperar os bytes originais.

### 2. Checksum CRC16/MODBUS

**Entrada** (hexadecimal): `31 32 33 34 35 36 37 38 39` (ASCII `123456789`)

```
crc16_modbus
```

**Saída**: `4b37`

Este é o valor de verificação padrão `0x4B37` do CRC16/MODBUS. `crc16_modbus` retorna texto hexadecimal,
então, para comparar com o campo de checksum do frame, primeiro corte o mesmo trecho de dados, calcule nos dois lados e depois compare os textos com `==`.

### 3. Descriptografia AES-128-CBC

**Entrada** (ciphertext Base64): `DYWqPAMQHEk7O2nSn7yGTQ==`

```
base64_decode
aes_decrypt(key: hex_decode("000102030405060708090a0b0c0d0e0f"), mode: "cbc", iv_hex: "101112131415161718191a1b1c1d1e1f", padding: "pkcs7")
```

**Saída**: `hello pipeline!`

Pontos-chave: `iv_hex` recebe texto hexadecimal; `key:` recebe bytes, então a chave é decodificada antes com `hex_decode`.
No uso real, troque `hex_decode("…")` por `hex_decode(secret.nome)` e a chave deixa de ficar escrita no pipeline.

### 4. Normalizar timestamp em milissegundos para segundos

**Entrada**:

```json
{"timestamp":1797504000000}
```

```
json_parse
get("/timestamp")
self / 1000
```

**Saída**: `1797504000`

O eixo X do gráfico precisa de epoch em segundos, então timestamps em milissegundos como este devem ser divididos por 1000 antes de ir para o gráfico.

### 5. Extrair campos de log com regex

**Entrada** (texto): `temp=25.5 hum=61.2`

```
regex_capture(self, "temp=([0-9.]+)")
float(self)
```

**Saída**: `25.5`

`regex_capture(texto, regex, grupo?)` usa por padrão o primeiro grupo de captura; uma regex errada gera diretamente o erro
"regex não correspondeu" em vez de retornar vazio silenciosamente.

### 6. Valor padrão quando o campo está ausente

**Entrada**:

```json
{"a":1}
```

```
json_parse
if(has("/b"), get("/b"), 0)
```

**Saída**: `0`

`has` retorna 0/1 e `if` só avalia o ramo escolhido, por isso `get("/b")` não gera erro quando o campo não existe.
Atenção: `coalesce(get("/b"), 0)` **não** serve para isso: o `0` é considerado valor vazio, e no fim o erro
"coalesce não tem nenhum valor utilizável" é reportado.

### 7. Reorganizar o JSON em um novo campo

**Entrada**:

```json
{"temp":25.5}
```

```
json_parse
set("/value", get("/temp"))
json_stringify
```

**Saída**: `{"temp":25.5,"value":25.5}`

`set` só escreve em um nó pai já existente; para criar um campo de nível superior, envolva com `json_wrap`.

### 8. Envelope duplo: derivar Kout com SM3 e descriptografar duas camadas SM4-CBC

**Entrada** (JSON do envelope dentro do frame recebido):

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

**Saída**:

```json
{"timestamp":1797504000000,"messageId":"1fb34f59-aa37-4546-8c74-c8d2c77fac76","deviceId":"370000","data":[{"orderId":"ORD202612170001","droneId":"DRONE-370000-0001","longitude":117.000923,"latitude":36.675807,"height":120.5,"ifRegistration":"未知","registrationId":""}]}
```

Pontos-chave:

- `sm3(...)` retorna **texto hexadecimal**, então primeiro `hex_decode` e depois `slice` para pegar os primeiros 16 bytes;
- as duas camadas são CBC + IV todo zero + PKCS7;
- `MK` e `PK` foram escritos como literais apenas para facilitar a reprodução; em produção troque por `hex_decode(secret.mk)` e
  `hex_decode(secret.pk)`, com nomes de chave correspondentes aos cadastrados na aba "Chaves" da coluna direita do editor.

## Como usar as chaves

- o keychain guarda apenas o **texto original**: se você cadastrar `85c85f…41ec`, `secret.mk` retorna exatamente essa string;
- chaves em hexadecimal precisam ser decodificadas explicitamente: `key: hex_decode(secret.pk)`;
- passphrase em texto é usada diretamente: `key: secret.passphrase` (como bytes UTF-8);
- a chave não pode ser a saída final do pipeline e aparece como `***` na prévia; `len(secret.x)` é o número de caracteres.

## Erros comuns

| Erro | Causa | Como corrigir |
|---|---|---|
| `PKCS#7 填充非法（末字节 185）` | chave, IV ou modo errados, a saída é composta de bytes aleatórios | confira os parâmetros do algoritmo; valide o mesmo ciphertext antes com uma ferramenta conhecida |
| `SM4 密钥长度不符：需要 16 字节，实际 24 字节` | a chave não tem o comprimento exigido pelo algoritmo | SM4/AES usam 16/24/32 bytes; senhas devem passar antes por `derive_key` |
| `JSON 路径不存在: /nope` | caminho escrito errado, ou o passo anterior não é JSON | faça `json_parse` antes; use `has("/nope")` para testar e só depois obter o valor |
| `密钥 'missing' 未设置（请在管道编辑器中录入该密钥）` | o pipeline referencia um nome que não existe no keychain | cadastre na aba "Chaves" da coluna direita, ou renomeie para coincidir com o pipeline |
| `正则未匹配: temp=...` | a regex não corresponde à entrada | valide antes com `regex_match` e só depois pegue o grupo de captura |

Ordem de diagnóstico: primeiro veja no trace da prévia **em qual passo o valor principal mudou de tipo e para qual**, depois em qual passo o erro parou —
erros de preenchimento/chave sempre ocorrem no passo de criptografia/descriptografia, e não no processamento JSON seguinte.

## Consulta rápida de sintaxe

| Sintaxe | Significado |
|---|---|
| `base64_decode` | chamada sem argumentos que processa o valor principal, equivalente a `base64_decode(self)` |
| `let x = expr` | guarda um valor intermediário, o valor principal não muda |
| `f(a, b)` | argumentos posicionais |
| `f(key: ..., mode: ...)` | argumentos nomeados |
| `a \|> f` | usa `a` como entrada de `f` |
| `+` | concatenação de texto / de bytes (do mesmo tipo), soma de números |
| `hex_decode` / `bytes_of` / `text_of` | conversão explícita: hexadecimal→bytes, qualquer valor→bytes, qualquer valor→texto |
