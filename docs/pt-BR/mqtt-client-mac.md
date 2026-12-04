---
title: "Cliente MQTT para Mac - Instalação em Apple Silicon"
description: "Instale o cliente MQTT do NetAssistant no Mac: DMG universal ou zip que roda nativamente em Apple Silicon e Intel, com MQTT 3.1.1/5.0, TLS e autenticação mútua."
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
            "name": "Como instalar um cliente MQTT no macOS?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Obtenha netassistant-macos-universal.dmg na página de download, abra-o e arraste o NetAssistant para Aplicativos; você também pode baixar o zip e executá-lo após extrair."
            }
          },
          {
            "@type": "Question",
            "name": "Há suporte a Apple Silicon?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Sim. O build universal roda nativamente em M1/M2/M3 e outros Macs Apple Silicon, bem como em Macs Intel, sem precisar de Rosetta."
            }
          },
          {
            "@type": "Question",
            "name": "E se o macOS disser que o desenvolvedor não pode ser verificado?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Esse é o aviso normal para um app não notarizado, não um arquivo corrompido. Clique com o botão direito no NetAssistant e escolha Abrir, ou escolha Abrir Mesmo Assim em Ajustes do Sistema → Privacidade e Segurança."
            }
          },
          {
            "@type": "Question",
            "name": "Posso instalá-lo com o Homebrew?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Hoje são oferecidos um DMG universal e um zip; ainda não há Homebrew Cask. Após instalar, inicie e atualize normalmente."
            }
          },
          {
            "@type": "Question",
            "name": "A versão para Mac suporta MQTT TLS?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Sim. A verificação do certificado pode usar raízes do sistema, uma AC personalizada ou ser ignorada, e um certificado de cliente e chave privada (PEM) habilitam o TLS mútuo."
            }
          }
        ]
      }
---

# Cliente MQTT para Mac: instalação em Apple Silicon e depuração

Ferramentas nativas para macOS que lidam com depuração TCP/UDP e MQTT ao mesmo tempo são raras: os assistentes clássicos de serial e rede não têm versão para Mac, e a maioria dos clientes MQTT são apps Electron. O NetAssistant é feito com Rust + GPUI e distribui um instalador universal, então Apple Silicon e Intel rodam nativamente, usando cerca de 20MB de memória.

## Por que escolhê-lo no Mac

- **Nativo, não um wrapper**: inicialização rápida, pouca memória e sem ruído de ventoinha quando fica aberto
- **Build universal**: um DMG cobre M1/M2/M3 e Intel, sem Rosetta
- **Conjunto completo de protocolos**: cliente e servidor TCP/UDP mais MQTT 3.1.1 / 5.0
- **TLS completo**: raízes do sistema, AC personalizada ou verificação ignorada, com suporte a mTLS
- **Depuração conveniente**: interruptores por assinatura, QoS 0/1/2, retain, última vontade, resposta automática, busca e exportação

## Requisitos de sistema

- macOS 10.15 ou superior
- Apple Silicon ou Intel
- Acesso ao broker na porta 1883 (mqtt), 8883 (mqtts), 8083 (ws) ou 8084 (wss)

## Instalação

### Recomendado: DMG universal

1. Obtenha `netassistant-macos-universal.dmg` na [página de download](/pt-BR/download)
2. Abra o DMG e arraste o NetAssistant para Aplicativos
3. Se a primeira execução disser que o desenvolvedor não pode ser verificado, clique com o botão direito no NetAssistant → Abrir, ou escolha "Abrir Mesmo Assim" em "Ajustes do Sistema → Privacidade e Segurança"

Isso é normal para um app que não foi notarizado, e você não precisa desativar o Gatekeeper.

### Alternativa: zip

Baixe `netassistant-macos-universal.zip`, extraia e execute o app diretamente; a permissão de execução é preservada.

## Primeira conexão MQTT

1. Abra o NetAssistant, clique em `+ New` e escolha **MQTT** como protocolo
2. Insira o endereço do broker, a porta, o ID do cliente, o usuário e a senha
3. Se a criptografia for necessária, escolha mqtts:// (8883) ou wss:// (8084) e escolha o modo de verificação correspondente à origem do certificado
4. Após conectar, assine `test/#` ou um tópico de negócio
5. Na área de envio, preencha tópico, QoS, retain e payload, e publique

Veja o [tutorial de depuração MQTT](/pt-BR/guide/mqtt) para o passo a passo completo.

## Configurando TLS no macOS

- Certificados e chaves privadas usam caminhos de arquivo PEM, com suporte a PKCS#8, PKCS#1 e SEC1
- Para uma AC privada, escolha "Custom CA" e aponte para o arquivo PEM da AC; para uma AC pública, mantenha o padrão de raízes do sistema
- O TLS mútuo exige que o certificado de cliente e a chave privada sejam preenchidos em par; a configuração salva apenas os caminhos, nunca o conteúdo da chave
- Ignorar a verificação é útil para testes locais com certificados autoassinados, mas não faça isso em produção

Para falhas de handshake, veja [Solução de problemas de MQTT](/pt-BR/mqtt-troubleshooting#falhas-de-handshake-tls).

## Cenários adequados a desenvolvedores de Mac

- Rode EMQX / Mosquitto em Docker local e conecte-se a `127.0.0.1` direto do Mac
- Mantenha conexões de teste, staging e produção abertas ao mesmo tempo e alterne entre abas
- Depure junto com protocolos TCP/UDP proprietários sem copiar dados entre dois apps
- Depure de um notebook em viagem ou em campo, onde pouca memória mantém outras ferramentas responsivas

Se você se importa mais com depuração TCP/UDP no macOS, veja a [ferramenta de depuração de rede para Mac](/pt-BR/mac-network-debug-tool).

## FAQ

### Como instalar um cliente MQTT no macOS?

Baixe o DMG universal e arraste-o para Aplicativos, ou use o zip e execute-o após extrair.

### Há suporte a Apple Silicon?

Sim, o build universal roda nativamente em Apple Silicon e Intel, sem Rosetta.

### E se o macOS disser que o desenvolvedor não pode ser verificado?

Clique com o botão direito para abrir, ou escolha "Abrir Mesmo Assim" em Privacidade e Segurança; é o aviso normal para um app não notarizado.

### Posso instalá-lo com o Homebrew?

Hoje há um DMG e um zip disponíveis; ainda não há Homebrew Cask.

### A versão para Mac suporta MQTT TLS?

Sim, com três modos de verificação do certificado e TLS mútuo.

## Páginas relacionadas

- Recursos e parâmetros: [Cliente MQTT](/pt-BR/mqtt-client)
- Tutorial de conexão e assinatura: [Tutorial de depuração MQTT](/pt-BR/guide/mqtt)
- Diagnóstico de falhas de conexão: [Solução de problemas de MQTT](/pt-BR/mqtt-troubleshooting)
- Outras plataformas: [cliente para Windows](/pt-BR/mqtt-client-windows), [cliente para Linux](/pt-BR/mqtt-client-linux)
- FAQ: [FAQ de MQTT](/pt-BR/mqtt-faq)
- [Baixar para macOS](/pt-BR/download)
