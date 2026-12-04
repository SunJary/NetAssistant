---
title: "Cliente MQTT 5.0: expiração de sessão e códigos de motivo vs 3.1.1"
description: "O que o NetAssistant cobre no MQTT 5.0: clean start, expiração de sessão, receive maximum e códigos de motivo, como difere do 3.1.1 e o que falta."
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
            "name": "O NetAssistant oferece suporte à especificação completa do MQTT 5.0?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Ele cobre o básico: troca de versão do protocolo, clean start, expiração de sessão, receive maximum e códigos de motivo em conexão, assinatura, publicação e desconexão. Recursos avançados como propriedades do usuário, Will Delay, identificadores de assinatura e assinaturas compartilhadas não são oferecidos."
            }
          },
          {
            "@type": "Question",
            "name": "Devo escolher 5.0 ou 3.1.1?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Escolha 5.0 quando o broker oferecer suporte e você precisar de expiração de sessão ou códigos de motivo mais específicos; escolha 3.1.1 para dispositivos e brokers mais antigos ou publicação/assinatura simples, onde o comportamento é mais simples."
            }
          },
          {
            "@type": "Question",
            "name": "Qual valor a expiração de sessão deve ter?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "0 expira a sessão ao desconectar; um número positivo de segundos faz o broker manter a sessão e as mensagens offline por esse período. Para testar mensagens offline, desligue o clean start e defina uma expiração positiva."
            }
          },
          {
            "@type": "Question",
            "name": "Para que serve o receive maximum?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Ele limita quantas mensagens QoS 1/2 o broker pode entregar simultaneamente, evitando que dispositivos ou clientes fiquem sobrecarregados por mensagens em andamento. Deixe vazio para omitir a propriedade e permitir que o broker use seu padrão."
            }
          },
          {
            "@type": "Question",
            "name": "Onde posso ver o código de motivo de falha de assinatura do MQTT 5.0?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "A chave da assinatura aguarda a confirmação do broker; em caso de falha, as notificações e os logs mostram o código de motivo do SUBACK, como 0x87 não autorizado, 0x8F filtro inválido ou 0x97 cota excedida."
            }
          }
        ]
      }
---

# Cliente MQTT 5.0: sessões, códigos de motivo e diferenças do 3.1.1

O MQTT 5.0 não é apenas um número de versão maior: ele grava no protocolo os motivos de conexões recusadas, assinaturas com falha e publicações rejeitadas, e adiciona propriedades de expiração de sessão e controle de fluxo. A implementação 5.0 do NetAssistant foca no que a depuração mais precisa — motivos de falha legíveis e sessões offline controláveis — sem abrir mão de seu perfil leve.

## O que o 5.0 resolve

- **Motivos de falha legíveis**: o broker retorna um código de motivo específico quando recusa uma conexão, assinatura ou publicação, em vez de um simples "falhou"
- **Sessões controláveis**: a expiração de sessão decide por quanto tempo o broker mantém a sessão e as mensagens offline após uma desconexão
- **Controle de fluxo ajustável**: o receive maximum limita quantas mensagens QoS 1/2 podem estar em andamento ao mesmo tempo
- **Versões alternáveis**: alterne a mesma configuração de conexão entre 3.1.1 e 5.0 para comparar o comportamento do broker

## Recursos suportados

| Recurso | NetAssistant 5.0 | Observações |
| ---- | ---- | ---- |
| Clean Start | Suportado | Reutiliza a chave de sessão limpa no formulário de conexão; o clean start é forçado quando o ID do cliente está vazio |
| Expiração de sessão | Suportado | Em segundos; omitido quando vazio; 0 expira ao desconectar |
| Receive maximum | Suportado | 1–65535; omitido quando vazio |
| Códigos de motivo de conexão | Suportado | Mostra o código de motivo e a string de motivo do broker quando o CONNACK é recusado |
| Códigos de motivo de assinatura | Suportado | Mostra o código de motivo exato quando o SUBACK falha |
| Códigos de motivo de publicação | Suportado | Motivos de falha em PUBACK / PUBREC para QoS 1/2 |
| Motivos de desconexão | Suportado | Mostra o motivo quando o broker envia DISCONNECT |
| QoS / retain / última vontade | Suportado | Mesmo comportamento do 3.1.1 |

## Recursos avançados não oferecidos

A versão atual não oferece os seguintes recursos; use o MQTTX ou outra implementação completa quando precisar deles:

- Propriedades do usuário
- Will Delay
- Identificadores de assinatura
- Assinaturas compartilhadas (`$share/...`)
- Outros recursos avançados do 5.0, como aliases de tópico

## Diferenças do 3.1.1

| Dimensão | MQTT 3.1.1 | MQTT 5.0 |
| ---- | ---- | ---- |
| Conexão recusada | Código de retorno CONNACK 1–5 | Código de motivo, por exemplo `0x86` credenciais inválidas, `0x87` não autorizado |
| Falha de assinatura | Apenas recusa | Código de motivo SUBACK que distingue permissões, filtro e cota |
| Falha de publicação | O PUBACK não traz código de motivo | Pode trazer um código de motivo para identificar problemas de ACL e tópico |
| Expiração de sessão | Não disponível | 0 ou um número positivo de segundos |
| Receive maximum | Não disponível | 1–65535, opcional |
| Desconexão iniciada pelo broker | Normalmente uma desconexão simples | Pode trazer um código de motivo e uma string de motivo |

## Clean Start e expiração de sessão

- **Clean Start ligado**: cada conexão cria uma nova sessão, e o broker descarta a sessão antiga e suas mensagens offline
- **Clean Start desligado + expiração de sessão 0**: o estado é mantido enquanto conectado e limpo ao desconectar
- **Clean Start desligado + expiração de sessão > 0**: o broker mantém assinaturas e mensagens offline até a expiração, então uma reconexão retoma a entrega

Para testar mensagens offline, primeiro desligue a sessão limpa (ou seja, o Clean Start), defina a expiração de sessão como 300 segundos, assine com QoS 1 e desconecte; em seguida, publique naquele tópico e reconecte para ver se as mensagens são entregues. Os brokers diferem na forma de implementar e limitar filas offline, então o comportamento do broker é a palavra final.

Quando o ID do cliente está vazio, o 5.0 força o clean start e a expiração de sessão não tem efeito; para uma sessão persistente, preencha um ID do cliente fixo e exclusivo.

## Como definir o receive maximum

O receive maximum informa ao broker "quantas mensagens QoS 1/2 em andamento eu consigo tratar ao mesmo tempo". Deixá-lo vazio é o padrão; defina-o em dispositivos de baixa especificação, redes fracas ou quando precisar limitar rajadas:

- Memória pequena do dispositivo: defina 10–50 para reduzir o volume de entrega simultânea
- Depuração normal no desktop: deixe vazio e use o padrão do broker
- Investigação de acúmulo de mensagens: defina temporariamente um valor pequeno e observe se o broker entrega dentro dessa janela

## Referência rápida de códigos de motivo

| Código de motivo | Significado | Cenário típico |
| ---- | ---- | ---- |
| `0x84` | Versão de protocolo não suportada | O broker não oferece suporte ao 5.0 |
| `0x85` | ID do cliente inválido | Vazio, muito longo ou com caracteres inválidos |
| `0x86` | Usuário ou senha inválidos | Credenciais incorretas |
| `0x87` | Não autorizado | A ACL não permite conectar, assinar ou publicar |
| `0x88` | Servidor indisponível | Manutenção ou sobrecarga |
| `0x89` | Servidor ocupado | Tente novamente ou reduza a frequência |
| `0x8A` | Banido | Entre em contato com o administrador |
| `0x8F` | Filtro de tópico inválido | Sintaxe de curinga malformada |
| `0x90` | Nome de tópico inválido | O tópico de publicação está vazio ou contém curingas |
| `0x97` | Cota excedida | Assinaturas ou mensagens em andamento demais |
| `0x99` | Formato de payload inválido | O broker declarou validação de payload |
| `0x9F` | Taxa de conexão excedida | Reconexões rápidas demais |

Para os passos completos de solução de problemas, consulte [Solução de problemas de MQTT](/pt-BR/mqtt-troubleshooting).

## Quando escolher o 5.0

- Você precisa distinguir falhas de autorização, tópicos inválidos, limites de cota e outras causas específicas
- Você precisa testar mensagens offline e expiração de sessão
- Você precisa limitar o volume de entrega simultânea do broker
- O broker e a plataforma na nuvem oferecem suporte explícito ao 5.0

Para depuração básica de assinatura, publicação e TLS, o 3.1.1 é totalmente suficiente, com logs mais simples e compatibilidade mais ampla.

## FAQ

### O NetAssistant oferece suporte à especificação completa do MQTT 5.0?

Ele cobre o básico: troca de versão do protocolo, clean start, expiração de sessão, receive maximum e códigos de motivo em conexão, assinatura, publicação e desconexão. Recursos avançados como propriedades do usuário, Will Delay, identificadores de assinatura e assinaturas compartilhadas não são oferecidos.

### Devo escolher 5.0 ou 3.1.1?

Escolha 5.0 quando o broker oferecer suporte e você precisar de expiração de sessão ou códigos de motivo mais específicos; escolha 3.1.1 para dispositivos e brokers mais antigos ou publicação/assinatura simples, onde o comportamento é mais simples.

### Qual valor a expiração de sessão deve ter?

0 expira a sessão ao desconectar; um número positivo de segundos faz o broker manter a sessão e as mensagens offline por esse período. Para testar mensagens offline, desligue o clean start e defina uma expiração positiva.

### Para que serve o receive maximum?

Ele limita quantas mensagens QoS 1/2 o broker pode entregar simultaneamente, evitando que dispositivos ou clientes fiquem sobrecarregados por mensagens em andamento. Deixe vazio para omitir a propriedade e permitir que o broker use seu padrão.

### Onde posso ver o código de motivo de falha de assinatura do MQTT 5.0?

A chave da assinatura aguarda a confirmação do broker; em caso de falha, as notificações e os logs mostram o código de motivo do SUBACK, como 0x87 não autorizado, 0x8F filtro inválido ou 0x97 cota excedida.

## Páginas relacionadas

- Configurações de conexão e assinatura: [Cliente MQTT](/pt-BR/mqtt-client)
- Falhas de assinatura e conexões recusadas: [Solução de problemas de MQTT](/pt-BR/mqtt-troubleshooting)
- Conectar do zero: [Tutorial de MQTT](/pt-BR/guide/mqtt)
- [Baixar o NetAssistant](/pt-BR/download)
