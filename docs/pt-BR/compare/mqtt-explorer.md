---
title: Alternativa ao MQTT Explorer - Árvore de tópicos vs fluxo de mensagens
description: "Uma alternativa ao MQTT Explorer com fluxo de mensagens em ordem temporal, árvore de tópicos da sessão, busca, exportação e ~20MB de memória, enquanto o MQTT Explorer mantém a árvore de tópicos de todo o broker, valores retidos e gráficos."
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
            "name": "O NetAssistant pode substituir o MQTT Explorer?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Pode, para envio/recebimento de mensagens, solução de problemas de assinatura, busca/exportação e depuração mista TCP/UDP; se você depende principalmente de uma árvore de tópicos de todo o broker com valores retidos, gráficos numéricos e limpeza de retidos em massa, o MQTT Explorer continua sendo a melhor escolha."
            }
          },
          {
            "@type": "Question",
            "name": "O NetAssistant tem uma visão de árvore de tópicos?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Sim. A barra lateral do MQTT tem uma visão Tópicos construída a partir dos tópicos vistos na sessão atual, com contagens de mensagens; clique em uma folha para filtrar por tópico exato ou em um ramo para filtrar por prefixo. Ela não varre os valores retidos de todo o broker como o MQTT Explorer."
            }
          },
          {
            "@type": "Question",
            "name": "Como excluo mensagens retidas?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Publique um payload vazio no mesmo tópico com retain habilitado, e o broker limpa a mensagem retida daquele tópico. O NetAssistant não tem um botão de exclusão em massa para a árvore de tópicos."
            }
          },
          {
            "@type": "Question",
            "name": "Ambos são gratuitos?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "O NetAssistant é open source sob Apache-2.0 e todos os recursos são gratuitos; o MQTT Explorer também é um cliente open source. Veja a página de cada projeto para a licença e a versão exatas."
            }
          },
          {
            "@type": "Question",
            "name": "Posso conectar a vários brokers ao mesmo tempo?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "O NetAssistant gerencia várias conexões com abas, então você pode abrir brokers ou contas diferentes ao mesmo tempo; o MQTT Explorer também oferece vários perfis de conexão, com detalhes conforme a versão oficial."
            }
          }
        ]
      }
---

# Alternativa ao MQTT Explorer: árvore de tópicos vs fluxo de mensagens

O MQTT Explorer desenha todos os tópicos de um broker como uma árvore com valores retidos, o que é ótimo para navegar por um namespace inteiro de cima para baixo; o NetAssistant mantém o fluxo de mensagens como visão principal e adiciona uma árvore de tópicos construída a partir da sessão atual, o que é ótimo para alternar entre os tópicos que você está realmente depurando. Ambos são clientes gratuitos e open source; a diferença não é "qual é mais forte", mas se você está **navegando pela estrutura de mensagens retidas de um broker** ou **reduzindo o tráfego ao vivo**.

## O que o MQTT Explorer faz bem

- **Árvore de tópicos hierárquica**: veja de relance quais dispositivos e subtópicos existem no broker
- **Gerenciamento de mensagens retidas**: visualize e exclua mensagens retidas para limpar "tópicos zumbis"
- **Valores e comparação**: plote tópicos numéricos como gráficos e veja como a mensagem atual difere da anterior
- **Navegação em Home Assistant / IoT**: usado com frequência na comunidade para inspecionar a estrutura de tópicos

Se a sua tarefa é "mapear tudo neste broker antes de mexer em qualquer tráfego", a árvore de todo o broker do MQTT Explorer continua mais direta.

## Como o NetAssistant difere

- **Árvore de tópicos da sessão + filtragem**: a visão Tópicos agrupa os tópicos vistos nesta sessão por hierarquia e quantidade de mensagens; clique em uma folha para um filtro de tópico exato, em um ramo para um filtro de prefixo e redefina com "Todos os tópicos"
- **Fluxo de mensagens + etiquetas de tópico**: cada mensagem carrega seu tópico, e clicar duas vezes copia o tópico bruto, útil para acompanhar filtros como `device/+/status`
- **Busca e exportação**: as mensagens podem ser buscadas e marcadas como favoritas e exportadas para TXT / JSON / CSV, então dados de campo podem voltar para análise
- **TCP/UDP e MQTT no mesmo app**: sem trocar de ferramenta ao depurar gateways, protocolos proprietários e MQTT juntos
- **Rust nativo, cerca de 20MB de memória**: mais leve em máquinas de campo Windows de baixa especificação, desktops remotos e sessões de longa duração
- **Controle de TLS mais fino**: raízes do sistema / AC personalizada / ignorar verificação, com certificado de cliente e chave privada para TLS mútuo
- **Básico do MQTT 5.0**: expiração de sessão, receive maximum e códigos de motivo de conexão/assinatura/publicação

Sua árvore de tópicos cobre apenas os tópicos vistos na sessão atual (sem valores retidos de todo o broker), e não tem gráficos numéricos nem exclusão em massa de retidos pela árvore.

## Tabela comparativa

| Dimensão | NetAssistant | MQTT Explorer |
| ---- | ---- | ---- |
| Visão principal | Fluxo de mensagens em ordem temporal + árvore de tópicos da sessão | Árvore de tópicos de todo o broker com valores retidos |
| Melhor para | Observar tópicos ao vivo, filtrar, solucionar problemas, exportar dados | Mapear a estrutura do broker, limpar mensagens retidas, gráficos numéricos |
| Escopo de protocolo | Cliente e servidor TCP/UDP + MQTT 3.1.1 / 5.0 | MQTT |
| Múltiplas conexões | Gerenciamento paralelo com abas | Vários perfis de conexão (conforme a documentação oficial) |
| TLS | Três modos de verificação + TLS mútuo | TLS suportado |
| Busca / exportação de mensagens | Sim, TXT / JSON / CSV | Principalmente navegação na interface |
| Stack e consumo | Rust nativo, cerca de 20MB de memória | Cliente gráfico desktop |
| Preço | Gratuito e open source (Apache-2.0) | Open source e gratuito |

## Quando continuar com o MQTT Explorer

- Assumir um broker desconhecido e precisar mapear sua estrutura de tópicos e valores retidos antes de qualquer tráfego ao vivo
- Limpar em massa mensagens retidas e remover tópicos abandonados
- Plotar tópicos numéricos como gráficos para acompanhar tendências
- A equipe já criou hábitos de inspeção em torno da árvore de tópicos

## Quando migrar para o NetAssistant

- Você já conhece o tópico e principalmente recebe mensagens, inspeciona campos e reproduz problemas
- Você precisa exportar mensagens para o backend ou para um relatório
- O ambiente de campo tem protocolos proprietários TCP/UDP e MQTT
- A máquina tem pouca memória, ou o cliente fica aberto por área de trabalho remota
- Você precisa de mTLS, AC personalizada ou códigos de motivo do MQTT 5.0 para depurar

## Migrando do MQTT Explorer

1. Crie uma conexão MQTT no NetAssistant e informe o mesmo broker, porta, ID do cliente e credenciais
2. Escolha o modo de verificação de TLS conforme a origem do certificado; se você usava MQTTS antes, mude a porta para 8883
3. Assine os mesmos curingas que você acompanhava no MQTT Explorer, como `home/#` ou `device/+/status`
4. Reproduza o problema na área de publicação, busque palavras-chave na visualização de mensagens e exporte JSON quando necessário
5. Use a visão Tópicos para reduzir o fluxo durante a depuração; volte ao MQTT Explorer quando precisar da estrutura de retidos de todo o broker. Ambos podem se conectar ao mesmo broker, mas os IDs do cliente precisam ser diferentes

## FAQ

### O NetAssistant pode substituir o MQTT Explorer?

Pode, para envio/recebimento de mensagens, solução de problemas de assinatura, busca/exportação e depuração mista TCP/UDP; se você depende principalmente de uma árvore de tópicos de todo o broker com valores retidos, gráficos numéricos e limpeza de retidos em massa, o MQTT Explorer continua sendo a melhor escolha.

### O NetAssistant tem uma visão de árvore de tópicos?

Sim. A barra lateral do MQTT tem uma visão Tópicos construída a partir dos tópicos vistos na sessão atual, com contagens de mensagens; clique em uma folha para filtrar por tópico exato ou em um ramo para filtrar por prefixo. Ela não varre os valores retidos de todo o broker como o MQTT Explorer.

### Como excluo mensagens retidas?

Publique um payload vazio no mesmo tópico com retain habilitado, e o broker limpa a mensagem retida daquele tópico. O NetAssistant não tem um botão de exclusão em massa para a árvore de tópicos.

### Ambos são gratuitos?

O NetAssistant é open source sob Apache-2.0 e todos os recursos são gratuitos; o MQTT Explorer também é um cliente open source. Veja a página de cada projeto para a licença e a versão exatas.

### Posso conectar a vários brokers ao mesmo tempo?

O NetAssistant gerencia várias conexões com abas, então você pode abrir brokers ou contas diferentes ao mesmo tempo; o MQTT Explorer também oferece vários perfis de conexão, com detalhes conforme a versão oficial.

## Páginas relacionadas

- Diferenças em relação ao MQTTX: [Comparativo da alternativa MQTTX](/pt-BR/comparison-mqttx)
- Recursos e parâmetros: [Cliente MQTT](/pt-BR/mqtt-client)
- Da conexão à primeira mensagem: [Tutorial de MQTT](/pt-BR/guide/mqtt)
- [Baixar o NetAssistant](/pt-BR/download)
