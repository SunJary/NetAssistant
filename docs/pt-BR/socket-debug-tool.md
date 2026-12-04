---
title: "Ferramenta de depuração de socket - Teste de portas TCP/UDP"
description: "Crie sockets cliente e servidor TCP/UDP, vincule endereços locais, escute portas e troque bytes brutos com IPv4/IPv6 e suporte hexadecimal. Gratuito e multiplataforma."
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
            "description": "Uma ferramenta de depuração de socket para endpoints cliente e servidor TCP/UDP, vinculação de endereço local, escuta de portas, IPv4/IPv6 e payloads hexadecimais.",
            "url": "https://netassistant.trydo.top/pt-BR/socket-debug-tool",
            "downloadUrl": "https://github.com/SunJary/NetAssistant/releases",
            "license": "https://www.apache.org/licenses/LICENSE-2.0",
            "offers": { "@type": "Offer", "price": "0", "priceCurrency": "USD" }
          },
          {
            "@type": "FAQPage",
            "mainEntity": [
              {
                "@type": "Question",
                "name": "Para que serve uma ferramenta de depuração de socket?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Trabalhar diretamente com endpoints TCP/UDP para conectar, escutar, trocar bytes brutos e inspecionar o estado da conexão."
                }
              },
              {
                "@type": "Question",
                "name": "É possível depurar portas seriais ou sockets de domínio Unix?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Não. Apenas conexões de rede TCP/UDP/MQTT são suportadas."
                }
              },
              {
                "@type": "Question",
                "name": "E se a escuta em uma porta falhar?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Verifique a posse da porta, os privilégios, o endereço vinculado e as regras de firewall; uma porta alta descarta rapidamente problemas de permissão."
                }
              },
              {
                "@type": "Question",
                "name": "É possível testar se uma porta está acessível?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Sim. Uma conexão TCP bem-sucedida significa que a porta está acessível; recusada geralmente significa que não há listener, timeout sugere um problema de firewall ou rota."
                }
              }
            ]
          }
        ]
      }
---

# Ferramenta de depuração de socket: da porta aos bytes brutos

Depuração de socket significa trabalhar diretamente com endpoints TCP/UDP: conectar a uma porta ou escutar em uma você mesmo, e depois verificar se a conexão foi estabelecida e se os bytes fluem. O NetAssistant oferece exatamente isso — cliente e servidor TCP/UDP, vinculação de endereço local, IPv4/IPv6 e payloads hexadecimais.

> [Baixar o NetAssistant](/pt-BR/download) · [Guia de depuração TCP/UDP](/pt-BR/guide/tcp-udp) · [Todos os recursos](/pt-BR/features)

![Servidor TCP escutando vários clientes](../../assets/screenshots/en/screenshot_server.png)

## Para quem é

- **Verificações de alcançabilidade**: confirmar que um serviço está escutando e que um firewall o permite
- **Simulação cliente/servidor**: validar o caminho antes que dispositivos ou serviços reais existam
- **Hosts com várias placas de rede**: vincular um endereço local e verificar o IP de origem usado
- **Integração de protocolos**: trocar bytes brutos sem ruído de frameworks

## O que a ferramenta cobre

| Capacidade | Descrição |
| ---- | ---- |
| Cliente TCP | Conectar a `ip:port` e verificar handshake e tráfego |
| Servidor TCP | Escutar em uma porta local e gerenciar várias conexões |
| Cliente UDP | Enviar datagramas a um destino sem conectar |
| Servidor UDP | Escutar localmente e mostrar o endereço de origem de cada datagrama |
| Bind local | Escolher a origem ou o endereço de escuta em hosts com várias placas |
| IPv4 / IPv6 | Ambas as famílias de endereço são suportadas |

## Fluxos comuns de solução de problemas

### A porta não conecta

1. Conecte com um cliente TCP ao `ip:port` de destino
2. Conexão recusada: o host está acessível, mas nada está escutando
3. Timeout: mais provavelmente queda de firewall, problema de roteamento ou endereço errado
4. Inicie um servidor TCP local na mesma porta para descartar a própria ferramenta

### A escuta falha

- Outro processo já é dono da porta; teste com uma porta alta
- Portas abaixo de 1024 exigem privilégios elevados em alguns sistemas
- O endereço vinculado não pertence a uma interface local
- Software de segurança bloqueia a operação de escuta

### Os dados chegam mas estão ilegíveis

Mude para o modo hexadecimal para inspecionar os bytes brutos. Para pushes de entrada, lembre-se de que o TCP é um fluxo de bytes e pode precisar de [decodificadores de framing](/pt-BR/tcp-sticky-packet).

![Criando uma conexão de socket](../../assets/screenshots/en/screenshot_new_client.png)

## Não é uma ferramenta de porta serial

Uma ferramenta de depuração de socket trabalha com endpoints de rede; um assistente serial trabalha com portas COM, taxas de baud e frames seriais. Eles resolvem problemas em camadas diferentes. O NetAssistant **não** depura portas seriais nem sockets de domínio Unix. Para RS-232/RS-485, comandos AT por serial ou sockets locais entre processos, use uma ferramenta serial ou os utilitários do sistema operacional.

## Início rápido

1. Crie uma conexão e escolha TCP ou UDP, cliente ou servidor
2. Insira o endereço e a porta de destino, ou a porta de escuta
3. Em hosts com várias placas de rede, opcionalmente vincule um endereço local
4. Após conectar ou escutar, digite um payload e escolha texto ou hexadecimal
5. Observe as mensagens e o estado da conexão, e exporte o log se necessário

## FAQ

### Para que serve uma ferramenta de depuração de socket?

Trabalhar diretamente com endpoints TCP/UDP para conectar, escutar, trocar bytes brutos e inspecionar o estado da conexão.

### É possível depurar portas seriais ou sockets de domínio Unix?

Não. Apenas conexões de rede TCP/UDP/MQTT são suportadas.

### E se a escuta em uma porta falhar?

Verifique a posse da porta, os privilégios, o endereço vinculado e as regras de firewall; uma porta alta descarta rapidamente problemas de permissão.

### É possível testar se uma porta está acessível?

Sim. Uma conexão TCP bem-sucedida significa que a porta está acessível; recusada geralmente significa que não há listener, timeout sugere um problema de firewall ou rota.

## Páginas relacionadas

- [Ferramenta de depuração TCP](/pt-BR/tcp-debug-tool)
- [Ferramenta de depuração UDP](/pt-BR/udp-debug-tool)
- [Sticky packets TCP](/pt-BR/tcp-sticky-packet)
- [Ferramenta de depuração de rede para Windows](/pt-BR/windows-network-debug-tool)
- [Todos os recursos](/pt-BR/features)
- [Baixar o NetAssistant](/pt-BR/download)
