---
title: Referência da linguagem de pipeline de exibição de mensagens - NetAssistant
description: "Sintaxe, tipos de valores, as 114 funções integradas, referência de chaves e semântica de gráficos do pipeline de exibição de mensagens do NetAssistant."
---

# Referência da linguagem de pipeline de exibição de mensagens

Este documento é o **contrato de capacidades da linguagem de pipeline** e corresponde item a item a `src/pipeline/registry.rs`:
as funções registradas na tabela precisam aparecer neste documento (há o teste de guarda `doc_covers_all_functions`),
e as funções listadas na documentação também precisam estar implementadas na tabela (caso contrário, a validação no momento de salvar reporta "função desconhecida").

Primeira vez usando? Recomendamos começar pelo [guia de primeiros passos e receitas](/pt-BR/pipeline-cookbook), criando o primeiro gráfico a partir de um frame real.

**Versão aplicável**: a partir da v1.6.0. Cada função e cada acessador de frame recebido indica a versão inicial
`(a partir da vX.Y.Z)`, que diz a partir de qual versão o recurso está disponível; ao adicionar funções é obrigatório incluir a entrada
correspondente, com o número da versão de lançamento (veja `skills/seo-docs/SKILL.md`).

**Versão online**: <https://netassistant.trydo.top/pt-BR/pipeline-language> (é este arquivo que a opção "ajuda de sintaxe"
do aplicativo exibe; ele é publicado junto com o pacote de instalação e funciona offline).

Onde se aplica:

- a "visualização de dados" da lista de mensagens (descriptografar / analisar / extrair valor / formatar)
- as expressões dos eixos X e Y na caixa de diálogo de gráficos

O frame original é sempre a única fonte da verdade; a saída do pipeline é apenas uma visão derivada, que pode ser descartada e recalculada a qualquer momento.
Log, exportação, busca, favoritos e regras de resposta são todos baseados nos bytes originais e não são afetados pelo pipeline.

## 1. Passos e sintaxe

Uma linha por passo, `steps` é um array de strings. Linhas vazias e linhas iniciadas por `#` ou `//` são ignoradas.

```
let 名称 = 表达式        绑定变量，主值不变
set("/a/b", 表达式)      写回主值（主值必须是 JSON，文本会先尝试解析）
表达式                   求值结果成为新的主值
```

As expressões suportam:

- literais: inteiros (incluindo `0x1F`, `0b1010`), decimais, strings (aspas simples/duplas, com suporte a `\n`, `\x41`), `true`, `false`, `null`
- variáveis: `self` (valor principal atual), nomes vinculados com `let`, `secret.nome` (chave), `rx.received_at`, `rx.len`, `rx.data`
- chamadas de função: argumentos posicionais e nomeados, por exemplo `aes_decrypt(key: hex_decode(secret.device_key), mode: "cbc")`
- índice: `split(self, ",")[1]`, com suporte a arrays/objetos JSON, texto e bytes
- pipeline: `valor |> função(argumentos)`, o valor da esquerda se torna automaticamente o primeiro argumento; em `get` / `set` / `del` / `has`
  o primeiro parâmetro é um caminho JSON, e na forma de pipeline o valor da esquerda é o "objeto consultado": `json_parse |> get("/a")`
- operações: `+ - * / %`, comparação, `&& || !`, ternário `? :`, parênteses; `+` concatena **texto** e
  justapõe **bytes** (`hex_decode(secret.mk) + hex_decode(factor)` = `MK‖factor`)

Exemplo (o dispositivo reporta: dentro do pacote Base64 há ciphertext AES-CBC de uma camada, a saída é JSON, e então acrescentamos uma coluna com o atraso até o armazenamento):

```
# Uma linha inteira iniciada por # ou // é um comentário
base64_decode
aes_decrypt(key: hex_decode(secret.device_key), mode: "cbc", iv_hex: "000102030405060708090a0b0c0d0e0f", padding: "pkcs7")
json_parse
let t = get("/ts")
let delay = seconds_between(rx.received_at, parse_time(t, "%Y-%m-%d %H:%M:%S"))
set("/delay_s", delay)
```

## 2. Tipos de valor

O tipo do valor principal muda conforme os passos e não é forçado a JSON:

| Tipo | Descrição | Origem típica |
|---|---|---|
| `bytes` | bytes brutos | início do pipeline, resultado de descriptografia/decodificação |
| `secret` | texto original da chave (sensível) | `secret.nome`, converta para bytes com `hex_decode` |
| `text` | texto UTF-8 | `base64_decode`, `decode_charset`, `time_format` |
| `json` | JSON estruturado | `json_parse`, `get`, `set`, `jwt_decode` |
| `number` | valor numérico (f64) | leitura binária, aritmética, diferença de tempo |

Funções de conversão (nos dois sentidos): `json_parse`, `json_stringify`, `text_of`, `bytes_of`, `json_wrap`, `typeof`.

## 3. Acessadores de frame recebido

| Nome | Descrição |
|---|---|
| `rx.received_at` | instante de recebimento (epoch em segundos, pode ser usado em diferenças de tempo e no eixo X de gráficos) (a partir da v1.6.0) |
| `rx.len` | número de bytes do frame original (a partir da v1.6.0) |
| `rx.data` | bytes do frame original (a partir da v1.6.0) |
| `rx.u8(offset)` / `rx.i8(offset)` | 8 bits no deslocamento (a partir da v1.6.0) |
| `rx.u16be(offset)` / `rx.u16le(offset)` | 16 bits (big-endian/little-endian) (a partir da v1.6.0) |
| `rx.i16be(offset)` / `rx.i16le(offset)` | 16 bits com sinal (a partir da v1.6.0) |
| `rx.u32be(offset)` / `rx.u32le(offset)` | 32 bits (a partir da v1.6.0) |
| `rx.i32be(offset)` / `rx.i32le(offset)` | 32 bits com sinal (a partir da v1.6.0) |
| `rx.u64be(offset)` / `rx.u64le(offset)` | 64 bits (a partir da v1.6.0) |
| `rx.i64be(offset)` / `rx.i64le(offset)` | 64 bits com sinal (a partir da v1.6.0) |
| `rx.f32be(offset)` / `rx.f32le(offset)` | ponto flutuante de 32 bits (a partir da v1.6.0) |
| `rx.f64be(offset)` / `rx.f64le(offset)` | ponto flutuante de 64 bits (a partir da v1.6.0) |
| `rx.bit(index)` | um bit específico (0/1) (a partir da v1.6.0) |
| `rx.bits(start, width)` | campo de bits (a partir da v1.6.0) |

Leituras binárias sempre leem os bytes brutos `rx` e não analisam a string exibida em hexadecimal (a projeção de exibição é derivada).

## 4. Tabela de funções

### Conversão de tipos

- `json_parse` — analisa texto/bytes como JSON; o valor principal passa a ser JSON (a partir da v1.6.0)
- `json_stringify` — serializa o valor principal em texto JSON (o segundo parâmetro `true` deixa o texto identado) (a partir da v1.6.0)
- `text_of` — obtém texto: `text_of()` é o texto do valor principal atual, `text_of(path)` obtém o texto de um campo JSON (a partir da v1.6.0)
- `bytes_of` — converte o valor principal em bytes, para uso em criptografia/checksum/saída hexadecimal (a partir da v1.6.0)
- `json_wrap` — envolve qualquer valor em um objeto JSON: `json_wrap("data", self)` (a partir da v1.6.0)
- `typeof` — retorna o nome do tipo do valor: bytes/text/json/number (a partir da v1.6.0)

### Codificação e decodificação

- `base64_encode` — codificação Base64 (segundo parâmetro standard/url/nopad) (a partir da v1.6.0)
- `base64_decode` — decodificação Base64 (tolera quebras de linha e preenchimento ausente) (a partir da v1.6.0)
- `hex_encode` — codificação hexadecimal (segundo parâmetro `false` gera minúsculas) (a partir da v1.6.0)
- `hex_decode` — decodificação hexadecimal, tolera separadores com espaço/0x/dois-pontos/hífen (a partir da v1.6.0)
- `decode_charset` — decodifica por charset: `decode_charset(data, "gbk")` (a partir da v1.6.0)
- `encode_charset` — codifica por charset: `encode_charset(text, "gbk")` (a partir da v1.6.0)
- `url_encode` — codificação percentual de URL (a partir da v1.6.0)
- `url_decode` — decodificação percentual de URL (a partir da v1.6.0)
- `bcd_decode` — decodificação BCD (com o segundo parâmetro `high` / `high_first` / `ab` o meio-byte alto vem primeiro; nos demais casos o baixo vem primeiro) (a partir da v1.6.0)
- `bcd_encode` — codificação BCD (segundo parâmetro `true` significa meio-byte baixo primeiro; omitido ou `false` significa meio-byte alto primeiro) (a partir da v1.6.0)
- `gzip_decode` — descompressão gzip (a partir da v1.6.0)
- `zlib_decode` — descompressão zlib (a partir da v1.6.0)
- `deflate_decode` — descompressão deflate (a partir da v1.6.0)
- `gzip_encode` — compressão gzip (a partir da v1.6.0)
- `unescape_c` — restaura escapes no estilo C (`\x41`, `\r\n`); `\xNN` é byte bruto,
  e quando o resultado não é UTF-8 válido ele permanece `bytes` (é possível seguir com `decode_charset` / `hex_encode`) (a partir da v1.6.0)
- `jwt_decode` — decodifica o JWT em `{header, payload}` (apenas decodifica, não valida a assinatura) (a partir da v1.6.0)

### Criptografia simétrica

### Referência de chaves (`secret.nome`)

As chaves ficam no keychain do sistema; o que `secret.nome` traz dentro do pipeline é o **texto original da chave**,
e como interpretá-lo é decidido pela escrita explícita no pipeline (sem adivinhar formato, sem prefixo):

```
sm4_decrypt(c1, key: hex_decode(secret.device_kp), mode: "cbc", iv_hex: "0000…", padding: "pkcs7")
let kout = slice(hex_decode(sm3(hex_decode(secret.mk) + hex_decode(f))), 0, 16)
```

Com senha em texto, passe direto: `sm4_decrypt(…, key: secret.passphrase, …)` (text é tratado como bytes UTF-8).

- o keychain só guarda strings: o que está no campo de entrada é o que `secret.nome` retorna
- os valores de chave servem apenas para cálculo: a prévia intermediária mostra `***` e ele **não pode ser a saída final do pipeline** (gera erro);
  assim que participa de uma operação (`hex_decode`, `bytes_of`, concatenação etc.) passa a ser tratado como um valor comum, o que equivale a desreferenciar explicitamente
- `len(secret.x)` é o **número de caracteres**; para obter bytes escreva `len(hex_decode(secret.x))`
- chaves referenciadas mas não cadastradas aparecem no aviso fixo da aba "Chaves" na coluna direita do editor e, em tempo de execução, na mensagem
  `密钥 'x' 未设置`

As funções de criptografia/descriptografia aceitam argumentos nomeados:

- `key`: a chave (bytes, ou texto como UTF-8; em hexadecimal escreva `hex_decode(...)`)
- `mode`: `ecb` / `cbc` / `ctr` / `cfb` / `ofb` / `gcm`
- `padding`: `pkcs7` / `zero` / `none` (ECB/CBC usam pkcs7 por padrão, os outros usam none;
  `ctr` / `cfb` / `ofb` / `gcm` não aceitam preenchimento diferente de `none`, e informar um gera erro)
- `iv` / `iv_hex` / `nonce` / `nonce_hex`: IV de CBC/CTR/CFB/OFB, nonce de GCM
- `aad` / `aad_hex`: dados adicionais autenticados do GCM
- `tag` / `tag_len`: etiqueta de autenticação do GCM (16 bytes por padrão, no final do ciphertext; `tag` é sempre
  interpretado como hexadecimal e o comprimento precisa coincidir com `tag_len`)
- `data`: o primeiro argumento posicional (por padrão, o valor principal)

| Função | Descrição |
|---|---|
| `sm4_encrypt` | criptografia SM4 (chave de 16 bytes) (a partir da v1.6.0) |
| `sm4_decrypt` | descriptografia SM4 (a partir da v1.6.0) |
| `aes_encrypt` | criptografia AES (chave de 16/24/32 bytes) (a partir da v1.6.0) |
| `aes_decrypt` | descriptografia AES (a partir da v1.6.0) |
| `des3_encrypt` | criptografia 3DES (ECB/CBC) (a partir da v1.6.0) |
| `des3_decrypt` | descriptografia 3DES (a partir da v1.6.0) |
| `chacha20_encrypt` | criptografia ChaCha20 (nonce de 12 bytes) (a partir da v1.6.0) |
| `chacha20_decrypt` | descriptografia ChaCha20 (a partir da v1.6.0) |
| `chacha20_poly1305_encrypt` | criptografia autenticada ChaCha20-Poly1305 (etiqueta de 16 bytes anexada após o ciphertext) (a partir da v1.6.0) |
| `chacha20_poly1305_decrypt` | descriptografia autenticada ChaCha20-Poly1305 (a partir da v1.6.0) |
| `derive_key` | derivação de chave: `derive_key("sha256", senha, 16)` (a partir da v1.6.0) |

### Resumo e checksum

- `md5` — resumo MD5 (hexadecimal minúsculo) (a partir da v1.6.0)
- `sha1` — resumo SHA1 (hexadecimal minúsculo) (a partir da v1.6.0)
- `sha256` — resumo SHA256 (hexadecimal minúsculo) (a partir da v1.6.0)
- `sha512` — resumo SHA512 (hexadecimal minúsculo) (a partir da v1.6.0)
- `sm3` — resumo SM3 (hexadecimal minúsculo) (a partir da v1.6.0)
- `hmac_sha256` — HMAC-SHA256(key, data) (a partir da v1.6.0)
- `hmac_sha1` — HMAC-SHA1(key, data) (a partir da v1.6.0)
- `hmac_sm3` — HMAC-SM3(key, data) (a partir da v1.6.0)
- `crc32` — CRC32/ISO-HDLC (hexadecimal minúsculo) (a partir da v1.6.0)
- `crc16_modbus` — CRC16/MODBUS (hexadecimal minúsculo) (a partir da v1.6.0)
- `crc16_ccitt` — CRC16/CCITT-FALSE (hexadecimal minúsculo) (a partir da v1.6.0)
- `xor_sum` — checksum XOR (BCC, hexadecimal minúsculo) (a partir da v1.6.0)
- `sum8` — checksum de soma acumulada (hexadecimal minúsculo) (a partir da v1.6.0)
- `lrc` — Modbus LRC (hexadecimal minúsculo) (a partir da v1.6.0)

### Texto

- `trim` — remove espaços em branco do início e do fim (a partir da v1.6.0)
- `ltrim` — remove espaços em branco à esquerda (a partir da v1.6.0)
- `rtrim` — remove espaços em branco à direita (a partir da v1.6.0)
- `upper` — converte para maiúsculas (a partir da v1.6.0)
- `lower` — converte para minúsculas (a partir da v1.6.0)
- `split` — divide por separador em um array JSON: `split(self, ",")` (a partir da v1.6.0)
- `join` — junta um array JSON em texto: `join(arr, ",")` (a partir da v1.6.0)
- `substr` — `substr(s, start, len?)` (a partir da v1.6.0)
- `replace` — `replace(s, texto_antigo, texto_novo)` (a partir da v1.6.0)
- `contains` — teste de contenção (retorna 0/1) (a partir da v1.6.0)
- `starts_with` — teste de prefixo (retorna 0/1) (a partir da v1.6.0)
- `ends_with` — teste de sufixo (retorna 0/1) (a partir da v1.6.0)
- `regex_match` — se a regex corresponde (retorna 0/1) (a partir da v1.6.0)
- `regex_capture` — obtém o N-ésimo grupo de captura da regex (padrão 1) (a partir da v1.6.0)
- `regex_replace` — substituição por regex (a partir da v1.6.0)
- `format` — formata segundo placeholders `{}`: `format("t={}", x)` (a partir da v1.6.0)
- `pad` — `pad(s, largura, caractere_de_preenchimento)` (a partir da v1.6.0)

### Numérico

- `int` — converte para inteiro: `int(v)` ou `int(v, 16)` (a partir da v1.6.0)
- `float` — converte para numérico (a partir da v1.6.0)
- `to_hex` — converte número em texto hexadecimal (maiúsculo) (a partir da v1.6.0)
- `round` — arredonda (a partir da v1.6.0)
- `floor` — arredonda para baixo (a partir da v1.6.0)
- `ceil` — arredonda para cima (a partir da v1.6.0)
- `abs` — valor absoluto (a partir da v1.6.0)
- `min` — menor valor (a partir da v1.6.0)
- `max` — maior valor (a partir da v1.6.0)
- `clamp` — `clamp(x, limite_inferior, limite_superior)` (a partir da v1.6.0)
- `scale` — conversão linear: `scale(x, k, b) = x*k + b` (a partir da v1.6.0)

### Binário

- `len` — número de bytes / de caracteres / comprimento do array (a partir da v1.6.0)
- `at` — obtém o i-ésimo byte: `at(i)` ou `at(data, i)` (a partir da v1.6.0)
- `slice` — corta bytes: `slice(start, end)` ou `slice(data, start, end)` (a partir da v1.6.0)
- `u8` — lê 8 bits sem sinal no deslocamento (a partir da v1.6.0)
- `i8` — lê 8 bits com sinal no deslocamento (a partir da v1.6.0)
- `u16be` — 16 bits sem sinal big-endian (a partir da v1.6.0)
- `u16le` — 16 bits sem sinal little-endian (a partir da v1.6.0)
- `i16be` — 16 bits com sinal big-endian (a partir da v1.6.0)
- `i16le` — 16 bits com sinal little-endian (a partir da v1.6.0)
- `u32be` — 32 bits sem sinal big-endian (a partir da v1.6.0)
- `u32le` — 32 bits sem sinal little-endian (a partir da v1.6.0)
- `i32be` — 32 bits com sinal big-endian (a partir da v1.6.0)
- `i32le` — 32 bits com sinal little-endian (a partir da v1.6.0)
- `u64be` — 64 bits sem sinal big-endian (a partir da v1.6.0)
- `u64le` — 64 bits sem sinal little-endian (a partir da v1.6.0)
- `i64be` — 64 bits com sinal big-endian (a partir da v1.6.0)
- `i64le` — 64 bits com sinal little-endian (a partir da v1.6.0)
- `f32be` — ponto flutuante de 32 bits big-endian (a partir da v1.6.0)
- `f32le` — ponto flutuante de 32 bits little-endian (a partir da v1.6.0)
- `f64be` — ponto flutuante de 64 bits big-endian (a partir da v1.6.0)
- `f64le` — ponto flutuante de 64 bits little-endian (a partir da v1.6.0)
- `bit` — obtém um bit específico (`bit(3)` ou `bit(data, 3)`) (a partir da v1.6.0)
- `bits` — obtém um campo de bits (`bits(value, start, width)`) (a partir da v1.6.0)

### JSON

- `get` — obtém valor por caminho RFC 6901: `get("/data/temp")` (a partir da v1.6.0)
- `set` — escreve de volta no JSON: `set("/data/x", 1)` (o nó pai precisa existir) (a partir da v1.6.0)
- `del` — remove um campo JSON (a partir da v1.6.0)
- `has` — se o caminho existe (retorna 0/1) (a partir da v1.6.0)
- `keys` — array com os nomes das chaves do objeto (a partir da v1.6.0)
- `merge` — mescla rasa de dois objetos JSON (a partir da v1.6.0)

Escape RFC 6901: `~1` representa `/`, `~0` representa `~`.

### Tempo

- `now` — hora atual (epoch em segundos) (a partir da v1.6.0)
- `parse_time` — analisa tempo por formato: `parse_time(text, "%Y-%m-%d %H:%M:%S")` (a partir da v1.6.0)
- `time_format` — gera texto de hora local segundo o formato (a partir da v1.6.0)
- `minutes_between` — diferença de tempo (minutos, a - b) (a partir da v1.6.0)
- `seconds_between` — diferença de tempo (segundos, a - b) (a partir da v1.6.0)
- `epoch_ms` — converte para epoch em milissegundos (a partir da v1.6.0)
- `fmt_delta` — texto da diferença de tempo (por exemplo 1m 5s) (a partir da v1.6.0)
- `today_at` — instante h:m de hoje no horário local (epoch em segundos) (a partir da v1.6.0)

Valores de tempo podem ser epoch em segundos (numérico) ou texto de tempo reconhecível (RFC3339, `%Y-%m-%d %H:%M:%S` etc.).

### Lógica

- `if` — `if(condição, valor_verdadeiro, valor_falso)` (a partir da v1.6.0)
- `coalesce` — retorna o primeiro valor avaliável e não vazio (a partir da v1.6.0)

### Índice por etiquetas

O painel de funções filtra as funções por etiqueta; com várias etiquetas selecionadas usa-se a **união** delas, e depois
o resultado é cruzado com o termo de busca; por padrão só as primeiras etiquetas aparecem (as já selecionadas têm prioridade), e a seta no fim da linha expande todas:

`解密`, `加密`, `压缩`, `校验和`, `JSON`, `正则`, `时间`, `取字节`.

| Etiqueta | Funções cobertas |
|---|---|
| `解密` | `sm4_decrypt`, `aes_decrypt`, `des3_decrypt`, `chacha20_decrypt`, `chacha20_poly1305_decrypt` |
| `加密` | `sm4_encrypt`, `aes_encrypt`, `des3_encrypt`, `chacha20_encrypt`, `chacha20_poly1305_encrypt` |
| `压缩` | `gzip_decode`, `zlib_decode`, `deflate_decode`, `gzip_encode` |
| `校验和` | `crc32`, `crc16_modbus`, `crc16_ccitt`, `xor_sum`, `sum8`, `lrc` |
| `JSON` | `json_parse`, `json_stringify`, `json_wrap`, `jwt_decode`, `get`, `set`, `del`, `has`, `keys`, `merge` |
| `正则` | `regex_match`, `regex_capture`, `regex_replace` |
| `时间` | `now`, `parse_time`, `time_format`, `minutes_between`, `seconds_between`, `epoch_ms`, `fmt_delta`, `today_at` |
| `取字节` | `len`, `at`, `slice`, todas as leituras de largura fixa de `u8`…`f64le`, `bit`, `bits` |

As etiquetas afetam apenas "como encontrar a função" e não mudam a semântica de avaliação; um clique duplo no nome da função insere o modelo de chamada na posição do cursor,
e as funções de criptografia/descriptografia ainda preenchem `key: hex_decode(secret.)` e deixam o cursor logo depois do ponto.

## 5. Tabela de capacidades por algoritmo

Algoritmo × modo × preenchimento é restringido pela tabela estática de `src/pipeline/codec/algo.rs`, com validação já no momento de salvar.

| Algoritmo | Modo | Preenchimento | Tamanho da chave | Nível |
|---|---|---|---|---|
| SM4 | ecb / cbc / ctr / cfb / ofb / gcm | pkcs7 / zero / none | 16 | P0 |
| AES | ecb / cbc / ctr / cfb / ofb / gcm | pkcs7 / zero / none | 16 / 24 / 32 | P0 |
| 3DES | ecb / cbc | pkcs7 / zero / none | 24 | P1 |
| ChaCha20 | cifra de fluxo (nonce de 12 bytes) | — | 32 | P1 |
| ChaCha20-Poly1305 | AEAD (nonce de 12 bytes) | — | 32 | P1 |

GCM não aceita preenchimento de bloco e a etiqueta tem 16 bytes por padrão; na descriptografia a etiqueta pode estar no final do ciphertext ou ser fornecida separadamente em `tag`.

## 6. Chaves

- o arquivo de configuração (`netassistant_config.json`) guarda apenas **os nomes das chaves** (`key_names`), não o material da chave.
- as chaves são **globais**: não ficam presas a uma conexão, e a mesma chave pode ser usada com `secret.nome` no pipeline de qualquer conexão;
  excluir a conexão também não apaga a chave.
- as chaves ficam no keychain do sistema: Gerenciador de Credenciais do Windows / Keychain do macOS, com entrada nomeada `NetAssistant/{nome_da_chave}`.
- ambientes sem keychain degradam para um `secrets.json` em texto plano no diretório de configuração, e a interface e os logs avisam isso claramente.
- o conteúdo da chave é guardado como está: se for hexadecimal, decodifique com `hex_decode(secret.nome)`; se for uma senha, passe direto;
  não há prefixos como `hex:` / `text:`
- recomenda-se usar apenas letras, números e sublinhado no nome da chave: `secret.nome` precisa ser escrito como um identificador,
  e nomes com espaços ou caracteres chineses não podem ser referenciados no pipeline.
- a aba "Chaves" na coluna direita do editor de pipeline permite cadastrar / sobrescrever / excluir chaves e coloca no topo os nomes de chave
  "referenciados nos passos, mas ainda não cadastrados"; basta um clique para completar.
- uma chave referenciada mas não cadastrada não bloqueia o salvamento; ela só falha ao executar esse passo.
- a lista de nomes de chaves serve apenas para exibição na UI; a configuração exportada naturalmente não contém material de chave.

## 7. Três estados e critérios dos gráficos

- o estado é contado na **janela de retenção atual** e apenas no **sentido de recebimento**: sucesso / falha (N-ésimo passo) / não processado.
- "não processado" inclui: pipeline não habilitado, proteção contra flood quando um lote passa de 1000 mensagens, e o sentido de envio.
- a série do gráfico é um buffer circular independente, que não é descartado junto com a janela de retenção de mensagens (`keep_last`); a capacidade é determinada pelo "máximo de pontos" do gráfico.
- `x` / `y` do gráfico também são expressões: `self` é o valor principal do pipeline e `rx` são os bytes originais; caminhos JSON são apenas açúcar sintático de `get()`.
- depois de trocar o pipeline / alterar uma chave / editar passos, a janela de mensagens e as séries dos gráficos são recalculadas (pontos antigos são descartados pela impressão digital).

### 7.1 Relação entre as expressões do gráfico e o pipeline

Gráfico e pipeline usam a **mesma linguagem**: o mesmo parser, a mesma tabela de funções, o mesmo `self` / `rx.*` / índices / `|>`.
As diferenças são apenas duas:

| Diferença | Pipeline | x / y do gráfico |
|---|---|---|
| Estrutura | vários passos, com `let` / `set` | **uma única expressão**, sem `let` e sem várias linhas |
| Localização do erro | `passo N, coluna M: …` | `eixo X / eixo Y, coluna M: …` (sem número de passo) |

Por isso, para "primeiro analisar e depois extrair o campo" no gráfico, use uma **expressão de pipeline** em vez de vários passos:

```
float(json_parse["a"])            # o valor principal é o texto {"a":67}
float(json_parse["data"]["temp"]) # campos aninhados descem nível a nível com []
float(get("/data/temp"))          # equivalente quando o valor principal já é JSON
```

Acesso a membro como `self.a` **não existe** e gera o erro "identificador não definido (acesso a membro não suportado)".

### 7.2 Configuração sem digitar expressões

Na caixa de diálogo de gráficos também dá para configurar sem escrever nada:

- **Campos**: os eixos X e Y têm cada um um "Campos", que agrupa tempo e índice, valor principal, offsets nos bytes originais e os
  campos JSON da **última mensagem recebida**; um clique insere na posição do cursor (nos acessos por byte o cursor para no offset).
- **Modelos**: valor único / campo JSON / binário de 16 bits / comprimento do frame; um clique preenche as duas colunas.
- **Teste rápido**: avalia na hora com a última mensagem recebida e mostra o valor obtido, o instante e a origem dos dados,
  ou o motivo da falha.
- **Ajuda de sintaxe**: compartilha o mesmo documento do editor de pipeline (este arquivo, embutido offline).
- **Menu de contexto**: clique com o botão direito em uma bolha de mensagem → "Definir como eixo Y do gráfico", para
  escolher direto entre os campos dessa mensagem.

## 8. Reservado para P2 (v1.1, indisponível)

As funções abaixo apenas estão registradas, não implementadas; usá-las em um pipeline gera o erro "recurso reservado para P2" no momento de salvar:

`sm2_decrypt`, `sm2_sign`, `zuc_encrypt`, `rc4`, `rsa_decrypt`, `hkdf`, `pbkdf2`,
`base32_decode`, `base58_decode`, `cbor_decode`, `msgpack_decode`, `der_fields`,
`to_tz`, `map`, `filter`, `pluck`, `sort`.

Explicitamente não suportados: SM1 (algoritmo não público), SM9 (criptografia baseada em identidade, sem implementação em Rust puro), Protobuf (requer schema externo).
