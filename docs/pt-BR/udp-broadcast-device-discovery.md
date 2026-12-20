---
title: "Guia de descoberta de dispositivos via broadcast UDP"
description: "Descubra dispositivos na LAN via broadcast UDP: envie um payload de descoberta, receba todas as respostas e destaque endereços de origem inesperados, além de solução de problemas."
head:
  - - script
    - type: application/ld+json
    - |
      {
        "@context": "https://schema.org",
        "@graph": [
          {
            "@type": "Article",
            "headline": "Descoberta de dispositivos via broadcast UDP: guia de depuração na LAN",
            "description": "Como funciona a descoberta de dispositivos via broadcast UDP, qual endereço de broadcast usar, como depurá-la e como o NetAssistant mantém todas as respostas visíveis.",
            "inLanguage": "pt-BR",
            "datePublished": "2026-11-11",
            "dateModified": "2026-11-11",
            "author": { "@type": "Organization", "name": "NetAssistant" },
            "publisher": { "@type": "Organization", "name": "NetAssistant" },
            "mainEntityOfPage": "https://netassistant.trydo.top/pt-BR/udp-broadcast-device-discovery"
          },
          {
            "@type": "FAQPage",
            "mainEntity": [
              {
                "@type": "Question",
                "name": "Qual endereço de broadcast UDP devo usar?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Use o endereço de broadcast direcionado à sub-rede, como 192.168.1.255 para 192.168.1.0/24, ou 255.255.255.255. O broadcast não atravessa roteadores por padrão."
                }
              },
              {
                "@type": "Question",
                "name": "Por que não recebo respostas após enviar um broadcast?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Verifique o endereço e a porta de broadcast, se o dispositivo escuta apenas multicast, o firewall local, a sub-rede e o formato do payload de descoberta. Confirme com uma captura de pacotes que o broadcast foi enviado."
                }
              },
              {
                "@type": "Question",
                "name": "Devo usar broadcast ou multicast?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "O broadcast é mais simples, mas limitado a uma LAN; o multicast economiza banda e pode atravessar sub-redes, o que combina com redes maiores ou mais complexas."
                }
              },
              {
                "@type": "Question",
                "name": "O NetAssistant filtra respostas de endereços inesperados?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Não. Todas as respostas são mostradas, e origens inesperadas são destacadas em vermelho claro com um tooltip."
                }
              },
              {
                "@type": "Question",
                "name": "Posso enviar para vários dispositivos de uma vez?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "O broadcast alcança todos os dispositivos na mesma sub-rede. Para envios direcionados, adicione endereços de cliente manualmente no modo servidor UDP."
                }
              }
            ]
          }
        ]
      }
---

# Descoberta de dispositivos via broadcast UDP: guia de depuração na LAN

Ao construir HMIs, produtos IoT ou dispositivos embarcados, muitas vezes você precisa primeiro descobrir o que está na LAN. Os dispositivos podem não ter tela, obter o IP via DHCP e não suportar mDNS. A **descoberta via broadcast UDP** é a solução comum: envie um payload de descoberta para o endereço de broadcast, e cada dispositivo responde com seu IP, porta e capacidades.

Enviar o broadcast é fácil. Receber todas as respostas é a parte difícil. Muitas ferramentas de depuração filtram respostas pelo endereço de destino, então respostas de outros dispositivos desaparecem. O NetAssistant mostra todas elas e marca as origens inesperadas.

> [Baixar o NetAssistant](/pt-BR/download) · [Guia TCP/UDP](/pt-BR/guide/tcp-udp) · [Todos os recursos](/pt-BR/features)

![Respostas de broadcast UDP de vários dispositivos](../../assets/screenshots/en/screenshot_udp_broadcast.png)

## Como funciona a descoberta via broadcast UDP

O UDP não tem conexão. Um broadcast envia um datagrama a cada host na mesma sub-rede. A descoberta normalmente tem três passos:

1. O host envia um payload de descoberta para o endereço de broadcast e a porta acordada
2. Os dispositivos respondem com seu IP, porta, ID de dispositivo e capacidades
3. O host coleta as respostas em uma lista de dispositivos

Endereços de broadcast comuns:

| Endereço | Significado | Observações |
| ---- | ---- | ---- |
| `255.255.255.255` | Broadcast limitado | Permanece na sub-rede local; mais comum |
| `192.168.1.255` | Broadcast direcionado à sub-rede | Use sua sub-rede real, por exemplo `192.168.1.x/24` |
| `224.0.0.1` etc. | Endereço multicast | Não é broadcast; os dispositivos precisam entrar no grupo |

O broadcast **não atravessa roteadores** por padrão. Se os dispositivos estiverem em outra sub-rede, configure broadcast direcionado, use multicast ou volte para sondagem unicast.

## Descoberta de dispositivos com o NetAssistant

### 1. Crie um cliente UDP

Crie uma conexão, escolha UDP e o papel de cliente. Defina o endereço remoto como o endereço de broadcast (por exemplo `192.168.1.255`) e a porta usada pelo protocolo de descoberta do dispositivo.

### 2. Envie o payload de descoberta

Insira o payload esperado pelo dispositivo, no modo texto ou hexadecimal, e envie. Depois aguarde as respostas.

### 3. Veja todas as respostas dos dispositivos

O NetAssistant não filtra respostas por endereço de destino: cada resposta de dispositivo aparece na visão de recebimento. Respostas de endereços de origem inesperados são destacadas em **vermelho claro**, com um tooltip "unexpected address reply" ao passar o mouse.

Assim você não perde as respostas de outros dispositivos nem as confunde com o endereço de destino que você inseriu.

### 4. Copie os endereços dos dispositivos

Dê um clique duplo na origem de uma mensagem para copiar `ip:port`, o que facilita colar os detalhes do dispositivo em uma configuração ou em um ticket.

### 5. Adicione clientes manualmente no modo servidor UDP

O UDP não tem conexão, então um servidor UDP não consegue detectar clientes automaticamente. No modo servidor, clique em `[+ Add client]`, insira o IP e a porta de destino e envie para esse dispositivo de forma proativa.

![Adicionar manualmente um cliente UDP no modo servidor](../../assets/screenshots/en/screenshot_udp_add_client.png)

## Solução de problemas de respostas ausentes

- **Endereço de broadcast errado**: confirme sua sub-rede; `192.168.1.0/24` normalmente significa `192.168.1.255`
- **Porta errada**: a porta de descoberta pode diferir da porta de serviço; consulte a documentação do dispositivo
- **O dispositivo usa multicast**: um broadcast não alcança um listener somente multicast
- **Firewall**: permita a porta UDP no host
- **Sub-rede diferente**: o broadcast não atravessa roteadores
- **Formato de payload errado**: alguns dispositivos exigem um valor mágico, comprimento ou checksum
- **Interface errada**: em hosts com várias placas de rede, garanta que o broadcast saia pela interface correta

## Broadcast vs multicast

| Dimensão | Broadcast UDP | Multicast UDP |
| ---- | ---- | ---- |
| Complexidade | Baixa | Média; os dispositivos precisam entrar em um grupo |
| Escopo | Uma sub-rede | Pode atravessar sub-redes com suporte a IGMP |
| Impacto na banda | Todo host na LAN o recebe | Apenas membros do grupo o processam |
| Escala | Redes pequenas e simples | Muitos dispositivos ou redes complexas |
| Uso típico | Descoberta na LAN, DHCP | Streaming, clusters de dispositivos, descoberta de serviços |

Para uma LAN pequena e simples, o broadcast basta. Para muitos dispositivos ou redes roteadas, prefira multicast.

## FAQ

### Qual endereço de broadcast UDP devo usar?

Use o endereço de broadcast direcionado à sub-rede, como `192.168.1.255` para `192.168.1.0/24`, ou `255.255.255.255`. O broadcast não atravessa roteadores por padrão.

### Por que não recebo respostas após enviar um broadcast?

Verifique o endereço e a porta de broadcast, se o dispositivo escuta apenas multicast, o firewall local, a sub-rede e o formato do payload de descoberta. Confirme com uma captura de pacotes que o broadcast foi enviado.

### Devo usar broadcast ou multicast?

O broadcast é mais simples, mas limitado a uma LAN; o multicast economiza banda e pode atravessar sub-redes, o que combina com redes maiores ou mais complexas.

### O NetAssistant filtra respostas de endereços inesperados?

Não. Todas as respostas são mostradas, e origens inesperadas são destacadas em vermelho claro com um tooltip.

### Posso enviar para vários dispositivos de uma vez?

O broadcast alcança todos os dispositivos na mesma sub-rede. Para envios direcionados, adicione endereços de cliente manualmente no modo servidor UDP.

## Páginas relacionadas

- [Guia de depuração TCP/UDP](/pt-BR/guide/tcp-udp)
- [Ferramenta de depuração UDP](/pt-BR/udp-debug-tool)
- [Teste de carga TCP/UDP](/pt-BR/tcp-stress-test)
- [Comparativo da alternativa ao NetAssist](/pt-BR/compare/netassist)
- [Baixar o NetAssistant](/pt-BR/download)
