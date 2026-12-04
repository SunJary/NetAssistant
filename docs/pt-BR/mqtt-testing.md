---
title: Ferramenta de teste MQTT - QoS, retain, última vontade e curingas
description: "Ferramenta de teste MQTT para QoS 0/1/2, retain e limpeza, última vontade, assinaturas com curingas, verificação de ACL e resposta automática, com a observação clara de que o teste de carga MQTT não é suportado."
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
            "name": "Como testo uma mensagem de última vontade no MQTT?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Configure o tópico, o payload, o QoS e o retain da última vontade em Configurações adicionais, conecte e assine esse tópico a partir de outro cliente; depois encerre o processo à força ou derrube a rede para romper a conexão de forma anormal. Clicar em Desconectar é uma desconexão normal e não dispara a última vontade."
            }
          },
          {
            "@type": "Question",
            "name": "Como limpo uma mensagem retida?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Publique um payload vazio no mesmo tópico com retain habilitado, e o broker remove a mensagem retida daquele tópico; novos assinantes deixarão de recebê-la."
            }
          },
          {
            "@type": "Question",
            "name": "Por que o QoS 1 entrega mensagens duplicadas?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "O QoS 1 tem semântica de pelo menos uma vez, então retransmissão ou reconexões podem entregar uma mensagem duas vezes. Elimine duplicatas na aplicação por ID de mensagem ou chave de negócio; só o QoS 2 garante exatamente uma vez."
            }
          },
          {
            "@type": "Question",
            "name": "Por que não recebo mensagens com uma assinatura com curinga?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Causas comuns são um tópico que não corresponde aos níveis do filtro, # fora da última posição, + que não ocupa um nível inteiro ou a assinatura de um tópico de sistema $ sem uma assinatura explícita."
            }
          },
          {
            "@type": "Question",
            "name": "Posso fazer teste de carga de MQTT?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "O teste de carga do NetAssistant se aplica apenas a TCP/UDP e não oferece teste de carga MQTT. Para testes de simultaneidade e throughput de MQTT, use ferramentas dedicadas como MQTTX Bench ou emqtt_bench."
            }
          }
        ]
      }
---

# Ferramenta de teste MQTT: verifique QoS, retain, última vontade e curingas

O que você realmente precisa confirmar durante a integração raramente é "consegue conectar", mas "as mensagens vão se perder, vão duplicar, podem ser recuperadas após ficar offline e as permissões são aplicadas". Os cenários abaixo podem ser feitos com duas conexões do NetAssistant (uma assinando e outra publicando), sem scripts extras.

## Antes de começar

- Um broker funcionando; um Mosquitto local basta. Para configurar, veja [o tutorial de MQTT](/pt-BR/guide/mqtt)
- Duas conexões MQTT: uma assinando o tópico alvo e outra publicando
- Para observar o comportamento offline, use um ID do cliente fixo e acompanhe a sessão limpa / Clean Start

## Verificando QoS 0/1/2

| QoS | Semântica | O que observar |
| ---- | ---- | ---- |
| 0 | No máximo uma vez | Envio mais rápido; mensagens podem se perder quando a rede está instável, sem confirmação do broker |
| 1 | Pelo menos uma vez | Duplicatas são possíveis; desconectar e reconectar é uma boa forma de observar reentrega e duplicatas |
| 2 | Exatamente uma vez | Maior sobrecarga; não deve duplicar em condições normais |

Método de teste: assine `test/qos/#`, publique o mesmo payload com QoS 0/1/2 e compare a quantidade e o tempo das mensagens. Duplicatas no QoS 1 são um comportamento permitido pelo protocolo, não um bug do cliente; elimine duplicatas no lado do negócio quando necessário.

No 5.0, uma publicação recusada mostra o código de motivo na notificação, por exemplo `0x87` não autorizado ou `0x97` cota excedida; no 3.1.1 você só vê uma falha local de envio e precisa verificar os logs do broker.

## Teste de retain

1. Publique uma mensagem em `test/retain` com **retain** habilitado
2. Abra uma nova conexão e assine `test/retain`; a última mensagem retida deve chegar imediatamente
3. Publique um payload vazio com retain habilitado para limpar a mensagem retida daquele tópico
4. Assine de novo a partir de uma nova conexão e confirme que nada é recebido

Observação: o retain é comportamento do broker. Alguns brokers ou plataformas na nuvem o desabilitam, e uma publicação pode retornar `0x9A` (retain não suportado).

## Teste de última vontade

1. Nas "Configurações adicionais" da conexão, habilite a última vontade e preencha tópico, payload, QoS e retain
2. Assine o tópico da vontade a partir de outra conexão
3. Após conectar, encerre o processo do NetAssistant à força, ou derrube a rede e aguarde o timeout de keep-alive
4. O assinante deve receber a mensagem de última vontade

Clicar em "Desconectar" é uma desconexão normal e não dispara a vontade. O NetAssistant não oferece suporte ao Will Delay do 5.0; a vontade é publicada assim que o broker detecta a desconexão anormal. Se ela não chegar, verifique a permissão de publicação para o tópico da vontade e o filtro de assinatura.

## Curingas e tópicos de sistema

| Filtro | Corresponde a | Não corresponde a |
| ---- | ---- | ---- |
| `device/+/status` | `device/1/status` | `device/1/2/status`, `device/status` |
| `device/#` | `device`, `device/1/status` | Tópicos de sistema que começam com `$` |
| `$SYS/#` | `$SYS/broker/uptime` e similares | Tópicos de negócio comuns |

`#` deve ficar na última posição, e `+` deve ocupar um nível inteiro. Assinaturas compartilhadas `$share/group/topic` não são suportadas, e a assinatura falha.

## Teste de ACL e permissões

Use uma conta restrita para verificar conexão, assinatura e publicação separadamente:

- Conexão recusada: 5.0 retorna `0x87`, 3.1.1 retorna o código 5
- Assinatura recusada: 5.0 SUBACK `0x87`; a chave da assinatura desliga automaticamente com uma mensagem
- Publicação recusada: 5.0 PUBACK `0x87`; a notificação no canto superior direito mostra o tópico e o motivo

Uma ACL que permite assinar mas não publicar deixa o assinante sem receber nada; ao solucionar problemas, primeiro confirme que o publicador tem sucesso.

## Mensagens offline e sessões

- 3.1.1: desligue a sessão limpa, use um ID do cliente fixo, assine com QoS 1, desconecte, publique e reconecte para observar a reentrega
- 5.0: desligue o Clean Start, defina a expiração de sessão como um valor positivo (por exemplo 300 segundos) e siga os mesmos passos
- Com sessão limpa / Clean Start ligado, a sessão é limpa ao desconectar e as mensagens offline não são reentregues

Os brokers têm seus próprios limites de tamanho da fila offline e política de expiração; o resultado depende da configuração do broker.

## Resposta automática e envio periódico

- **Resposta automática**: a resposta é publicada de volta no tópico em que a mensagem chegou, útil para simular um dispositivo respondendo a comandos da plataforma
- **Envio periódico**: envia no tópico de publicação atual em um intervalo, útil para simular heartbeats ou relatórios periódicos

Ambos reutilizam os recursos de depuração existentes e não adicionam scripts. Ao testar a resposta automática, evite um loop em que a resposta volte a corresponder à regra; restrinja a regra ou reduza a frequência se necessário.

## Teste de carga não é suportado

O teste de carga MQTT não é suportado: o motor de carga se aplica apenas a TCP/UDP, e o modo MQTT não oferece teste de carga de número de conexões, throughput ou latência. Para teste de carga MQTT, use MQTTX Bench, emqtt_bench ou ferramentas semelhantes; esta ferramenta é mais adequada para verificação funcional e observação do comportamento de uma única conexão.

## FAQ

### Como testo uma mensagem de última vontade no MQTT?

Configure o tópico, o payload, o QoS e o retain da última vontade em Configurações adicionais, conecte e assine esse tópico a partir de outro cliente; depois encerre o processo à força ou derrube a rede para romper a conexão de forma anormal. Clicar em Desconectar é uma desconexão normal e não dispara a última vontade.

### Como limpo uma mensagem retida?

Publique um payload vazio no mesmo tópico com retain habilitado, e o broker remove a mensagem retida daquele tópico; novos assinantes deixarão de recebê-la.

### Por que o QoS 1 entrega mensagens duplicadas?

O QoS 1 tem semântica de pelo menos uma vez, então retransmissão ou reconexões podem entregar uma mensagem duas vezes. Elimine duplicatas na aplicação por ID de mensagem ou chave de negócio; só o QoS 2 garante exatamente uma vez.

### Por que não recebo mensagens com uma assinatura com curinga?

Causas comuns são um tópico que não corresponde aos níveis do filtro, `#` fora da última posição, `+` que não ocupa um nível inteiro ou a assinatura de um tópico de sistema `$` sem uma assinatura explícita.

### Posso fazer teste de carga de MQTT?

O teste de carga do NetAssistant se aplica apenas a TCP/UDP e não oferece teste de carga MQTT. Para testes de simultaneidade e throughput de MQTT, use ferramentas dedicadas como MQTTX Bench ou emqtt_bench.

## Páginas relacionadas

- Parâmetros e interface: [Cliente MQTT](/pt-BR/mqtt-client)
- Causas de falha e códigos de motivo: [Solução de problemas de MQTT](/pt-BR/mqtt-troubleshooting)
- Sessões e códigos de motivo do 5.0: [Cliente MQTT 5.0](/pt-BR/mqtt-5)
- [Baixar o NetAssistant](/pt-BR/download)
