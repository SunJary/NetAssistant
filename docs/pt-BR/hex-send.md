---
title: "Envio em hexadecimal - Payloads HEX e conversão ASCII"
description: "Envie bytes brutos no modo hexadecimal, converta entre texto e hexadecimal byte a byte, escape bytes não imprimíveis e carregue payloads de arquivos. Gratuito e multiplataforma."
head:
  - - script
    - type: application/ld+json
    - |
      {
        "@context": "https://schema.org",
        "@graph": [
          {
            "@type": "SoftwareApplication",
            "name": "NetAssistant",
            "applicationCategory": "DeveloperApplication",
            "operatingSystem": "Windows 10+, macOS 10.15+, Linux",
            "description": "Uma ferramenta de depuração de rede com envio/recebimento hexadecimal, conversão byte a byte entre texto e hexadecimal, escape de bytes não imprimíveis e payloads de arquivo.",
            "url": "https://netassistant.trydo.top/pt-BR/hex-send",
            "downloadUrl": "https://github.com/SunJary/NetAssistant/releases",
            "license": "https://www.apache.org/licenses/LICENSE-2.0",
            "offers": { "@type": "Offer", "price": "0", "priceCurrency": "USD" }
          },
          {
            "@type": "FAQPage",
            "mainEntity": [
              {
                "@type": "Question",
                "name": "Qual é a diferença entre envio em texto e hexadecimal?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "O texto codifica a entrada como UTF-8; o hexadecimal a interpreta como bytes hexadecimais e os envia literalmente."
                }
              },
              {
                "@type": "Question",
                "name": "Como converter entre texto e hexadecimal?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Alternar os modos converte o payload inteiro; o menu de mensagens e a caixa de ferramentas oferecem conversões avulsas, byte a byte."
                }
              },
              {
                "@type": "Question",
                "name": "Como os bytes não imprimíveis são exibidos?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Eles são escapados como \\xNN, por exemplo 0x00 vira \\x00."
                }
              },
              {
                "@type": "Question",
                "name": "Posso enviar o conteúdo de um arquivo?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Sim. A fonte em arquivo suporta UTF-8 / GBK / ANSI com limite de 1 MiB."
                }
              },
              {
                "@type": "Question",
                "name": "Há suporte a envio hexadecimal por serial?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Não. O envio/recebimento hexadecimal funciona sobre TCP/UDP/MQTT; o NetAssistant não tem suporte a serial."
                }
              }
            ]
          }
        ]
      }
---

# Envio em hexadecimal: controle cada byte que você coloca na rede

O modo texto serve bem para JSON, comandos AT e logs, mas protocolos binários não entendem strings. Cabeçalhos de frame como `AA 55`, endereços de registrador como `0x00 0x0A` e terminadores como `0D 0A` precisam sair como bytes. O **modo hexadecimal** do NetAssistant envia bytes brutos — ele não envia os caracteres "AA 55" como texto.

> [Baixar o NetAssistant](/pt-BR/download) · [Ferramenta de depuração TCP](/pt-BR/tcp-debug-tool) · [Todos os recursos](/pt-BR/features)

![Envio e recebimento hexadecimal](../../assets/screenshots/en/screenshot_hex.png)

## Para quem é

- **Integração de protocolos binários**: cabeçalhos personalizados, comprimentos, bytes de comando e checksums
- **Comandos de dispositivos**: frames que contêm `0x00` ou dados não imprimíveis
- **Reprodução de protocolo**: cole um frame de uma captura ou manual e reenvie-o sem alterações
- **Verificação de checksum**: calcule um CRC antes de enviar e compare-o com a resposta

## Modo texto vs hexadecimal

| Modo | O que `41 42` envia | Melhor para |
| ---- | ---- | ---- |
| Texto | Bytes UTF-8 para `4`, `1`, espaço, `4`, `2` | JSON, comandos AT, logs legíveis |
| Hexadecimal | Os dois bytes `0x41` `0x42` | Frames binários, protocolos de comprimento fixo, checksums |

O erro mais comum é escrever um frame em hexadecimal mas esquecer de trocar o modo, então o par recebe uma string ASCII. Verifique o modo antes de enviar e confira o formato de exibição na área de recebimento.

## Conversão e escape

- Alternar a área de envio entre texto e hexadecimal converte o payload como UTF-8
- O menu de contexto da mensagem oferece **Convert to Hex / Convert to Text**, com o resultado em uma janela da qual você pode copiar
- O grupo Conversão da caixa de ferramentas tem blocos separados de texto → hexadecimal e hexadecimal → texto
- Bytes não imprimíveis são escapados como `\xNN`, e a conversão de ida e volta é byte a byte
- Seis checksums podem ser aplicados a uma seleção ou a uma mensagem inteira: XOR / Sum8 / LRC / CRC16-Modbus / CRC16-CCITT-FALSE / CRC32

![Conversão de texto e hexadecimal](../../assets/screenshots/en/screenshot_text_hex_convert.png)

## Um fluxo de envio completo

Tome um frame personalizado `AA 55 | comprimento | comando | dados | CRC16`:

1. Monte os bytes sem o checksum, por exemplo `AA 55 04 01 00 02 03 04`
2. Cole-os no grupo Checksum da caixa de ferramentas e leia o resultado do CRC16
3. Anexe o checksum na ordem de bytes que seu protocolo exige
4. Mude para o modo hexadecimal, cole o frame completo e envie
5. Mantenha a área de recebimento em exibição hexadecimal e compare a resposta byte a byte

Habilite o envio periódico para comandos repetidos, ou use regras de resposta para retornar um frame fixo quando os bytes da requisição corresponderem.

## Fonte em arquivo

Para frames longos exportados de firmware ou de uma captura de pacotes, pule a cópia e colagem manual: a fonte em arquivo carrega um arquivo local na área de envio, suporta decodificação UTF-8 / GBK / ANSI com prévia, mostra um tamanho de arquivo legível e aceita até **1 MiB** por arquivo.

## FAQ

### Qual é a diferença entre envio em texto e hexadecimal?

O texto codifica a entrada como UTF-8; o hexadecimal a interpreta como bytes hexadecimais e os envia literalmente.

### Como converter entre texto e hexadecimal?

Alternar os modos converte o payload inteiro; o menu de mensagens e a caixa de ferramentas oferecem conversões avulsas, byte a byte.

### Como os bytes não imprimíveis são exibidos?

Eles são escapados como `\xNN`, por exemplo `0x00` vira `\x00`.

### Posso enviar o conteúdo de um arquivo?

Sim. A fonte em arquivo suporta UTF-8 / GBK / ANSI com limite de 1 MiB.

### Há suporte a envio hexadecimal por serial?

Não. O envio/recebimento hexadecimal funciona sobre TCP/UDP/MQTT; o NetAssistant não tem suporte a serial.

## Páginas relacionadas

- [Depuração Modbus TCP](/pt-BR/modbus-tcp)
- [Ferramenta de depuração TCP](/pt-BR/tcp-debug-tool)
- [Sticky packets TCP](/pt-BR/tcp-sticky-packet)
- [Ferramenta de depuração de rede para Windows](/pt-BR/windows-network-debug-tool)
- [Todos os recursos](/pt-BR/features)
- [Baixar o NetAssistant](/pt-BR/download)
