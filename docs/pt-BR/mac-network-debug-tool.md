---
title: "Ferramenta de depuração de rede para Mac - TCP/UDP e MQTT"
description: "Ferramenta de depuração TCP/UDP para macOS em Apple Silicon e Intel: modos cliente e servidor, decodificadores de sticky packet, MQTT e teste de carga TCP/UDP. Gratuita e open source."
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
            "operatingSystem": "macOS 10.15+, Apple Silicon, Intel",
            "description": "Ferramenta de depuração de rede nativa para macOS em Apple Silicon e Intel com cliente e servidor TCP/UDP, decodificadores de sticky packet, MQTT e teste de carga (apenas TCP/UDP).",
            "url": "https://netassistant.trydo.top/pt-BR/mac-network-debug-tool",
            "downloadUrl": "https://github.com/SunJary/NetAssistant/releases",
            "license": "https://www.apache.org/licenses/LICENSE-2.0",
            "offers": { "@type": "Offer", "price": "0", "priceCurrency": "USD" }
          },
          {
            "@type": "FAQPage",
            "mainEntity": [
              {
                "@type": "Question",
                "name": "Existe uma versão para Mac do NetAssist?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "O NetAssist é exclusivo para Windows. O NetAssistant é uma ferramenta de depuração de rede nativa para macOS que pode substituí-lo na depuração TCP/UDP."
                }
              },
              {
                "@type": "Question",
                "name": "O NetAssistant suporta Apple Silicon?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Sim. O DMG universal roda em Macs Apple Silicon e Intel com macOS 10.15 ou superior."
                }
              },
              {
                "@type": "Question",
                "name": "Como abrir um app que o macOS não consegue verificar?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Clique com o botão direito no NetAssistant e escolha Abrir, ou permita em Ajustes do Sistema > Privacidade e Segurança. Isso é normal para um app não notarizado."
                }
              },
              {
                "@type": "Question",
                "name": "Qual é a diferença entre NetAssistant e Packet Sender?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "O Packet Sender cobre mais protocolos, incluindo SSL/DTLS, HTTP e automação via CLI. O NetAssistant foca em depuração TCP/UDP com decodificadores de sticky packet e teste de carga. Veja o comparativo ou o guia da alternativa ao NetAssist."
                }
              },
              {
                "@type": "Question",
                "name": "Há suporte a MQTT?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Sim, MQTT 3.1.1 / 5.0 com TLS, assinaturas, QoS 0/1/2, retain e mensagens de última vontade. O MQTT over WebSocket é suportado via ws:// e wss://; recursos avançados de 5.0 não são fornecidos."
                }
              }
            ]
          }
        ]
      }
---

# Ferramenta de depuração de rede para Mac: depuração TCP/UDP no macOS

Desenvolvedores que migram do Windows para o Mac frequentemente esbarram no mesmo problema: **o NetAssist é exclusivo para Windows**, e não há muitas ferramentas para Mac que reúnam cliente TCP/UDP, servidor, tratamento de sticky packet e teste de carga em um só lugar.

O NetAssistant é uma ferramenta de depuração de rede nativa para macOS, em Apple Silicon e Intel. É gratuita e open source, e traz cliente e servidor TCP/UDP, quatro decodificadores TCP, depuração MQTT 3.1.1 / 5.0, envio/recebimento hexadecimal e teste de carga de alta concorrência (apenas TCP/UDP) em um único app.

> [Baixar para macOS](/pt-BR/download) · [Todos os recursos](/pt-BR/features) · [Primeiros passos](/pt-BR/guide/)

![Interface do cliente NetAssistant no macOS](../../assets/screenshots/en/screenshot_client.png)

## Por que usuários de Mac escolhem o NetAssistant

- **O NetAssist não tem versão para Mac**: continue com um fluxo de depuração familiar no macOS
- **Build nativo**: Rust + GPUI, não um wrapper Electron, com inicialização rápida e baixo uso de memória
- **Suporte a Apple Silicon**: um DMG universal roda em Macs M1/M2/M3 e Intel
- **Conjunto completo de recursos**: cliente e servidor TCP/UDP, decodificadores, MQTT, caixa de ferramentas e teste de carga TCP/UDP
- **Experiência consistente**: modo escuro acompanha o sistema, conexões em múltiplas abas e configurações salvas

## Instalar no macOS

### Recomendado: DMG universal

1. Baixe `netassistant-macos-universal.dmg` na [página de download](/pt-BR/download)
2. Abra o DMG e arraste o NetAssistant para Aplicativos
3. Se o macOS disser que o desenvolvedor não pode ser verificado, clique com o botão direito no NetAssistant e escolha Abrir, ou permita em Ajustes do Sistema > Privacidade e Segurança

Esse é o aviso normal para um app não notarizado. Ele não significa que o app esteja danificado, e você não precisa desativar o Gatekeeper.

### Alternativa: zip

Baixe `netassistant-macos-universal.zip` e extraia. As permissões de execução são preservadas.

## Recursos principais

### Cliente e servidor TCP/UDP

Crie conexões cliente TCP, servidor TCP, cliente UDP e servidor UDP no macOS, com IPv4/IPv6, depuração em múltiplas abas e vinculação de endereço/porta local.

### Sticky packets TCP e quatro decodificadores

O receptor suporta decodificadores bruto, delimitado por linha, prefixo de comprimento e JSON, dividindo mensagens pelo limite do protocolo. Tanto o envio quanto o recebimento suportam os modos texto e hexadecimal.

![Configurações do decodificador TCP](../../assets/screenshots/en/screenshot_tcp_decoder.png)

### Teste de carga integrado

Teste seu próprio servidor sem instalar outra ferramenta: QPS em tempo real, latência p50/p95/p99, detalhamento de falhas e exportação em CSV. Veja o [guia de teste de carga](/pt-BR/guide/stress).

### Depuração MQTT

Um cliente MQTT 3.1.1 / 5.0 com gerenciamento de assinaturas, QoS 0/1/2, retain, mensagens de última vontade e resposta automática.

![Cliente MQTT](../../assets/screenshots/en/screenshot_mqtt_client.png)

### Caixa de ferramentas integrada

Ferramentas de conversão, checksum, hash, tempo, JSON, codificação e aleatório em uma aba permanente, para você não precisar alternar entre o navegador e o editor durante a depuração.

## NetAssistant vs outras ferramentas para Mac

| Dimensão | NetAssistant | Packet Sender | Wireshark |
| ---- | ---- | ---- | ---- |
| Foco | Depuração de envio/recebimento TCP/UDP | Envio/recebimento multiprotocolo | Captura e análise de pacotes |
| Cliente/servidor | TCP e UDP | Sim | Não serve para envio/recebimento interativo |
| Decodificadores no recebimento | Bruto / linha / prefixo de comprimento / JSON | Não | Remontagem parcial de fluxo |
| Teste de carga integrado | QPS + percentis de latência | Básico | Não |
| Scripts/CLI | Não | Sim | tshark |
| Licença | Apache-2.0 | Open source | GPL |

O Packet Sender cobre mais protocolos, incluindo SSL/DTLS, HTTP e automação via CLI. O Wireshark é a ferramenta para captura de pacotes. O NetAssistant é feito para **envio/recebimento TCP/UDP rápido, tratamento de sticky packet e teste de carga no Mac**.

## Casos de uso típicos

- **Embarcado e IoT**: descoberta por broadcast UDP, envio/recebimento hexadecimal e destaque de respostas de endereços inesperados
- **Verificação de backend**: atue como cliente ou servidor TCP/UDP para validar a lógica de comunicação
- **Aprendizado e ensino**: execute laboratórios TCP/UDP no Mac sem uma máquina virtual Windows
- **Trabalho multiplataforma**: mantenha o mesmo fluxo de trabalho no Windows, Linux e macOS

## Requisitos de sistema

| Item | Requisito |
| ---- | ---- |
| SO | macOS 10.15 ou superior |
| Arquitetura | Apple Silicon e Intel (universal) |
| Instalação | DMG universal ou zip |
| Licença | Apache-2.0, uso gratuito |

## FAQ

### Existe uma versão para Mac do NetAssist?

O NetAssist é exclusivo para Windows. O NetAssistant é uma ferramenta de depuração de rede nativa para macOS que pode substituí-lo na depuração TCP/UDP.

### O NetAssistant suporta Apple Silicon?

Sim. O DMG universal roda em Macs Apple Silicon e Intel com macOS 10.15 ou superior.

### Como abrir um app que o macOS não consegue verificar?

Clique com o botão direito no NetAssistant e escolha Abrir, ou permita em Ajustes do Sistema > Privacidade e Segurança. Isso é normal para um app não notarizado.

### Qual é a diferença entre NetAssistant e Packet Sender?

O Packet Sender cobre mais protocolos, incluindo SSL/DTLS, HTTP e automação via CLI. O NetAssistant foca em depuração TCP/UDP com decodificadores de sticky packet e teste de carga. Veja o [comparativo](/pt-BR/comparison) ou o [guia da alternativa ao NetAssist](/pt-BR/compare/netassist).

### Há suporte a MQTT?

Sim, MQTT 3.1.1 / 5.0 com TLS, assinaturas, QoS 0/1/2, retain e mensagens de última vontade. O MQTT over WebSocket é suportado via ws:// e wss://; recursos avançados de 5.0 não são fornecidos.

## Páginas relacionadas

- [Ferramenta de depuração de rede para Windows](/pt-BR/windows-network-debug-tool)
- [Ferramenta de depuração de rede para Linux](/pt-BR/linux-network-debug-tool)
- [Guia de depuração TCP/UDP](/pt-BR/guide/tcp-udp)
- [Baixar o NetAssistant](/pt-BR/download)
