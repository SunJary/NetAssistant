---
title: "Primeiros passos - Instalação e primeiro pacote"
description: "Instale o NetAssistant no Windows (winget), Linux (AppImage) ou macOS e execute sua primeira sessão TCP/UDP em três passos, com builds x64 e ARM64."
---

# Primeiros passos

## Requisitos de sistema

- **Windows**: Windows 10 versão 1709 (Build 16299) ou superior, incluindo Windows 11; Windows Server 2019 e superior são suportados, Windows Server 2016 e anteriores não, em x64 ou ARM64
- **Linux**: biblioteca GTK3 necessária (por exemplo, Ubuntu 22.04 ou superior), em x86_64 ou ARM64
- **macOS**: 10.15 ou superior

## Instalação

### Windows

**Recomendado: instalar com winget**

```bash
winget install SunJary.NetAssistant
```

Para atualizar depois, basta executar:

```bash
winget upgrade SunJary.NetAssistant
```

**Alternativa**: baixe a versão mais recente na página [GitHub Release](https://github.com/sunjary/netassistant/releases). Em dispositivos ARM64 (Surface Pro X, notebooks Snapdragon etc.) nem o winget nem o instalador estão disponíveis — baixe `netassistant-windows-aarch64.zip`.

### Linux

1. Baixe o pacote deb mais recente da página [GitHub Release](https://github.com/sunjary/netassistant/releases) (recomendado para Debian/Ubuntu e derivados, Ubuntu 22.04 e superior)
2. Instale (as dependências são resolvidas automaticamente):

```bash
sudo apt install ./netassistant-linux-x86_64.deb
```

3. Abra pelo menu de aplicativos ou execute `netassistant` em um terminal

Em outras distros, use o AppImage (portátil, a primeira execução precisa de `sudo apt install libfuse2`) ou extraia o tar.gz e rode o binário diretamente.

Em dispositivos ARM64 (Raspberry Pi 5, servidores ARM etc.) substitua `x86_64` por `aarch64` no nome do arquivo acima.

### macOS

1. Baixe o arquivo mais recente do macOS na página [GitHub Release](https://github.com/sunjary/netassistant/releases)
2. Extraia o arquivo e arraste o NetAssistant para a pasta Aplicativos
3. Clique com o botão direito no app e escolha "Abrir" para executá-lo (necessário na primeira execução)

Veja a [página de download](/pt-BR/download) para mais detalhes.

## Sua primeira sessão de depuração: três passos

1. **Crie uma conexão**: clique no botão `[+ New]` no painel esquerdo, escolha o tipo de conexão (cliente/servidor) e o protocolo (TCP/UDP), depois preencha o endereço e a porta. Após criar, você pode configurar o tipo de decodificador TCP na página de detalhes da conexão.
2. **Inicie a conexão**: para uma conexão cliente, clique em `[Connect]`; para uma conexão servidor, clique em `[Start]`.
3. **Envie uma mensagem**: escolha o modo de envio (texto ou hexadecimal) acima da caixa de entrada na parte inferior, digite seu conteúdo e clique em `[Send]` ou pressione Enter.

![Captura de tela de nova conexão](../../../assets/screenshots/en/screenshot_new_client.png)

Próximos passos:

- Encontrando problemas de sticky packet ao depurar TCP? → Leia [Depuração TCP/UDP](/pt-BR/guide/tcp-udp), ou o guia mais detalhado sobre [sticky packets TCP](/pt-BR/tcp-sticky-packet)
- Precisa simular respostas do par, enviar periodicamente ou executar testes de carga? → Leia [Teste de carga](/pt-BR/guide/stress)
