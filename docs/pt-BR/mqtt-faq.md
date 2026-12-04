---
title: FAQ de MQTT - Cliente, portas, TLS e assinaturas
description: "FAQ do cliente MQTT: como escolher um cliente, a porta padrão do MQTT (1883 ou 8883), IDs do cliente, TLS, retain, QoS e por que você não recebe mensagens após assinar."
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
            "name": "Qual cliente MQTT é melhor?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Escolha o MQTTX quando precisar de scripts, visualização de dados e recursos completos de 5.0; o MQTT Explorer quando precisar de uma árvore de tópicos de todo o broker com valores retidos e limpeza; o MQTT.fx quando você já tiver uma licença comercial; e o NetAssistant quando quiser um cliente gratuito e leve que mantém a depuração TCP/UDP e MQTT em um só app."
            }
          },
          {
            "@type": "Question",
            "name": "Qual é a porta padrão do MQTT?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "O MQTT simples usa 1883 por padrão, o TLS usa 8883 e o WebSocket costuma usar 8083/8084. O NetAssistant oferece suporte às quatro portas por meio de mqtt://, mqtts://, ws:// e wss://, com um Caminho WebSocket configurável (padrão /mqtt)."
            }
          },
          {
            "@type": "Question",
            "name": "Um ID do cliente pode ser reutilizado?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Não: um ID do cliente deve ser exclusivo no mesmo broker. Quando é reutilizado, a conexão mais nova derruba o cliente anterior; duplicar uma conexão gera um novo ID automaticamente."
            }
          },
          {
            "@type": "Question",
            "name": "MQTT 3.1.1 ou 5.0?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Use 3.1.1 para dispositivos e brokers mais antigos ou para publicação e assinatura básicas; use 5.0 quando precisar de expiração de sessão, receive maximum e códigos de motivo mais específicos. O NetAssistant usa 5.0 por padrão."
            }
          },
          {
            "@type": "Question",
            "name": "Como configuro TLS para MQTT?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Escolha mqtts:// (8883) ou wss:// (8084) e depois raízes do sistema para uma AC pública, uma AC personalizada para uma AC privada ou verificação ignorada apenas para testes temporários com certificado autoassinado; adicione um certificado de cliente e uma chave privada quando o TLS mútuo for exigido."
            }
          },
          {
            "@type": "Question",
            "name": "Por que não recebo mensagens após assinar?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Uma assinatura MQTT pode ter sucesso e ainda não entregar nada. Verifique nesta ordem: a chave da assinatura, se o tópico de publicação corresponde ao filtro, retain, QoS, a ACL do lado de publicação e as configurações de sessão; depois confira com mosquitto_sub ou outro cliente."
            }
          },
          {
            "@type": "Question",
            "name": "Como limpo uma mensagem retida?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Publique um payload vazio no mesmo tópico com retain habilitado; o broker então exclui a mensagem retida."
            }
          },
          {
            "@type": "Question",
            "name": "Por que mensagens QoS 1 duplicam?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "O QoS 1 é pelo menos uma vez, então retransmissões ou reconexões podem entregar duplicatas e a aplicação precisa deduplicar; só o QoS 2 garante exatamente uma vez."
            }
          },
          {
            "@type": "Question",
            "name": "Quando a mensagem de última vontade é enviada?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Somente em uma desconexão anormal, por exemplo queda de rede, processo encerrado à força ou timeout de keep-alive; uma desconexão intencional não a dispara."
            }
          },
          {
            "@type": "Question",
            "name": "O NetAssistant oferece suporte a teste de carga MQTT?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Ainda não. O motor de teste de carga do NetAssistant cobre apenas TCP/UDP; use MQTTX Bench ou emqtt_bench para testes de carga MQTT."
            }
          },
          {
            "@type": "Question",
            "name": "O que é um cliente MQTT?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Um cliente MQTT é uma ferramenta que se conecta a um broker, assina tópicos, publica mensagens e mostra o tráfego. Use-o para verificar o envio de dados de dispositivos e comandos de plataforma durante a integração, ou para reproduzir um problema durante o desenvolvimento da plataforma."
            }
          },
          {
            "@type": "Question",
            "name": "O NetAssistant é gratuito?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Sim, gratuito e open source sob Apache-2.0, sem período de teste e sem gerenciamento de licenças."
            }
          },
          {
            "@type": "Question",
            "name": "Quais plataformas são suportadas?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Windows 10/11, Ubuntu 22.04 ou superior e macOS 10.15 ou superior, cobrindo x64 e ARM64."
            }
          },
          {
            "@type": "Question",
            "name": "E se a conexão for recusada?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Primeiro confirme se a porta está acessível, se o endereço, o tipo de conexão e a porta correspondem, se o ID do cliente é exclusivo e se a conta tem permissão; depois use o código de retorno do CONNACK ou o código de motivo do 5.0 para identificar a causa. Veja [Solução de problemas de MQTT](/pt-BR/mqtt-troubleshooting)."
            }
          },
          {
            "@type": "Question",
            "name": "Como recebo mensagens offline?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Use um ID do cliente fixo e mantenha uma sessão persistente: desligue a sessão limpa no 3.1.1, ou desligue o Clean Start com expiração de sessão maior que 0 no 5.0, e o broker mantém as mensagens offline."
            }
          }
        ]
      }
---

# FAQ de MQTT: escolha de cliente, conexões e assinaturas

Esta página reúne as perguntas que mais aparecem ao escolher um cliente, conectar e assinar ou publicar, com uma resposta curta e um atalho para a página que aprofunda o assunto. As instruções passo a passo ficam nas páginas temáticas; aqui não repetimos tutoriais longos.

## Escolha de um cliente

### O que é um cliente MQTT?

Um cliente MQTT é uma ferramenta que se conecta a um broker, assina tópicos, publica mensagens e mostra o tráfego. Use-o para verificar o envio de dados de dispositivos e comandos de plataforma durante a integração, ou para reproduzir um problema durante o desenvolvimento da plataforma.

### Qual cliente MQTT é melhor?

| Necessidade | Recomendação |
| ---- | ---- |
| Scripts, visualização de dados, 5.0 completo | MQTTX |
| Árvore de tópicos de todo o broker, limpeza de retidos, gráficos numéricos | MQTT Explorer |
| Uma licença comercial já comprada, cadeia de ferramentas 5.0 completa | MQTT.fx |
| Gratuito e open source, leve, fluxo de mensagens + árvore de tópicos da sessão, TCP/UDP e MQTT no mesmo app | NetAssistant |

Escolha o MQTTX quando precisar de scripts, visualização de dados e recursos completos de 5.0; o MQTT Explorer quando precisar de uma árvore de tópicos de todo o broker com valores retidos e limpeza; o MQTT.fx quando você já tiver uma licença comercial; e o NetAssistant quando quiser um cliente gratuito e leve que mantém a depuração TCP/UDP e MQTT em um só app.

Nenhuma ferramenta cobre todos os cenários. Para publicar e assinar no dia a dia, um cliente leve economiza recursos; a visão Tópicos do NetAssistant filtra o fluxo por tópico exato ou prefixo, enquanto mapear a estrutura de mensagens retidas de um broker continua mais direto no MQTT Explorer.

### O NetAssistant é gratuito?

Sim, gratuito e open source sob Apache-2.0, sem período de teste e sem gerenciamento de licenças.

### Quais plataformas são suportadas?

Windows 10/11, Ubuntu 22.04 ou superior e macOS 10.15 ou superior, cobrindo x64 e ARM64.

## Dúvidas sobre conexão

### Qual é a porta padrão do MQTT?

O MQTT simples usa 1883 por padrão, o TLS usa 8883 e o WebSocket costuma usar 8083/8084. O NetAssistant oferece suporte às quatro portas por meio de mqtt://, mqtts://, ws:// e wss://, com um Caminho WebSocket configurável (padrão /mqtt).

### Um ID do cliente pode ser reutilizado?

Não: um ID do cliente deve ser exclusivo no mesmo broker. Quando é reutilizado, a conexão mais nova derruba o cliente anterior; duplicar uma conexão gera um novo ID automaticamente.

### MQTT 3.1.1 ou 5.0?

Use 3.1.1 para dispositivos e brokers mais antigos ou para publicação e assinatura básicas; use 5.0 quando precisar de expiração de sessão, receive maximum e códigos de motivo mais específicos. O NetAssistant usa 5.0 por padrão.

### Como configuro TLS para MQTT?

Escolha mqtts:// (8883) ou wss:// (8084) e depois raízes do sistema para uma AC pública, uma AC personalizada para uma AC privada ou verificação ignorada apenas para testes temporários com certificado autoassinado; adicione um certificado de cliente e uma chave privada quando o TLS mútuo for exigido.

### E se a conexão for recusada?

Primeiro confirme se a porta está acessível, se o endereço, o tipo de conexão e a porta correspondem, se o ID do cliente é exclusivo e se a conta tem permissão; depois use o código de retorno do CONNACK ou o código de motivo do 5.0 para identificar a causa. Veja [Solução de problemas de MQTT](/pt-BR/mqtt-troubleshooting).

## Assinatura e publicação

### Por que não recebo mensagens após assinar?

Uma assinatura MQTT pode ter sucesso e ainda não entregar nada. Verifique nesta ordem: a chave da assinatura, se o tópico de publicação corresponde ao filtro, retain, QoS, a ACL do lado de publicação e as configurações de sessão; depois confira com `mosquitto_sub` ou outro cliente.

### Como limpo uma mensagem retida?

Publique um payload vazio no mesmo tópico com retain habilitado; o broker então exclui a mensagem retida.

### Por que mensagens QoS 1 duplicam?

O QoS 1 é pelo menos uma vez, então retransmissões ou reconexões podem entregar duplicatas e a aplicação precisa deduplicar; só o QoS 2 garante exatamente uma vez.

### Quando a mensagem de última vontade é enviada?

Somente em uma desconexão anormal, por exemplo queda de rede, processo encerrado à força ou timeout de keep-alive; uma desconexão intencional não a dispara.

### Como recebo mensagens offline?

Use um ID do cliente fixo e mantenha uma sessão persistente: desligue a sessão limpa no 3.1.1, ou desligue o Clean Start com expiração de sessão maior que 0 no 5.0, e o broker mantém as mensagens offline.

### O NetAssistant oferece suporte a teste de carga MQTT?

Ainda não. O motor de teste de carga do NetAssistant cobre apenas TCP/UDP; use MQTTX Bench ou `emqtt_bench` para testes de carga MQTT.

## Próximos passos

- Conectar a um broker do zero: [Tutorial de MQTT](/pt-BR/guide/mqtt)
- Recursos e configurações completos: [Cliente MQTT](/pt-BR/mqtt-client)
- TLS e autenticação mútua: [MQTT TLS](/pt-BR/mqtt-tls)
- Sessões e códigos de motivo do 5.0: [MQTT 5.0](/pt-BR/mqtt-5)
- Cenários de teste: [Verificações de QoS, retain e última vontade](/pt-BR/mqtt-testing)
- Instalação por plataforma: [Windows](/pt-BR/download), [macOS](/pt-BR/download), [Linux](/pt-BR/download)
- Diferenças em relação ao MQTT.fx: [Comparativo com o MQTT.fx](/pt-BR/compare/mqtt-fx)
- Todas as opções: [Visão geral comparativa de clientes MQTT](/pt-BR/compare/)
- [Baixar o NetAssistant](/pt-BR/download)
