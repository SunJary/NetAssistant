---
title: "Teste de carga TCP/UDP - QPS e latência p99"
description: "Teste de carga TCP/UDP com modos Ping-Pong e de vazão, conexões curtas/longas, templates de payload, QPS em tempo real, latência p50/p95/p99 e exportação em CSV."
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
            "description": "Uma ferramenta de depuração de rede com motor de carga TCP/UDP integrado, modos Ping-Pong e de vazão, QPS em tempo real, latência p50/p95/p99 e exportação em CSV.",
            "url": "https://netassistant.trydo.top/pt-BR/tcp-stress-test",
            "downloadUrl": "https://github.com/SunJary/NetAssistant/releases",
            "license": "https://www.apache.org/licenses/LICENSE-2.0",
            "offers": { "@type": "Offer", "price": "0", "priceCurrency": "USD" }
          },
          {
            "@type": "FAQPage",
            "mainEntity": [
              {
                "@type": "Question",
                "name": "Como fazer um teste de carga em um servidor TCP?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Abra a página de carga, insira o destino, a concorrência, a taxa de envio e o payload, escolha o modo e o tipo de conexão e inicie."
                }
              },
              {
                "@type": "Question",
                "name": "Devo olhar o QPS ou a latência p99?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Ambos. O QPS mostra a vazão; o p99 mostra a latência de cauda. Olhar apenas um deles pode levar a uma conclusão errada."
                }
              },
              {
                "@type": "Question",
                "name": "Há suporte a teste de carga UDP?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Sim, tanto TCP quanto UDP suportam os modos Ping-Pong e de vazão."
                }
              },
              {
                "@type": "Question",
                "name": "Há suporte a conexões curtas?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Sim. Conexões curtas criam uma nova conexão por requisição; conexões longas as reutilizam."
                }
              },
              {
                "@type": "Question",
                "name": "Posso exportar um relatório?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Sim, exporte um CSV com QPS, percentis de latência e motivos de falha."
                }
              },
              {
                "@type": "Question",
                "name": "Qual é a diferença em relação ao JMeter ou ao wrk?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "JMeter e wrk são melhores para scripts, testes distribuídos e CI. O NetAssistant é melhor para validação de TCP/UDP bruto com interface gráfica."
                }
              }
            ]
          }
        ]
      }
---

# Teste de carga TCP/UDP: QPS, latência p99 e detalhamento de falhas

Você não consegue julgar se um servidor lida com concorrência por intuição. O NetAssistant inclui um motor de carga TCP/UDP integrado: insira o destino, a concorrência e o payload, e acompanhe QPS, latência p50/p95/p99 e motivos de falha sem instalar JMeter, wrk ou escrever um script.

O motor roda de forma independente, usa um token bucket para controlar a taxa de envio e suporta os modos Ping-Pong e de vazão com conexões curtas ou longas.

> [Baixar o NetAssistant](/pt-BR/download) · [Guia de teste de carga](/pt-BR/guide/stress) · [Todos os recursos](/pt-BR/features)

![Configuração do teste de carga](../../assets/screenshots/en/screenshot_udp_stress_dark.png)

## Quando usar

- **Seu próprio servidor TCP/UDP**: valide vazão e latência sob concorrência
- **Concorrência de dispositivos**: simule muitos clientes conectando, enviando heartbeats e reconectando
- **Teste de soak**: envie tráfego por muito tempo e observe falhas, desconexões e uso de recursos
- **Comparação antes/depois**: compare QPS e p99 com a mesma configuração

## Dois modos

| Modo | Comportamento | Métricas | Melhor para |
| ---- | ---- | ---- | ---- |
| Ping-Pong | Envia e espera uma resposta | RTT, p50/p95/p99, latência média/máx. | Protocolos de requisição-resposta e desempenho de API |
| Vazão | Envia sem esperar | QPS, taxa de sucesso, tráfego | Vazão máxima e push unidirecional |

As conexões podem ser **de curta duração** (nova conexão por requisição) ou **de longa duração** (reutilizar conexões). Conexões curtas capturam o custo de estabelecimento; conexões longas são melhores para vazão sustentada.

## Passos de configuração

1. Abra a aba **Stress**
2. Insira endereço de destino, porta, clientes simultâneos, taxa de envio e payload
3. Use templates de payload para que as requisições não sejam todas idênticas
4. Opcionalmente, defina uma terminação de linha (herdar / nenhuma / LF / CRLF)
5. Escolha o modo de carga e o modo de conexão
6. Inicie o teste; as configurações são salvas e restauradas na próxima vez

## Templates de payload

| Template | Significado |
| ---- | ---- |
| `${seq}` | Número de sequência global |
| `${worker_id}` | ID do worker |
| `${counter}` | Contador local |
| `${timestamp}` | Timestamp |
| `${uuid}` | UUID aleatório |
| `${random:min:max}` | Inteiro aleatório |

Os templates ajudam a evitar deduplicação, cache ou coalescência do lado do servidor que poderiam distorcer os resultados.

## Métricas em tempo real

- **QPS**: atual e pico
- **Estatísticas de envio**: total / sucesso / falha
- **Estatísticas de conexão**: ativas (atual/pico), desconexões/reconexões
- **Tráfego**: bytes enviados e recebidos
- **Percentis de latência**: p50 / p95 / p99 / média / máx. (apenas Ping-Pong)
- **Detalhamento de falhas**: falha de conexão / falha de envio / timeout de recebimento / fechamento pelo par / falha de checksum

![Resultados do teste de carga](../../assets/screenshots/en/screenshot_stress.png)

O detalhamento de falhas é mais útil do que uma única contagem de falhas: falhas de conexão geralmente indicam problemas de porta, firewall ou backlog; timeouts de recebimento sugerem um servidor lento; erros de fechamento pelo par apontam para desconexões do lado do servidor.

## Relatórios CSV

Exporte um relatório CSV após o teste com QPS, percentis de latência, contagens de sucesso/falha e motivos de falha. Você pode parar um teste em execução a qualquer momento.

## NetAssistant vs JMeter e wrk

| Dimensão | NetAssistant | JMeter / wrk |
| ---- | ---- | ---- |
| Forma | Interface gráfica, pronto para usar | Orientado a scripts/configuração |
| Protocolo | TCP/UDP bruto | Principalmente HTTP; TCP via plugins ou scripts |
| Curva de aprendizado | Baixa, preencha os parâmetros | Maior, requer cenários e scripts |
| Testes distribuídos | Não | Sim |
| Integração com CI | Não adequado | Adequado |
| Melhor fase | Desenvolvimento, validação rápida | Programas completos de teste de carga e regressões |

O NetAssistant serve para **testes de carga rápidos durante o desenvolvimento**, não é um substituto do JMeter ou do wrk. Use uma plataforma dedicada de teste de carga para testes distribuídos, com scripts e de regressão de longo prazo.

## Dicas práticas

- Aqueça com carga baixa antes de aumentar a concorrência
- Mantenha o gerador de carga e o destino no mesmo segmento de rede quando possível
- Observe a CPU, a memória, a contagem de conexões e os logs de erro do servidor durante o teste
- Use conexões longas para vazão e conexões curtas para medir o custo de estabelecimento
- Nunca faça teste de carga em serviços que você não tem permissão para testar

## FAQ

### Como fazer um teste de carga em um servidor TCP?

Abra a página de carga, insira o destino, a concorrência, a taxa de envio e o payload, escolha o modo e o tipo de conexão e inicie.

### Devo olhar o QPS ou a latência p99?

Ambos. O QPS mostra a vazão; o p99 mostra a latência de cauda. Olhar apenas um deles pode levar a uma conclusão errada.

### Há suporte a teste de carga UDP?

Sim, tanto TCP quanto UDP suportam os modos Ping-Pong e de vazão.

### Há suporte a conexões curtas?

Sim. Conexões curtas criam uma nova conexão por requisição; conexões longas as reutilizam.

### Posso exportar um relatório?

Sim, exporte um CSV com QPS, percentis de latência e motivos de falha.

### Qual é a diferença em relação ao JMeter ou ao wrk?

JMeter e wrk são melhores para scripts, testes distribuídos e CI. O NetAssistant é melhor para validação de TCP/UDP bruto com interface gráfica.

## Páginas relacionadas

- [Guia de teste de carga](/pt-BR/guide/stress)
- [Ferramenta de depuração TCP](/pt-BR/tcp-debug-tool)
- [Sticky packets TCP](/pt-BR/tcp-sticky-packet)
- [Todos os recursos](/pt-BR/features)
- [Baixar o NetAssistant](/pt-BR/download)
