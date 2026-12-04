---
title: "Teste de carga - QPS e percentis de latência"
description: "Guia de teste de carga TCP/UDP do NetAssistant: modos Ping-Pong e de vazão, templates de variáveis, QPS em tempo real, latência p50/p95/p99 e exportação de relatório em CSV."
---

# Teste de carga

O NetAssistant traz um motor integrado de teste de carga TCP/UDP de alta concorrência para avaliar a vazão de concorrência, a distribuição de latência e a estabilidade de um servidor. O motor é uma camada puramente lógica com zero dependência do GPUI e usa um token bucket para controle preciso da taxa de envio.

Para a capacidade geral, como ele se diferencia do JMeter/wrk e quando usá-lo, veja [Teste de carga TCP/UDP](/pt-BR/tcp-stress-test).

## Configurando um teste

1. Mude para a página de teste de carga pela entrada "Stress" na barra de abas
2. Preencha o endereço de destino, a porta, o número de clientes simultâneos, a taxa de envio e o conteúdo da mensagem
3. O conteúdo da mensagem suporta templates de variáveis (veja abaixo)
4. Opcionalmente, defina o "Trailer" (Inherit / None / LF / CRLF), anexado a cada pacote no envio; "Inherit" segue a configuração de sufixo do painel de mensagens
5. Escolha o modo de teste e o modo de conexão
6. Clique em iniciar; a configuração do teste de carga é salva automaticamente e restaurada na próxima vez que você a abrir

![Configurando um teste de carga (modo escuro)](../../../assets/screenshots/en/screenshot_udp_stress_dark.png)

## Modos de teste

| Modo | Descrição | Caso de uso |
| ---- | ----------- | -------- |
| Ping-Pong (ida e volta) | Espera uma resposta após cada envio e coleta a latência RTT (p50/p95/p99/média/máx.) | Teste de desempenho de API |
| Vazão | Apenas envia, sem esperar respostas, sem estatísticas de latência | Teste de vazão máxima |

Modos de conexão: **conexão curta** (uma nova conexão por requisição) e **conexão longa**.

## Templates de variáveis

O conteúdo da mensagem suporta os seguintes templates de variáveis, substituídos dinamicamente a cada envio:

| Template | Significado |
| -------- | ------- |
| `${seq}` | Número de sequência global |
| `${worker_id}` | ID da thread de trabalho |
| `${counter}` | Contador local |
| `${timestamp}` | Timestamp |
| `${uuid}` | UUID aleatório |
| `${random:min:max}` | Inteiro aleatório |

## Métricas em tempo real

Enquanto o teste está em execução, o painel de carga mostra em tempo real:

- **QPS**: valor atual e pico
- **Estatísticas de envio**: total enviado / bem-sucedido / com falha
- **Estatísticas de conexão**: conexões ativas (atual/pico), desconexões/reconexões
- **Estatísticas de tráfego**: bytes enviados e recebidos
- **Percentis de latência**: p50 / p95 / p99 / média / máx. (apenas no modo Ping-Pong)
- **Detalhamento de falhas**: falha de conexão / falha de envio / timeout de recebimento / fechamento pelo par / falha de verificação, para ajudar a localizar gargalos rapidamente

![Resultados do teste de carga](../../../assets/screenshots/en/screenshot_stress.png)

## Exportação de relatório

Após o término do teste, você pode exportar um relatório detalhado de estatísticas em formato CSV; clique no botão de parar a qualquer momento para encerrar um teste em execução.

## Páginas relacionadas

- [Teste de carga TCP/UDP: capacidades e modos](/pt-BR/tcp-stress-test)
- [Tutorial de depuração TCP/UDP](/pt-BR/guide/tcp-udp)
- [Primeiros passos](/pt-BR/guide/)
- [Todos os recursos](/pt-BR/features)
