---
title: "Ferramenta de depuração de rede para Windows - TCP/UDP"
description: "Ferramenta de depuração de rede gratuita e open source para Windows com cliente e servidor TCP/UDP, decodificadores de sticky packet, depuração MQTT 3.1.1 / 5.0 e teste de carga TCP/UDP integrado."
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
            "operatingSystem": "Windows 10, Windows 11",
            "description": "Ferramenta de depuração de rede gratuita e open source para Windows com cliente e servidor TCP/UDP, decodificadores de sticky packet TCP, depuração MQTT e teste de carga TCP/UDP.",
            "url": "https://netassistant.trydo.top/pt-BR/windows-network-debug-tool",
            "downloadUrl": "https://github.com/SunJary/NetAssistant/releases",
            "license": "https://www.apache.org/licenses/LICENSE-2.0",
            "offers": { "@type": "Offer", "price": "0", "priceCurrency": "USD" }
          },
          {
            "@type": "FAQPage",
            "mainEntity": [
              {
                "@type": "Question",
                "name": "Como instalar o NetAssistant no Windows?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Execute winget install SunJary.NetAssistant no PowerShell ou Terminal, ou baixe o instalador/zip portátil na página de download."
                }
              },
              {
                "@type": "Question",
                "name": "O NetAssistant suporta Windows 7?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Não. O NetAssistant exige Windows 10 versão 1709 (Build 16299) ou superior e não suporta Windows Server 2016 ou anteriores."
                }
              },
              {
                "@type": "Question",
                "name": "Existe um build ARM64 para Windows?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Sim. Baixe netassistant-windows-aarch64.zip para dispositivos ARM64."
                }
              },
              {
                "@type": "Question",
                "name": "Qual é a diferença entre NetAssistant e NetAssist?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "O NetAssist é exclusivo para Windows e de código fechado. O NetAssistant é gratuito, open source e multiplataforma, com quatro decodificadores TCP e teste de carga integrado. Veja o comparativo para mais detalhes."
                }
              },
              {
                "@type": "Question",
                "name": "É gratuito?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Sim. O NetAssistant é distribuído sob a licença Apache-2.0 e todos os recursos são gratuitos."
                }
              },
              {
                "@type": "Question",
                "name": "Há suporte a IPv6?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Sim. As conexões aceitam endereços IPv4 ou IPv6 como ::1 ou fe80::xxxx nos modos cliente e servidor."
                }
              }
            ]
          }
        ]
      }
---

# Ferramenta de depuração de rede para Windows: depuração TCP/UDP, teste de carga e MQTT

Se você depura TCP/UDP no Windows, provavelmente já usou o **NetAssist** (网络调试助手): pequeno e direto, mas exclusivo para Windows, de código fechado, com ajuda limitada para sticky packets TCP e sem teste de carga integrado.

O NetAssistant é uma ferramenta de depuração de rede para Windows 10/11 gratuita e open source. Ele reúne um cliente e servidor TCP/UDP, quatro decodificadores TCP, depuração MQTT 3.1.1 / 5.0, envio/recebimento hexadecimal, gerenciamento de mensagens e teste de carga de alta concorrência (apenas TCP/UDP) em um único app desktop nativo.

> [Baixar para Windows](/pt-BR/download) · [Todos os recursos](/pt-BR/features) · [Primeiros passos](/pt-BR/guide/)

![Interface do cliente NetAssistant](../../assets/screenshots/en/screenshot_client.png)

## Por que usuários do Windows escolhem o NetAssistant

- **Gratuito e open source**: licença Apache-2.0, todos os recursos disponíveis, código-fonte no GitHub
- **Decodificadores de sticky packet**: decodificadores TCP bruto, delimitado por linha, prefixo de comprimento e JSON
- **Teste de carga integrado**: QPS e latência p50/p95/p99 sem instalar outra ferramenta
- **Múltiplos protocolos em um app**: cliente e servidor TCP/UDP, cliente MQTT 3.1.1 / 5.0, pilha dupla IPv4/IPv6
- **Desempenho nativo**: Rust + Tokio, inicialização rápida, baixo uso de memória e interface renderizada com GPUI

## Instalar no Windows

### Opção 1: winget (recomendado)

```bash
winget install SunJary.NetAssistant
```

Atualize depois com:

```bash
winget upgrade SunJary.NetAssistant
```

### Opção 2: instalador

Baixe `netassistant-windows-x86_64-setup.exe` na [página de download](/pt-BR/download) e siga o assistente. Ele cria atalhos no Menu Iniciar e na área de trabalho automaticamente.

### Opção 3: zip portátil

Baixe `netassistant-windows-x86_64.zip`, extraia e execute `netassistant.exe`.

### Dispositivos ARM64

Para Surface Pro X, notebooks Snapdragon e outros dispositivos ARM64, baixe `netassistant-windows-aarch64.zip`. O winget e o instalador atualmente fornecem apenas builds x64; o build ARM64 é um artefato automatizado que ainda não foi totalmente testado em dispositivos físicos.

## Recursos principais

### Cliente e servidor TCP/UDP

Crie conexões cliente TCP, servidor TCP, cliente UDP e servidor UDP em uma única interface, com depuração em múltiplas abas, configurações salvas e vinculação de endereço/porta local.

### Sticky packets TCP e quatro decodificadores

O TCP é um fluxo de bytes, então sticky e split packets são inevitáveis. O NetAssistant fornece decodificadores bruto, delimitado por linha, prefixo de comprimento e JSON para que o receptor divida as mensagens pelo limite do protocolo em vez de contar bytes manualmente.

![Configurações do decodificador TCP](../../assets/screenshots/en/screenshot_tcp_decoder.png)

### Teste de carga integrado

Execute testes TCP/UDP de alta concorrência no modo Ping-Pong ou de vazão. Veja QPS, taxa de sucesso, conexões ativas, latência p50/p95/p99 e detalhamento de falhas em tempo real, e depois exporte um relatório CSV. Veja o [guia de teste de carga](/pt-BR/guide/stress).

### Depuração MQTT 3.1.1 / 5.0

Crie uma conexão MQTT com endereço do broker, Client ID, credenciais, keep-alive e configurações de última vontade. Adicione ou remova assinaturas em tempo de execução e publique com tópico, QoS e retain.

### Caixa de ferramentas integrada

Ferramentas de conversão, checksum, hash, tempo, JSON, codificação e aleatório ficam em uma aba permanente: conversão hexadecimal/texto, CRC16/CRC32, MD5/SHA, conversão de timestamp, codificação Base64/URL e geração de chaves UUID / SM2 / SM4.

## NetAssistant vs NetAssist

| Dimensão | NetAssistant | NetAssist |
| ---- | ---- | ---- |
| Plataforma | Windows / macOS / Linux (x64 + ARM64) | Apenas Windows |
| Código aberto | Apache-2.0 | Código fechado |
| Decodificadores de sticky packet TCP | Bruto / linha / prefixo de comprimento / JSON | Limitado |
| Teste de carga integrado | QPS + p50/p95/p99 | Não |
| IPv6 | Suporte completo | Parcial |
| Exportação de mensagens | TXT / JSON / CSV | Limitado |
| Resposta automática / envio periódico | Sim | Sim |

Veja o [comparativo completo de ferramentas](/pt-BR/comparison), ou leia o [guia da alternativa ao NetAssist](/pt-BR/compare/netassist).

## Casos de uso típicos

- **Depuração embarcada e de hardware**: simule um dispositivo ou servidor para verificar formatos de protocolo e tratamento de erros
- **Industrial e IoT**: descoberta por broadcast UDP, envio/recebimento hexadecimal e destaque de respostas de endereços inesperados
- **Verificação de backend**: atue como cliente ou servidor TCP/UDP para validar a lógica de comunicação
- **Ensino e laboratórios**: gratuito, fácil de instalar e adequado para cursos de programação de rede

## Requisitos de sistema

| Item | Requisito |
| ---- | ---- |
| SO | Windows 10 versão 1709 (Build 16299) ou superior, incluindo Windows 11; Windows Server 2016 e anteriores não são suportados |
| Arquitetura | x64 ou ARM64 |
| Instalação | winget, instalador ou zip portátil |
| Licença | Apache-2.0, uso gratuito |

## FAQ

### Como instalar o NetAssistant no Windows?

Execute `winget install SunJary.NetAssistant` no PowerShell ou Terminal, ou baixe o instalador/zip portátil na [página de download](/pt-BR/download).

### O NetAssistant suporta Windows 7?

Não. O NetAssistant exige Windows 10 versão 1709 (Build 16299) ou superior e não suporta Windows Server 2016 ou anteriores.

### Existe um build ARM64 para Windows?

Sim. Baixe `netassistant-windows-aarch64.zip` para dispositivos ARM64.

### Qual é a diferença entre NetAssistant e NetAssist?

O NetAssist é exclusivo para Windows e de código fechado. O NetAssistant é gratuito, open source e multiplataforma, com quatro decodificadores TCP e teste de carga integrado. Veja o [comparativo](/pt-BR/comparison) para mais detalhes.

### É gratuito?

Sim. O NetAssistant é distribuído sob a licença Apache-2.0 e todos os recursos são gratuitos.

### Há suporte a IPv6?

Sim. As conexões aceitam endereços IPv4 ou IPv6 como `::1` ou `fe80::xxxx` nos modos cliente e servidor.

## Páginas relacionadas

- [Ferramenta de depuração de rede para Mac](/pt-BR/mac-network-debug-tool)
- [Ferramenta de depuração de rede para Linux](/pt-BR/linux-network-debug-tool)
- [Guia de depuração TCP/UDP](/pt-BR/guide/tcp-udp)
- [Baixar o NetAssistant](/pt-BR/download)
