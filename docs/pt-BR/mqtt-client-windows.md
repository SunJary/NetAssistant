---
title: "Cliente MQTT para Windows - Guia de instalação via winget"
description: "Instale o cliente MQTT do NetAssistant no Windows 10/11 via winget, instalador ou zip portátil, com MQTT 3.1.1/5.0, TLS e cerca de 20MB de memória."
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
            "name": "Como instalar um cliente MQTT no Windows?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Execute winget install SunJary.NetAssistant em um terminal e atualize depois com winget upgrade; você também pode obter o instalador ou um zip portátil na página de download."
            }
          },
          {
            "@type": "Question",
            "name": "Quais versões do Windows são suportadas?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Windows 10 1709 e superior, além do Windows 11, com builds x64 e ARM64 disponíveis."
            }
          },
          {
            "@type": "Question",
            "name": "E se o winget não encontrar o pacote?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Atualize o App Installer e as fontes do winget e tente novamente; se ainda estiver faltando, use o instalador ou o zip portátil da página de download."
            }
          },
          {
            "@type": "Question",
            "name": "Preciso abrir alguma porta do firewall?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "O cliente conecta-se ao broker de forma outbound, então o tráfego de saída normalmente não precisa de regra; se uma rede corporativa restringir portas de saída, permita 1883 ou 8883."
            }
          },
          {
            "@type": "Question",
            "name": "É o mesmo app que o assistente de depuração de rede do Windows?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Sim. O NetAssistant fornece cliente e servidor TCP/UDP, o cliente MQTT, decodificação de sticky packet e teste de carga TCP/UDP em um único app; o teste de carga não está disponível para MQTT."
            }
          }
        ]
      }
---

# Cliente MQTT para Windows: instalar, conectar e depurar em campo

Não faltam clientes MQTT no Windows, mas a maioria são ferramentas Electron dedicadas: manter várias centenas de MB de memória residente só para olhar algumas mensagens raramente compensa. O NetAssistant é uma ferramenta de depuração de rede nativa em Rust que coloca MQTT 3.1.1 / 5.0 e depuração TCP/UDP no mesmo app, usando cerca de 20MB de memória — uma boa opção para máquinas que ficam em desktop remoto ou hardware de campo de baixa especificação por longos períodos.

## Por que escolhê-lo no Windows

- **App desktop nativo**: não é um wrapper Electron, então inicia rápido e permanece leve em memória
- **Conjunto completo de protocolos**: cliente e servidor TCP/UDP mais MQTT 3.1.1 / 5.0
- **Instalação flexível**: winget, instalador ou zip portátil
- **Kit completo de depuração**: interruptores por assinatura, QoS 0/1/2, retain, última vontade, resposta automática, busca e exportação
- **Pronto para TLS**: três modos de verificação do certificado, com certificado de cliente e chave privada para TLS mútuo

## Requisitos de sistema

- Windows 10 1709 ou superior, ou Windows 11
- x64 ou ARM64
- Acesso de rede de saída ao broker na porta 1883 (mqtt), 8883 (mqtts), 8083 (ws) ou 8084 (wss)

## Instalação

### Recomendado: winget

```powershell
winget install SunJary.NetAssistant
```

Para atualizar:

```powershell
winget upgrade SunJary.NetAssistant
```

### Instalador ou zip portátil

Obtenha o instalador do Windows na [página de download](/pt-BR/download), ou baixe o zip e execute o app diretamente após extrair. A versão portátil é adequada para máquinas sem direitos de administrador, ou quando você precisa levar a ferramenta em um pen drive.

Na primeira execução, o SmartScreen pode avisar sobre um publicador desconhecido; depois de confiar na origem, escolha "More info → Run anyway". Se um dispositivo corporativo for restrito por política, siga os requisitos do seu setor de TI.

## Primeira conexão MQTT

1. Abra o NetAssistant, clique em `+ New` e escolha **MQTT** como protocolo
2. Insira o endereço do broker, a porta (1883, 8883, 8083 ou 8084), o ID do cliente, o usuário e a senha
3. Se a criptografia for necessária, escolha mqtts:// (8883) ou wss:// (8084) e escolha o modo de verificação do certificado
4. Após conectar, assine `test/#` ou um tópico de negócio real no painel esquerdo
5. Na área de envio, preencha tópico, QoS, retain e payload, e publique

Veja o [tutorial de depuração MQTT](/pt-BR/guide/mqtt) para o passo a passo completo com capturas de tela.

## Cenários adequados ao trabalho de campo no Windows

- **Desktop remoto / jump hosts**: baixo uso de memória, então deixá-lo aberto o dia todo não deixa a máquina lenta
- **Alternância entre ambientes**: nomeie conexões para teste, staging e produção, e abra-as em abas paralelas
- **TCP/UDP e MQTT juntos**: solucione problemas de gateways, protocolos proprietários e MQTT em uma única ferramenta
- **Instalação offline**: a versão zip não depende de um instalador online, o que se adequa a máquinas de intranet
- **Configuração salva**: as conexões são armazenadas automaticamente e reconectam na próxima inicialização

Se você se importa mais com depuração TCP/UDP no Windows, veja a [ferramenta de depuração de rede para Windows](/pt-BR/windows-network-debug-tool).

## FAQ

### Como instalar um cliente MQTT no Windows?

Execute `winget install SunJary.NetAssistant`, ou obtenha o instalador / zip portátil na página de download.

### Quais versões do Windows são suportadas?

Windows 10 1709 e superior, além do Windows 11, com builds x64 e ARM64 disponíveis.

### E se o winget não encontrar o pacote?

Atualize o App Installer e as fontes do winget e tente novamente; se ainda estiver faltando, use o instalador ou o zip.

### Preciso abrir alguma porta do firewall?

Conectar-se ao broker é tráfego de saída, então normalmente nada precisa ser permitido; se uma rede corporativa restringir portas de saída, permita 1883 / 8883.

### É o mesmo app que o assistente de depuração de rede do Windows?

Sim. MQTT e depuração TCP/UDP vivem ambos no NetAssistant.

## Páginas relacionadas

- Recursos e parâmetros: [Cliente MQTT](/pt-BR/mqtt-client)
- Tutorial de conexão e assinatura: [Tutorial de depuração MQTT](/pt-BR/guide/mqtt)
- Diagnóstico de falhas de conexão: [Solução de problemas de MQTT](/pt-BR/mqtt-troubleshooting)
- Outras plataformas: [cliente para macOS](/pt-BR/mqtt-client-mac), [cliente para Linux](/pt-BR/mqtt-client-linux)
- FAQ: [FAQ de MQTT](/pt-BR/mqtt-faq)
- [Baixar para Windows](/pt-BR/download)
