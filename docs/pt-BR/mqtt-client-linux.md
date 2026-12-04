---
title: "Cliente MQTT para Linux - Instalação via deb e AppImage"
description: "Instale o cliente MQTT do NetAssistant no Linux com um pacote deb, AppImage ou tar.gz no Ubuntu 22.04+ x86_64 ou ARM64, com notas sobre Vulkan e TLS."
head:
  - - script
    - type: application/ld+json
    - |
      {
        "@context": "https://schema.org",
        "@type": "FAQPage",
        "mainEntity": [
          {
            "@type": "Question",
            "name": "Como instalar um cliente MQTT no Linux?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "No Debian/Ubuntu, baixe o pacote deb e instale com sudo apt install ./netassistant-linux-x86_64.deb; em outras distribuições use o AppImage ou o tar.gz, adicione permissão de execução e execute."
            }
          },
          {
            "@type": "Question",
            "name": "O que fazer se a inicialização reportar um erro de Vulkan?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "O NetAssistant precisa de uma GPU e driver compatíveis com Vulkan. No Ubuntu você pode instalar mesa-vulkan-drivers, e em uma máquina virtual ou ambiente remoto certifique-se de que a aceleração 3D está habilitada; um ambiente sem Vulkan não consegue iniciar a interface gráfica."
            }
          },
          {
            "@type": "Question",
            "name": "Há suporte a dispositivos ARM64 como o Raspberry Pi?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Sim, são fornecidos builds linux-aarch64 deb, AppImage e tar.gz. São artefatos automáticos de build que não foram totalmente testados em hardware real, então verifique no dispositivo de destino antes de usar em produção."
            }
          },
          {
            "@type": "Question",
            "name": "E se o AppImage não executar?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Primeiro execute chmod +x para adicionar permissão de execução; se ainda falhar, verifique se o FUSE está faltando, ou mude para o build tar.gz e execute o binário extraído."
            }
          },
          {
            "@type": "Question",
            "name": "A versão Linux suporta MQTT over WebSocket?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Sim. Como as outras plataformas, a versão Linux suporta MQTT over WebSocket com ws:// (8083) e wss:// (8084) ao lado de mqtt:// (1883) e mqtts:// (8883); ws/wss usam um caminho WebSocket que tem como padrão /mqtt."
            }
          }
        ]
      }
---

# Cliente MQTT para Linux: instalar, conectar e depurar

Uma ferramenta de depuração MQTT no Linux costuma ser um utilitário de linha de comando ou um cliente gráfico baseado em Electron. O NetAssistant é um app nativo feito com Rust e GPUI, distribuído como deb, AppImage ou tar.gz, e mantém MQTT 3.1.1 / 5.0 e depuração TCP/UDP na mesma janela.

## Por que escolhê-lo no Linux

- **App nativo**: não é um wrapper Electron, então inicia rápido e usa cerca de 20MB de memória
- **Todos os formatos de instalação**: o deb resolve as dependências automaticamente, o AppImage não precisa de instalação e o tar.gz serve para ambientes mínimos
- **x86_64 e ARM64**: cobre servidores comuns, máquinas de desenvolvimento e Raspberry Pi 5
- **Conjunto completo de protocolos**: cliente e servidor TCP/UDP mais MQTT 3.1.1 / 5.0
- **TLS completo**: raízes do sistema, AC personalizada e verificação ignorada, com suporte a TLS mútuo

## Requisitos de sistema

| Item | Requisito |
| ---- | ---- |
| Distribuição | Ubuntu 22.04 e superior mais derivados; outras distribuições devem usar o AppImage |
| Arquitetura | x86_64 ou ARM64 (aarch64) |
| Gráficos | GPU e driver compatíveis com Vulkan |
| Rede | Acesso ao broker na porta 1883 (mqtt), 8883 (mqtts), 8083 (ws) ou 8084 (wss) |

O NetAssistant precisa de Vulkan para renderizar a interface. No Ubuntu você pode instalar `mesa-vulkan-drivers`; em uma máquina virtual, WSL ou ambiente de desktop remoto, certifique-se de que a aceleração 3D está habilitada, caso contrário a interface gráfica não inicia.

## Instalação

### Recomendado: pacote deb

```bash
sudo apt install ./netassistant-linux-x86_64.deb
```

Após instalar, abra pelo menu de aplicativos ou execute `netassistant` em um terminal. O deb resolve as dependências automaticamente.

### AppImage (sem instalação)

```bash
chmod +x netassistant-linux-x86_64.AppImage
./netassistant-linux-x86_64.AppImage
```

Adequado para distribuições não Debian, como Fedora e Arch. Se o sistema não tiver FUSE, use o tar.gz.

### tar.gz (ambientes mínimos)

```bash
tar -xzf netassistant-linux-x86_64.tar.gz
chmod +x netassistant
./netassistant
```

### ARM64

Em um Raspberry Pi 5, servidor ARM ou hardware semelhante, baixe o deb, AppImage ou tar.gz `linux-aarch64`; o uso é o mesmo. Builds ARM64 são artefatos automáticos que não foram totalmente testados em hardware real, então verifique-os no dispositivo de destino primeiro.

## Primeira conexão MQTT

1. Abra o NetAssistant, clique em `+ New` e escolha **MQTT** como protocolo
2. Escolha o Transporte (`mqtt://`, `mqtts://`, `ws://` ou `wss://`), depois insira o endereço do broker, a porta, o ID do cliente, o usuário e a senha
3. Se a criptografia for necessária, escolha mqtts:// (8883) ou wss:// (8084) e escolha o modo de verificação com base na origem do certificado
4. Após conectar, assine `test/#` ou um tópico de negócio real
5. Na área de envio, preencha tópico, QoS, retain e payload, e publique

Veja o [tutorial de depuração MQTT](/pt-BR/guide/mqtt) para o passo a passo completo.

## Configurar TLS no Linux

- Certificados e chaves privadas são caminhos de arquivo PEM; PKCS#8, PKCS#1 e SEC1 são suportados
- Para uma AC privada, escolha "Custom CA" e aponte para o PEM da AC; ACs públicas usam o padrão de raízes do sistema
- O TLS mútuo exige que o certificado de cliente e a chave privada sejam preenchidos em par; apenas os caminhos são salvos
- Para testes locais com certificados autoassinados, você pode ignorar a verificação temporariamente; não use isso em produção

Para falhas de handshake, veja [Solução de problemas de MQTT](/pt-BR/mqtt-troubleshooting#falhas-de-handshake-tls).

## Cenários adequados ao Linux

- Rode EMQX / Mosquitto em Docker em uma máquina de desenvolvimento e conecte direto a `127.0.0.1`
- Diagnostique relatórios de dispositivos em um desktop de servidor sem deixar o sistema lento
- Conecte um dispositivo serial a um Raspberry Pi e capture MQTT e TCP/UDP na mesma máquina
- Execute o AppImage de um pen drive ou diretório compartilhado sem instalar nada

Se você se importa mais com depuração TCP/UDP no Linux, veja a [ferramenta de depuração de rede para Linux](/pt-BR/linux-network-debug-tool).

## FAQ

### Como instalar um cliente MQTT no Linux?

Use o pacote deb no Ubuntu/Debian; em outras distribuições use o AppImage ou o tar.gz, adicione permissão de execução e execute.

### O que fazer se a inicialização reportar um erro de Vulkan?

Instale `mesa-vulkan-drivers` e certifique-se de que a aceleração 3D está habilitada em uma máquina virtual ou ambiente remoto; sem Vulkan a interface gráfica não inicia.

### Há suporte a dispositivos ARM64 como o Raspberry Pi?

Sim, builds aarch64 deb, AppImage e tar.gz são fornecidos, mas são artefatos automáticos, então verifique-os primeiro.

### E se o AppImage não executar?

Execute `chmod +x` primeiro e verifique o FUSE; se ainda falhar, mude para o tar.gz.

### A versão Linux suporta MQTT over WebSocket?

Sim. Como as outras plataformas, a versão Linux suporta MQTT over WebSocket com ws:// (8083) e wss:// (8084) ao lado de mqtt:// (1883) e mqtts:// (8883); ws/wss usam um caminho WebSocket que tem como padrão /mqtt.

## Páginas relacionadas

- Recursos e parâmetros: [Cliente MQTT](/pt-BR/mqtt-client)
- Tutorial de conexão e assinatura: [Tutorial de depuração MQTT](/pt-BR/guide/mqtt)
- Diagnóstico de falhas de conexão: [Solução de problemas de MQTT](/pt-BR/mqtt-troubleshooting)
- Outras plataformas: [cliente para Windows](/pt-BR/mqtt-client-windows), [cliente para macOS](/pt-BR/mqtt-client-mac)
- [Baixar para Linux](/pt-BR/download)
