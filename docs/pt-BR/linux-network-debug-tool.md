---
title: "Ferramenta de depuração de rede para Linux - TCP/UDP"
description: "Ferramenta de depuração de rede Linux gratuita e open source: deb, AppImage e tar.gz para x86_64 e ARM64, cliente e servidor TCP/UDP, decodificadores e teste de carga TCP/UDP."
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
            "operatingSystem": "Linux x86_64, Linux ARM64",
            "description": "Ferramenta de depuração de rede Linux gratuita e open source com pacotes deb, AppImage e tar.gz para x86_64 e ARM64, cliente e servidor TCP/UDP, decodificadores e teste de carga TCP/UDP.",
            "url": "https://netassistant.trydo.top/pt-BR/linux-network-debug-tool",
            "downloadUrl": "https://github.com/SunJary/NetAssistant/releases",
            "license": "https://www.apache.org/licenses/LICENSE-2.0",
            "offers": { "@type": "Offer", "price": "0", "priceCurrency": "USD" }
          },
          {
            "@type": "FAQPage",
            "mainEntity": [
              {
                "@type": "Question",
                "name": "Como instalar o NetAssistant no Linux?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "No Debian ou Ubuntu, baixe o pacote deb e execute sudo apt install ./netassistant-linux-x86_64.deb. Outras distribuições podem usar o pacote AppImage ou tar.gz. Veja a página de download."
                }
              },
              {
                "@type": "Question",
                "name": "Como corrigir o erro de FUSE do AppImage?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Instale o libfuse2 com sudo apt install libfuse2 e execute o AppImage novamente."
                }
              },
              {
                "@type": "Question",
                "name": "E se libgtk-3.so.0 estiver faltando?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Instale o GTK3 com sudo apt install libgtk-3-0. O binário puro e os pacotes tar.gz exigem isso."
                }
              },
              {
                "@type": "Question",
                "name": "O build Linux suporta ARM64 e Raspberry Pi?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Sim. Pacotes deb, AppImage e tar.gz aarch64 estão disponíveis."
                }
              },
              {
                "@type": "Question",
                "name": "O NetAssistant tem CLI?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Não, é um aplicativo gráfico. Para testes com scripts, use nc, socat ou iperf; o NetAssistant serve para depuração gráfica, decodificação de sticky packet e métricas em tempo real."
                }
              }
            ]
          }
        ]
      }
---

# Ferramenta de depuração de rede para Linux: depuração TCP/UDP e teste de carga

O Linux tem muitas ferramentas de rede, mas a maioria são utilitários de linha de comando como `nc`, `socat` e `tcpdump`: flexíveis, mas sem uma visão clara da troca de pacotes, com tratamento manual de sticky packets TCP e sem teste de carga integrado.

O NetAssistant é uma ferramenta gráfica de depuração de rede para Linux, gratuita e open source, disponível como **deb, AppImage e tar.gz** para x86_64 e ARM64 (incluindo Raspberry Pi). Cliente e servidor TCP/UDP, quatro decodificadores de sticky packet, depuração MQTT 3.1.1 / 5.0 e teste de carga de alta concorrência (apenas TCP/UDP) vivem em um único app.

> [Baixar para Linux](/pt-BR/download) · [Todos os recursos](/pt-BR/features) · [Primeiros passos](/pt-BR/guide/)

![Interface do servidor NetAssistant](../../assets/screenshots/en/screenshot_server.png)

## Por que usuários de Linux escolhem o NetAssistant

- **Depuração gráfica de envio/recebimento**: veja a troca de pacotes como um chat em vez de montar argumentos do `nc`
- **Decodificadores no recebimento**: decodificadores bruto, delimitado por linha, prefixo de comprimento e JSON dividem mensagens pelo limite do protocolo
- **Teste de carga integrado**: QPS e latência p50/p95/p99 sem implantar um gerador de carga separado
- **Consistente entre plataformas**: o mesmo fluxo de trabalho no Windows, macOS e Linux, com configurações salvas
- **Suporte a ARM64**: builds aarch64 nativos para Raspberry Pi 5, servidores ARM e dispositivos semelhantes

## Instalar no Linux

### Recomendado: pacote deb (Debian / Ubuntu e derivados)

1. Baixe `netassistant-linux-x86_64.deb` na [página de download](/pt-BR/download)
2. Instale e deixe o apt resolver as dependências:

```bash
sudo apt install ./netassistant-linux-x86_64.deb
```

3. Abra pelo menu de aplicativos ou execute `netassistant` em um terminal

### AppImage (portátil, para Fedora / Arch e outras)

```bash
chmod +x netassistant-linux-x86_64.AppImage
./netassistant-linux-x86_64.AppImage
```

Se ele reportar um erro de FUSE na primeira execução:

```bash
sudo apt install libfuse2
```

### tar.gz (leve)

```bash
tar -xzf netassistant-linux-x86_64.tar.gz
chmod +x netassistant
./netassistant
```

O binário puro exige GTK3. Se ele reportar falta de `libgtk-3.so.0`:

```bash
sudo apt install libgtk-3-0
```

### ARM64 / Raspberry Pi

Substitua `x86_64` por `aarch64` no nome do arquivo, por exemplo `netassistant-linux-aarch64.deb`, `netassistant-linux-aarch64.AppImage` ou `netassistant-linux-aarch64.tar.gz`. O build ARM64 é um artefato automatizado que ainda não foi totalmente testado em dispositivos físicos.

## Recursos principais

### Cliente e servidor TCP/UDP

Crie conexões cliente TCP, servidor TCP, cliente UDP e servidor UDP com IPv4/IPv6, depuração em múltiplas abas e vinculação de endereço/porta local.

### Sticky packets TCP e quatro decodificadores

Sticky packets TCP são um dos problemas mais comuns ao depurar servidores Linux. O NetAssistant fornece decodificadores bruto, delimitado por linha, prefixo de comprimento e JSON no lado do recebimento.

![Configurações do decodificador TCP](../../assets/screenshots/en/screenshot_tcp_decoder.png)

### Teste de carga integrado

Avalie concorrência, distribuição de latência e estabilidade: modos Ping-Pong e de vazão, QPS em tempo real, p50/p95/p99, detalhamento de falhas e exportação em CSV. Veja o [guia de teste de carga](/pt-BR/guide/stress).

### Depuração MQTT

Um cliente MQTT 3.1.1 / 5.0 com gerenciamento de assinaturas, QoS 0/1/2, retain, mensagens de última vontade e resposta automática.

### Caixa de ferramentas integrada

Ferramentas de conversão, checksum, hash, tempo, JSON, codificação e aleatório em uma aba permanente, incluindo conversão hexadecimal/texto, CRC16/CRC32, MD5/SHA, conversão de timestamp, codificação Base64/URL e geração de chaves UUID / SM2 / SM4.

## NetAssistant vs ferramentas de linha de comando

| Dimensão | NetAssistant | nc / socat | Wireshark / tshark |
| ---- | ---- | ---- | ---- |
| Forma | App gráfico | Linha de comando | Captura e análise de pacotes |
| Visão da troca de pacotes | Log estilo chat com busca, favoritos e exportação | Tratamento manual da saída | Visão por pacote |
| Decodificadores de sticky packet TCP | Bruto / linha / prefixo de comprimento / JSON | Análise personalizada necessária | Remontagem parcial de fluxo |
| Teste de carga integrado | QPS + p50/p95/p99 | Não | Não |
| Scripts | Não | Forte | Forte (tshark) |
| Melhor para | Depuração gráfica e validação de protocolo | Scripts, pipes e servidores | Solução de problemas via captura |

`nc` e `socat` são melhores para scripts e ambientes sem interface gráfica; o Wireshark é melhor para captura de pacotes. O NetAssistant preenche a lacuna de **envio/recebimento gráfico, decodificação de sticky packet e métricas de carga em tempo real**.

## Casos de uso típicos

- **Linux embarcado / Raspberry Pi**: depure TCP/UDP diretamente no dispositivo e verifique comandos de sensor ou controle
- **Depuração de servidores**: atue como cliente ou servidor para validar formatos de protocolo e tratamento de erros
- **Descoberta de dispositivos IoT**: envie um comando de descoberta por broadcast UDP e destaque respostas de endereços inesperados
- **Ensino e laboratórios**: execute laboratórios de programação de rede em um desktop Linux sem uma VM Windows

## Requisitos de sistema

| Item | Requisito |
| ---- | ---- |
| SO | Ubuntu 22.04 ou superior, ou outra distribuição mainstream |
| Arquitetura | x86_64 ou ARM64 (aarch64) |
| Gráficos | GTK3 necessário; uma GPU compatível com Vulkan é recomendada |
| Instalação | deb, AppImage ou tar.gz |
| Licença | Apache-2.0, uso gratuito |

## FAQ

### Como instalar o NetAssistant no Linux?

No Debian ou Ubuntu, baixe o pacote deb e execute `sudo apt install ./netassistant-linux-x86_64.deb`. Outras distribuições podem usar o pacote AppImage ou tar.gz. Veja a [página de download](/pt-BR/download).

### Como corrigir o erro de FUSE do AppImage?

Instale o `libfuse2` com `sudo apt install libfuse2` e execute o AppImage novamente.

### E se libgtk-3.so.0 estiver faltando?

Instale o GTK3 com `sudo apt install libgtk-3-0`. O binário puro e os pacotes tar.gz exigem isso.

### O build Linux suporta ARM64 e Raspberry Pi?

Sim. Pacotes deb, AppImage e tar.gz aarch64 estão disponíveis.

### O NetAssistant tem CLI?

Não, é um aplicativo gráfico. Para testes com scripts, use `nc`, `socat` ou `iperf`; o NetAssistant serve para depuração gráfica, decodificação de sticky packet e métricas em tempo real.

## Páginas relacionadas

- [Ferramenta de depuração de rede para Windows](/pt-BR/windows-network-debug-tool)
- [Ferramenta de depuração de rede para Mac](/pt-BR/mac-network-debug-tool)
- [Guia de depuração TCP/UDP](/pt-BR/guide/tcp-udp)
- [Baixar o NetAssistant](/pt-BR/download)
