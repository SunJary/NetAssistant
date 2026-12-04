---
title: Alternativa ao MQTT.fx - Cliente MQTT gratuito e leve
description: "O MQTT.fx 5.x é um cliente Java comercial da Softblade com teste gratuito; o NetAssistant é uma alternativa gratuita e open source ao MQTT 3.1.1 / 5.0 com TLS e TCP/UDP."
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
            "name": "O MQTT.fx é gratuito?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "O MQTT.fx 5.x é atualmente um produto comercial da Softblade que oferece um teste gratuito e sessões de demonstração; a versão gratuita 1.x mais antiga encontrada online é um lançamento legado com um modelo de licenciamento diferente. Consulte o site oficial para preços e termos de teste exatos."
            }
          },
          {
            "@type": "Question",
            "name": "O NetAssistant pode substituir o MQTT.fx?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Pode, para depuração gratuita e leve e para trabalho misto de TCP/UDP mais MQTT; se você depende da cadeia completa de ferramentas MQTT 5 do MQTT.fx, de scripts ou de uma licença que já possui, continuar com ele é a melhor escolha."
            }
          },
          {
            "@type": "Question",
            "name": "Qual é a maior diferença entre eles?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Licenciamento e stack: o MQTT.fx 5.x é um cliente Java comercial, enquanto o NetAssistant é um app nativo em Rust, open source sob Apache-2.0, que usa cerca de 20MB de memória e inclui depuração TCP/UDP no mesmo app."
            }
          },
          {
            "@type": "Question",
            "name": "O NetAssistant oferece suporte a MQTT 5.0?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Ele oferece o básico: Clean Start, expiração de sessão, receive maximum e códigos de motivo para conexão, assinatura e publicação; recursos avançados como propriedades do usuário, Will Delay e assinaturas compartilhadas não são oferecidos."
            }
          },
          {
            "@type": "Question",
            "name": "É difícil migrar do MQTT.fx?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Não. Crie uma conexão MQTT, informe o mesmo broker, porta e conta, configure o TLS conforme a origem do certificado e assine seus tópicos originais; quando os dois clientes se conectam ao mesmo tempo, os IDs do cliente precisam ser diferentes."
            }
          }
        ]
      }
---

# Alternativa ao MQTT.fx: gratuito, open source ou comercial

O MQTT.fx é um dos primeiros clientes MQTT gráficos que muitos desenvolvedores de IoT experimentaram; a versão 5.x agora é oferecida comercialmente pela Softblade com um teste gratuito. O NetAssistant não tenta igualá-lo recurso por recurso. Ele segue outro caminho como alternativa gratuita e open source ao MQTT.fx: cerca de 20MB de memória, um app desktop nativo, com depuração TCP/UDP e MQTT em um só lugar.

## O que o MQTT.fx é hoje

- **Produto comercial**: o MQTT.fx 5.x exige uma licença, e o site oficial oferece um teste gratuito e sessões de demonstração; o prazo e o preço exatos são definidos pelo site oficial
- **Cliente desktop Java**: multiplataforma, cobrindo perfis de conexão, navegação de tópicos, edição de mensagens, QoS, retain e TLS
- **Recursos do MQTT 5**: a documentação oficial descreve os recursos do MQTT 5, e a completude depende da documentação e da versão oficiais
- **Tutoriais antigos**: muitos tutoriais 1.x online se referem ao lançamento gratuito mais antigo, cujo modelo de licenciamento difere do 5.x atual

## Como o NetAssistant difere

- **Gratuito e open source**: Apache-2.0, todos os recursos disponíveis, sem período de teste e sem gerenciamento de licenças
- **Rust nativo**: não é um wrapper Java nem Electron, usa cerca de 20MB de memória e é mais leve em máquinas de campo de baixa especificação e desktops remotos
- **Escopo de protocolo mais amplo**: cliente e servidor TCP/UDP mais MQTT 3.1.1 / 5.0 sobre TCP, TLS e WebSocket
- **Controle de TLS mais fino**: raízes do sistema / AC personalizada / verificação ignorada, com certificado de cliente para TLS mútuo
- **Limites claros**: sem scripts, sem cliente independente para o protocolo WebSocket e sem recursos avançados de 5.0; feito para verificar funcionalidades, não para ser uma bancada completa

## Tabela comparativa

| Dimensão | NetAssistant | MQTT.fx 5.x |
| ---- | ---- | ---- |
| Licença e custo | Apache-2.0, gratuito | Licença comercial com teste |
| Stack | Rust nativo | Cliente desktop Java |
| Consumo de recursos | Cerca de 20MB de memória | Depende da instância em execução |
| Escopo de protocolo | TCP/UDP + MQTT | MQTT |
| Versão MQTT | 3.1.1 / 5.0 (básico do 5.0) | 3.1.1 / 5.0 (conforme a documentação oficial) |
| TLS / TLS mútuo | Suportado | Suportado |
| Navegação de tópicos | Fluxo de mensagens + etiquetas de tópico + busca | Navegador de tópicos + editor de mensagens |
| Scripts e 5.0 avançado | Não suportado | Conforme a versão oficial |
| Teste de carga MQTT | Não suportado | Fora do escopo desta página |

## Quando continuar com o MQTT.fx

- Você já comprou uma licença e o fluxo de trabalho da sua equipe gira em torno dela
- Você precisa de edição mais completa de propriedades do MQTT 5 e ferramentas avançadas
- Você precisa de scripts ou de processamento de mensagens mais complexo
- Você está mais acostumado com o navegador de tópicos e o editor de mensagens dele

## Quando migrar para o NetAssistant

- Você não quer comprar uma licença para depurações ocasionais, ou precisa de uma ferramenta open source que possa distribuir livremente
- A máquina tem pouca memória, ou o cliente fica aberto por longos períodos em área de trabalho remota
- O mesmo local tem protocolos proprietários TCP/UDP e MQTT
- Você precisa de mTLS, AC personalizada ou códigos de motivo do MQTT 5 para solução de problemas básica
- Você só precisa verificar conexões, assinaturas, publicações e o conteúdo das mensagens

## Migrando do MQTT.fx

1. Crie uma conexão MQTT no NetAssistant e informe o mesmo broker, porta e conta
2. Configure o TLS conforme a origem do certificado; se o broker usa 8883, escolha mqtts:// (8883)
3. Assine os tópicos ou curingas que você usava no MQTT.fx
4. Reproduza uma publicação na área de envio, busque palavras-chave na visualização de mensagens e exporte JSON quando necessário
5. Quando os dois clientes se conectam ao mesmo tempo, os IDs do cliente precisam ser diferentes

MQTT.fx é uma marca registrada da Softblade GmbH. Esta página apenas compara produtos e não tem vínculo com a Softblade.

## FAQ

### O MQTT.fx é gratuito?

O MQTT.fx 5.x é atualmente um produto comercial da Softblade que oferece um teste gratuito e sessões de demonstração; a versão gratuita 1.x mais antiga encontrada online é um lançamento legado com um modelo de licenciamento diferente. Consulte o site oficial para preços e termos de teste exatos.

### O NetAssistant pode substituir o MQTT.fx?

Pode, para depuração gratuita e leve e para trabalho misto de TCP/UDP mais MQTT; se você depende da cadeia completa de ferramentas MQTT 5 do MQTT.fx, de scripts ou de uma licença que já possui, continuar com ele é a melhor escolha.

### Qual é a maior diferença entre eles?

Licenciamento e stack: o MQTT.fx 5.x é um cliente Java comercial, enquanto o NetAssistant é um app nativo em Rust, open source sob Apache-2.0, que usa cerca de 20MB de memória e inclui depuração TCP/UDP no mesmo app.

### O NetAssistant oferece suporte a MQTT 5.0?

Ele oferece o básico: Clean Start, expiração de sessão, receive maximum e códigos de motivo para conexão, assinatura e publicação; recursos avançados como propriedades do usuário, Will Delay e assinaturas compartilhadas não são oferecidos.

### É difícil migrar do MQTT.fx?

Não. Crie uma conexão MQTT, informe o mesmo broker, porta e conta, configure o TLS conforme a origem do certificado e assine seus tópicos originais; quando os dois clientes se conectam ao mesmo tempo, os IDs do cliente precisam ser diferentes.

## Páginas relacionadas

- Diferenças em relação ao MQTTX: [Comparativo da alternativa MQTTX](/pt-BR/comparison-mqttx)
- Diferenças em relação ao MQTT Explorer: [Comparativo com o MQTT Explorer](/pt-BR/compare/mqtt-explorer)
- Recursos e parâmetros: [Cliente MQTT](/pt-BR/mqtt-client)
- Coleção de perguntas frequentes: [FAQ de MQTT](/pt-BR/mqtt-faq)
- [Baixar o NetAssistant](/pt-BR/download)
