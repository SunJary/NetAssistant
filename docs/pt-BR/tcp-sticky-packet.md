---
title: "Sticky packets TCP - Causas e soluções"
description: "Por que ocorrem sticky e split packets no TCP, quatro soluções de framing na camada de aplicação (comprimento fixo, delimitador, prefixo de comprimento, JSON) e como depurá-las."
head:
  - - script
    - type: application/ld+json
    - |
      {
        "@context": "https://schema.org",
        "@graph": [
          {
            "@type": "Article",
            "headline": "Sticky packets TCP: causas, quatro soluções e depuração",
            "description": "Explica por que ocorrem sticky e split packets no TCP, compara framing de comprimento fixo, delimitador, prefixo de comprimento e autodescritivo, e mostra como depurar.",
            "inLanguage": "pt-BR",
            "datePublished": "2026-11-11",
            "dateModified": "2026-11-11",
            "author": { "@type": "Organization", "name": "NetAssistant" },
            "publisher": { "@type": "Organization", "name": "NetAssistant" },
            "mainEntityOfPage": "https://netassistant.trydo.top/pt-BR/tcp-sticky-packet"
          },
          {
            "@type": "FAQPage",
            "mainEntity": [
              {
                "@type": "Question",
                "name": "Qual é a diferença entre sticky e split packets?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Sticky packets juntam várias mensagens em uma única leitura; split packets dividem uma mensagem entre leituras. Ambos significam que a aplicação não definiu os limites das mensagens."
                }
              },
              {
                "@type": "Question",
                "name": "Por que funciona localmente mas falha em produção?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Testes locais costumam ter escritas pequenas e intervalos grandes, então um send tende a corresponder a um recv. Em produção, Nagle, coalescência de buffers, latência e concorrência alteram os limites de leitura."
                }
              },
              {
                "@type": "Question",
                "name": "O prefixo de comprimento deve ser big-endian ou little-endian?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Qualquer um funciona se ambos os lados concordarem, mas a ordem de bytes de rede big-endian é a convenção comum. Use um inteiro sem sinal de 4 bytes e imponha um tamanho máximo de frame."
                }
              },
              {
                "@type": "Question",
                "name": "Que delimitador devo usar?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Escolha uma sequência que não possa aparecer no payload. Protocolos de texto normalmente usam \\n ou \\r\\n; se o payload puder contê-la, escape-a ou use um prefixo de comprimento."
                }
              },
              {
                "@type": "Question",
                "name": "Por que o HTTP não tem sticky packets?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "O HTTP define os limites das mensagens na camada de aplicação com Content-Length, codificação chunked ou frames com prefixo de comprimento."
                }
              },
              {
                "@type": "Question",
                "name": "O UDP tem sticky packets?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Não. O UDP preserva os limites das mensagens, mas pode perder, reordenar ou duplicar datagramas e fragmentar acima do MTU."
                }
              }
            ]
          }
        ]
      }
---

# Sticky packets TCP: causas, quatro soluções e depuração

**Resposta curta**: o TCP é um fluxo de bytes e não preserva limites de mensagem. Sticky packets não são um bug do TCP; elas acontecem quando a aplicação não definiu onde uma mensagem começa e termina. A solução é framing na camada de aplicação: comprimento fixo, delimitador, prefixo de comprimento ou um formato autodescritivo.

## Como se parecem sticky e split packets

Suponha que um cliente envie três mensagens:

```text
Message A: hello
Message B: world
Message C: netassistant
```

Um receptor que chama `recv` pode ver:

| Caso | Conteúdo retornado por um recv | Sintoma |
| ---- | ---- | ---- |
| Normal | `hello`, `world`, `netassistant` em três leituras | Esperado |
| Sticky | `helloworldnetassistant` em uma leitura | Várias mensagens mescladas |
| Split | `hel`, depois `loworld` | Uma mensagem dividida |
| Misto | `hellowor`, depois `ldnetassistant` | Ambos ao mesmo tempo |

Sticky e split packets são o mesmo problema: **o receptor não consegue determinar os limites da mensagem apenas pelo fluxo de bytes**.

## Por que acontece

- **O TCP é um fluxo de bytes**: ele garante bytes ordenados e confiáveis, não os limites de `write` do remetente
- **Algoritmo de Nagle**: escritas pequenas podem ser coalescidas antes da transmissão
- **Limites de MSS/MTU**: mensagens grandes são segmentadas na camada IP/TCP
- **Buffer de recebimento**: o kernel pode mesclar várias chegadas, então um `recv` pode retornar várias mensagens
- **Escritas consecutivas**: um loop de pequenas chamadas `send` é um gatilho comum

O ponto principal: desabilitar o Nagle ou dormir entre envios só reduz a probabilidade. Não garante que um `send` corresponda a um `recv`.

## Quatro soluções de framing

### 1. Comprimento fixo

Toda mensagem tem o mesmo comprimento, preenchida com espaços ou zeros se necessário.

- Prós: mais simples e rápido de analisar
- Contras: desperdiça banda e é inflexível
- Melhor para: comandos binários de formato fixo e protocolos industriais legados

### 2. Delimitador

Use um caractere ou sequência especial como marcador de fim, como `\n`, `\r\n`, `\0` ou um delimitador personalizado.

- Prós: legível e fácil de inspecionar
- Contras: o conteúdo precisa escapar o delimitador; não é adequado para dados binários
- Melhor para: comandos AT, logs, JSON Lines e outros protocolos de texto

### 3. Prefixo de comprimento

Prefixe cada mensagem com um campo de comprimento de tamanho fixo. O receptor lê primeiro o comprimento e depois exatamente aquela quantidade de bytes de payload.

```text
+----------+------------------+
| 4B length|   N bytes payload |
+----------+------------------+
```

- Prós: compatível com binário, eficiente e sem ambiguidade
- Contras: ambos os lados devem concordar sobre ordem de bytes, tamanho do campo e comprimento máximo de frame
- Melhor para: protocolos binários personalizados, RPC, protocolos de jogos e protocolos de dispositivos IoT

### 4. Formato autodescritivo

Use JSON, Protobuf ou MessagePack para que o parser saiba quando um objeto completo termina. Observe que JSON sobre TCP ainda precisa de framing, normalmente uma quebra de linha ou um prefixo de comprimento.

- Prós: extensível e fácil de evoluir
- Contras: maior custo de análise; JSON é verboso
- Melhor para: configuração, mensagens de negócio e APIs de depuração

### Comparação

| Solução | Limite | Prós | Contras | Uso típico |
| ---- | ---- | ---- | ---- | ---- |
| Comprimento fixo | Contagem fixa de bytes | Mais simples, mais rápido | Inflexível, desperdiça | Comandos fixos |
| Delimitador | Caractere especial | Legível | Precisa de escape, não é seguro para binário | Protocolos de texto, logs |
| Prefixo de comprimento | Campo de comprimento | Compatível com binário, eficiente | Ordem de bytes e limites precisam ser definidos | Protocolos binários personalizados |
| Autodescritivo | A própria estrutura | Extensível | Custo e tamanho da análise | Mensagens JSON/Protobuf |

## Exemplos de código

### Prefixo de comprimento: receptor em Python

```python
import struct

MAX_FRAME = 1024 * 1024  # 1 MiB, prevents memory abuse

def recv_exact(sock, n):
    buf = b""
    while len(buf) < n:
        chunk = sock.recv(n - len(buf))
        if not chunk:
            raise ConnectionError("connection closed")
        buf += chunk
    return buf

def recv_frame(sock):
    header = recv_exact(sock, 4)
    (length,) = struct.unpack(">I", header)  # big-endian uint32
    if length > MAX_FRAME:
        raise ValueError(f"frame too large: {length}")
    return recv_exact(sock, length)
```

O remetente escreve `struct.pack(">I", len(payload)) + payload`.

### Delimitador: dividir por quebra de linha

```python
buffer = b""

while True:
    chunk = sock.recv(4096)
    if not chunk:
        break
    buffer += chunk
    while b"\n" in buffer:
        line, buffer = buffer.split(b"\n", 1)
        handle(line)  # process one complete line
```

Mantenha a cauda incompleta em `buffer`; não a limpe após cada `recv`.

## Depurando sticky packets com o NetAssistant

O NetAssistant fornece quatro decodificadores do lado do recebimento, para que você compare bytes brutos com mensagens enquadradas:

1. Crie uma conexão cliente ou servidor TCP
2. Escolha **Bruto / Delimitado por linha / Prefixo de comprimento / JSON** como decodificador
3. Envie tráfego de teste e verifique se a visão de recebimento divide as mensagens corretamente
4. Mude para o modo hexadecimal para inspecionar campos de comprimento, delimitadores e ordem de bytes
5. Use busca, favoritos e exportação para investigar sessões de longa duração

![Configurações do decodificador TCP do NetAssistant](../../assets/screenshots/en/screenshot_tcp_decoder.png)

O decodificador de prefixo de comprimento precisa do tamanho do campo e da ordem de bytes; o decodificador de linha precisa de um delimitador; o decodificador JSON enquadra objetos JSON completos.

## Equívocos comuns

- **"Sticky packets são um bug do TCP"**: não. O TCP fornece um fluxo de bytes; o framing pertence à aplicação
- **"Um buffer de recebimento maior corrige"**: o tamanho do buffer muda o timing, não os limites das mensagens
- **"Durma após cada envio"**: só reduz a probabilidade, não garante a correção
- **"O UDP também tem sticky packets"**: o UDP é orientado a datagramas e preserva os limites das mensagens; ele tem problemas de perda, reordenação e fragmentação
- **"O HTTP não tem problema, então o TCP está bem"**: o HTTP define Content-Length, codificação chunked ou comprimentos de frame. Isso é exatamente framing na camada de aplicação

## FAQ

### Qual é a diferença entre sticky e split packets?

Sticky packets juntam várias mensagens em uma única leitura; split packets dividem uma mensagem entre leituras. Ambos significam que a aplicação não definiu os limites das mensagens.

### Por que funciona localmente mas falha em produção?

Testes locais costumam ter escritas pequenas e intervalos grandes, então um `send` tende a corresponder a um `recv`. Em produção, Nagle, coalescência de buffers, latência e concorrência alteram os limites de leitura.

### O prefixo de comprimento deve ser big-endian ou little-endian?

Qualquer um funciona se ambos os lados concordarem, mas a ordem de bytes de rede big-endian é a convenção comum. Use um inteiro sem sinal de 4 bytes e imponha um tamanho máximo de frame.

### Que delimitador devo usar?

Escolha uma sequência que não possa aparecer no payload. Protocolos de texto normalmente usam `\n` ou `\r\n`; se o payload puder contê-la, escape-a ou use um prefixo de comprimento.

### Por que o HTTP não tem sticky packets?

O HTTP define os limites das mensagens na camada de aplicação com `Content-Length`, codificação chunked ou frames com prefixo de comprimento.

### O UDP tem sticky packets?

Não. O UDP preserva os limites das mensagens, mas pode perder, reordenar ou duplicar datagramas e fragmentar acima do MTU.

## Páginas relacionadas

- [Guia de depuração TCP/UDP](/pt-BR/guide/tcp-udp)
- [Ferramenta de depuração TCP](/pt-BR/tcp-debug-tool)
- [Todos os recursos](/pt-BR/features)
- [Comparativo da alternativa ao NetAssist](/pt-BR/compare/netassist)
- [Baixar o NetAssistant](/pt-BR/download)
