---
title: "Ferramenta de depuração UDP - Envio, recebimento e múltiplos clientes"
description: "Cliente e servidor UDP, entradas manuais de clientes, respostas de vários dispositivos, payloads hexadecimais, envio periódico e regras de resposta. Windows, macOS e Linux."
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
            "description": "Uma ferramenta de depuração UDP com modos cliente e servidor, descoberta por broadcast, entradas manuais de clientes, respostas de vários dispositivos e payloads hexadecimais.",
            "url": "https://netassistant.trydo.top/pt-BR/udp-debug-tool",
            "downloadUrl": "https://github.com/SunJary/NetAssistant/releases",
            "license": "https://www.apache.org/licenses/LICENSE-2.0",
            "offers": { "@type": "Offer", "price": "0", "priceCurrency": "USD" }
          },
          {
            "@type": "FAQPage",
            "mainEntity": [
              {
                "@type": "Question",
                "name": "Como usar a ferramenta de depuração UDP?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Crie um cliente UDP e envie para um destino, ou crie um servidor UDP e escute em uma porta local. Nenhum handshake está envolvido."
                }
              },
              {
                "@type": "Question",
                "name": "Por que um envio é bem-sucedido mas nenhuma resposta chega?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "O UDP não garante a entrega. Verifique o listener de destino, as regras de firewall e o formato do payload."
                }
              },
              {
                "@type": "Question",
                "name": "Como receber respostas de vários dispositivos?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Envie o comando em broadcast; o NetAssistant mostra todas as respostas e destaca origens inesperadas."
                }
              },
              {
                "@type": "Question",
                "name": "O UDP sofre com sticky packets?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Não. Os limites de datagrama são preservados, embora pacotes possam ser perdidos, duplicados ou reordenados."
                }
              },
              {
                "@type": "Question",
                "name": "Há suporte a broadcast e IPv6?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "O envio em broadcast é suportado, e os endereços podem ser IPv4 ou IPv6."
                }
              }
            ]
          }
        ]
      }
---

# Ferramenta de depuração UDP: envio sem conexão, recebimento e respostas de vários dispositivos

O UDP não tem handshake nem retransmissão: insira um endereço e envie. Isso o torna o padrão para descoberta de dispositivos, heartbeats, envio de logs e controle em tempo real, e também torna difícil diagnosticar "enviei mas não houve resposta". A ferramenta de depuração UDP do NetAssistant reúne cliente, servidor e respostas de vários dispositivos em uma janela.

> [Baixar o NetAssistant](/pt-BR/download) · [Guia de depuração TCP/UDP](/pt-BR/guide/tcp-udp) · [Todos os recursos](/pt-BR/features)

## Para quem é

- **Desenvolvedores de IoT e embarcados**: verifiquem relatórios, comandos e heartbeats UDP
- **Trabalho de descoberta de dispositivos**: enviem um comando de descoberta em broadcast e coletem respostas da LAN
- **Desenvolvedores de backend**: subam um servidor UDP e vejam exatamente o que o cliente enviou
- **Verificação de políticas de rede**: confirmem se uma porta UDP é permitida por um firewall

## Cliente e servidor

| Modo | Comportamento | Uso |
| ---- | ---- | ---- |
| Cliente UDP | Envia datagramas para um endereço e porta de destino | Enviar comandos, simular relatórios |
| Servidor UDP | Escuta em uma porta local e recebe datagramas | Simular um dispositivo, inspecionar o tráfego do cliente |
| Adicionar cliente manualmente | Adiciona destinos extras à lista de clientes | Enviar para vários dispositivos, manter destinos comuns |

Um cliente UDP não se conecta; o endereço de destino é o destino. O servidor apenas escuta, e cada datagrama mostra seu `ip:port` de origem, que pode ser copiado com um clique duplo.

![Adicionando um cliente UDP manualmente](../../assets/screenshots/en/screenshot_udp_add_client.png)

## Broadcast e múltiplas respostas

Quando você envia um comando de descoberta para um endereço de broadcast de sub-rede como `192.168.1.255`, cada dispositivo na rede pode responder. Muitas ferramentas mostram apenas respostas do destino configurado e descartam silenciosamente o restante. O NetAssistant exibe todas elas e destaca origens inesperadas para que nenhum dispositivo passe despercebido.

![Respostas de broadcast UDP de vários dispositivos](../../assets/screenshots/en/screenshot_udp_broadcast.png)

Para escolha de endereço de broadcast, captura de pacotes e causas comuns de falha, veja [Descoberta de dispositivos via broadcast UDP](/pt-BR/udp-broadcast-device-discovery).

## Recursos de envio e recebimento

- **Modos texto / hexadecimal**: o hexadecimal envia bytes brutos, o que importa para datagramas que contêm `0x00`
- **Terminação de linha**: nenhuma, LF ou CRLF para corresponder ao parser do dispositivo
- **Envio periódico**: repita em intervalo fixo para heartbeats ou relatórios contínuos
- **Regras de resposta**: case por bytes, JSON, regex ou checksum e responda automaticamente
- **Fonte em arquivo**: carregue payloads de um arquivo com decodificação UTF-8 / GBK / ANSI, até 1 MiB
- **Gerenciamento de mensagens**: busca, favoritos e exportação para TXT / JSON / CSV, além de log em tempo real opcional

## Início rápido

1. Crie uma conexão e escolha cliente ou servidor UDP
2. Para um cliente, insira o endereço e a porta de destino; para um servidor, insira a porta de escuta
3. Digite um payload e escolha o modo texto ou hexadecimal
4. Envie e depois inspecione a resposta e seu endereço de origem na visão de mensagens
5. Use **Add client** para manter vários destinos
6. Habilite o envio periódico para tráfego repetido

## UDP vs TCP para depuração

| Dimensão | UDP | TCP |
| ---- | ---- | ---- |
| Conexão | Sem conexão, envie imediatamente | Handshake necessário |
| Limites de mensagem | Preservados por datagrama | Fluxo de bytes, precisa de um decodificador |
| Confiabilidade | Sem garantia de entrega, sem retransmissão | Ordenado, confiável, retransmite |
| Broadcast / multicast | Broadcast suportado | Sem broadcast |
| Uso típico | Descoberta, heartbeats, controle em tempo real | Transferência de arquivos, canais de comando de longa duração |

Como o UDP pode perder pacotes, não conclua que o par está quebrado após um único envio silencioso. Verifique primeiro a porta de escuta, as regras de firewall e o formato do payload.

## FAQ

### Como usar a ferramenta de depuração UDP?

Crie um cliente UDP e envie para um destino, ou crie um servidor UDP e escute em uma porta local. Nenhum handshake está envolvido.

### Por que um envio é bem-sucedido mas nenhuma resposta chega?

O UDP não garante a entrega. Verifique o listener de destino, as regras de firewall e o formato do payload.

### Como receber respostas de vários dispositivos?

Envie o comando em broadcast; o NetAssistant mostra todas as respostas e destaca origens inesperadas.

### O UDP sofre com sticky packets?

Não. Os limites de datagrama são preservados, embora pacotes possam ser perdidos, duplicados ou reordenados.

### Há suporte a broadcast e IPv6?

O envio em broadcast é suportado, e os endereços podem ser IPv4 ou IPv6.

## Páginas relacionadas

- [Descoberta de dispositivos via broadcast UDP](/pt-BR/udp-broadcast-device-discovery)
- [Ferramenta de depuração TCP](/pt-BR/tcp-debug-tool)
- [Teste de carga TCP/UDP](/pt-BR/tcp-stress-test)
- [Ferramenta de depuração de rede para Windows](/pt-BR/windows-network-debug-tool)
- [Todos os recursos](/pt-BR/features)
- [Baixar o NetAssistant](/pt-BR/download)
