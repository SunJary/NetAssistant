---
title: "Ferramenta de depuração TCP - Envio, recebimento e framing"
description: "Modos cliente e servidor TCP, IPv4/IPv6, quatro decodificadores de framing, payloads hexadecimais, envio periódico e regras de resposta. Gratuito para Windows, macOS e Linux."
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
            "description": "Uma ferramenta de depuração TCP leve com modos cliente e servidor, quatro decodificadores de framing, payloads hexadecimais, envio periódico e respostas automáticas.",
            "url": "https://netassistant.trydo.top/pt-BR/tcp-debug-tool",
            "downloadUrl": "https://github.com/SunJary/NetAssistant/releases",
            "license": "https://www.apache.org/licenses/LICENSE-2.0",
            "offers": { "@type": "Offer", "price": "0", "priceCurrency": "USD" }
          },
          {
            "@type": "FAQPage",
            "mainEntity": [
              {
                "@type": "Question",
                "name": "Que problemas uma ferramenta de depuração TCP resolve?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Alcançabilidade, framing correto das mensagens e validação rápida de respostas — o núcleo da maior parte do trabalho de integração TCP."
                }
              },
              {
                "@type": "Question",
                "name": "Por que os dados recebidos chegam grudados?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "O TCP é um fluxo de bytes sem limites de mensagem. Defina limites com quebras de linha, prefixos de comprimento ou JSON e selecione o decodificador correspondente."
                }
              },
              {
                "@type": "Question",
                "name": "Pode atuar como cliente e servidor ao mesmo tempo?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Sim, os dois modos são suportados, e o modo servidor pode gerenciar várias conexões de clientes."
                }
              },
              {
                "@type": "Question",
                "name": "Há suporte a IPv6?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Sim, os modos cliente e servidor funcionam com IPv4 e IPv6."
                }
              },
              {
                "@type": "Question",
                "name": "Há suporte a portas seriais ou sockets Unix?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Não. O NetAssistant trata apenas conexões de rede TCP/UDP/MQTT e não é uma ferramenta de porta serial."
                }
              }
            ]
          }
        ]
      }
---

# Ferramenta de depuração TCP: conectar, enquadrar e responder

A depuração TCP costuma travar em três pontos: a porta não conecta, os bytes recebidos parecem grudados, ou uma requisição não recebe resposta. O NetAssistant reúne os três em uma janela: conexões cliente e servidor, quatro decodificadores, regras de resposta e envio periódico.

> [Baixar o NetAssistant](/pt-BR/download) · [Guia de depuração TCP/UDP](/pt-BR/guide/tcp-udp) · [Todos os recursos](/pt-BR/features)

![Envio e recebimento do cliente TCP](../../assets/screenshots/en/screenshot_client.png)

## Para quem é

- **Desenvolvedores embarcados e de IoT**: depurem dispositivos TCP, gateways e DTUs
- **Desenvolvedores de backend**: enviem uma requisição bruta a um serviço interno sem escrever um script descartável
- **Integradores de protocolo**: inspecionem frames byte a byte em hexadecimal
- **Quem precisa simular um servidor**: escute em uma porta local e aguarde dispositivos conectarem

## Três modos de conexão

| Modo | Objetivo | Uso típico |
| ---- | ---- | ---- |
| Cliente TCP | Conectar a um endereço e porta remotos | Dispositivos, endpoints de serviço |
| Servidor TCP | Escutar em uma porta local e aceitar conexões | Simular uma plataforma ou serviço de dispositivo |
| Bind local | Escolher o endereço de origem ou a placa de rede | Hosts com várias placas, verificação de IP de origem |

Tanto IPv4 quanto IPv6 são suportados. O modo servidor mantém várias conexões de clientes, cada uma com sua própria visão de envio e recebimento.

## Corrigindo sticky packets: quatro decodificadores

O TCP não preserva limites de mensagem. O decodificador decide quando uma mensagem está completa. O NetAssistant oferece decodificadores bruto, linha, prefixo de comprimento e JSON para binário personalizado, protocolos de texto, TLV e JSON sobre TCP.

Escolher o decodificador errado é o motivo mais comum de mensagens parecerem grudadas. Os decodificadores afetam apenas a exibição e a divisão; eles não alteram os bytes enviados. Veja [Sticky packets TCP](/pt-BR/tcp-sticky-packet) para as regras de limite, os trade-offs e a solução de problemas.

![Configurações do decodificador TCP](../../assets/screenshots/en/screenshot_tcp_decoder.png)

## Envio e respostas automáticas

- **Modos texto / hexadecimal**: o texto é enviado como UTF-8; o hexadecimal envia bytes brutos, o que importa para frames que contêm `0x00` ou dados não imprimíveis
- **Terminação de linha**: herdar, nenhuma, LF ou CRLF, para você não precisar anexar quebras de linha manualmente
- **Envio periódico**: repita em intervalo fixo para heartbeats ou relatórios simulados de dispositivos
- **Regras de resposta**: case mensagens recebidas por bytes, JSON, regex ou checksum e responda automaticamente para emular um servidor
- **Fonte em arquivo**: carregue um payload de um arquivo local com decodificação UTF-8 / GBK / ANSI, até 1 MiB

![Regra de resposta automática](../../assets/screenshots/en/screenshot_reply_rule.png)

## Início rápido

1. Crie uma conexão e escolha cliente ou servidor TCP
2. Insira o endereço e a porta de destino, ou a porta local de escuta
3. Após conectar, escolha o decodificador que corresponde ao seu protocolo
4. Digite um payload e escolha o modo texto ou hexadecimal
5. Adicione uma regra de resposta para respostas automáticas, ou habilite o envio periódico
6. Use a busca para encontrar uma mensagem ou exporte o log como TXT / JSON / CSV

## Quando fazer teste de carga

Depois que as verificações funcionais passarem, use o [teste de carga TCP/UDP](/pt-BR/tcp-stress-test) integrado para medir QPS e latência p99 em vez de instalar JMeter ou wrk.

## FAQ

### Que problemas uma ferramenta de depuração TCP resolve?

Alcançabilidade, framing correto das mensagens e validação rápida de respostas — o núcleo da maior parte do trabalho de integração TCP.

### Por que os dados recebidos chegam grudados?

O TCP é um fluxo de bytes sem limites de mensagem. Defina limites com quebras de linha, prefixos de comprimento ou JSON e selecione o decodificador correspondente.

### Pode atuar como cliente e servidor ao mesmo tempo?

Sim, os dois modos são suportados, e o modo servidor pode gerenciar várias conexões de clientes.

### Há suporte a IPv6?

Sim, os modos cliente e servidor funcionam com IPv4 e IPv6.

### Há suporte a portas seriais ou sockets Unix?

Não. O NetAssistant trata apenas conexões de rede TCP/UDP/MQTT e não é uma ferramenta de porta serial.

## Páginas relacionadas

- [Sticky packets TCP](/pt-BR/tcp-sticky-packet)
- [Teste de carga TCP/UDP](/pt-BR/tcp-stress-test)
- [Ferramenta de depuração de socket](/pt-BR/socket-debug-tool)
- [Ferramenta de depuração UDP](/pt-BR/udp-debug-tool)
- [Ferramenta de depuração de rede para Windows](/pt-BR/windows-network-debug-tool)
- [Todos os recursos](/pt-BR/features)
