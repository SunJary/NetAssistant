---
title: Cliente MQTT - Ferramenta leve de depuração MQTT
description: "Cliente MQTT 3.1.1 / 5.0 leve com TLS, assinaturas, QoS 0/1/2, retain, última vontade e resposta automática em um app Rust de ~20MB."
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
            "description": "Um cliente MQTT 3.1.1 / 5.0 leve com TLS, integrado a uma ferramenta de depuração de rede, com assinaturas, QoS 0/1/2, retain, última vontade e resposta automática.",
            "url": "https://netassistant.trydo.top/pt-BR/mqtt-client",
            "downloadUrl": "https://github.com/SunJary/NetAssistant/releases",
            "license": "https://www.apache.org/licenses/LICENSE-2.0",
            "offers": { "@type": "Offer", "price": "0", "priceCurrency": "USD" }
          },
          {
            "@type": "FAQPage",
            "mainEntity": [
              {
                "@type": "Question",
                "name": "O NetAssistant oferece suporte a MQTT 5.0?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Sim. A versão do protocolo pode ser alternada entre 3.1.1 e 5.0, e o 5.0 cobre expiração de sessão, receive maximum, códigos de motivo e outros fundamentos; recursos avançados como propriedades do usuário e identificadores de assinatura não são oferecidos."
                }
              },
              {
                "@type": "Question",
                "name": "Ele oferece suporte a TLS ou WebSocket?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Ambos são suportados. O TLS funciona para mqtts:// (8883) e wss:// (8084); o MQTT over WebSocket funciona por ws:// (8083) e wss:// (8084) com um caminho configurável (padrão /mqtt). Escolha raízes do sistema, uma AC personalizada ou verificação ignorada, com certificado de cliente e chave privada opcionais para TLS mútuo; vale para 3.1.1 e 5.0."
                }
              },
              {
                "@type": "Question",
                "name": "Ele pode substituir o MQTTX?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Cobre assinatura, publicação e depuração leve básicas. Para scripts, gráficos de valores ou recursos mais completos de 5.0, o MQTTX é melhor."
                }
              },
              {
                "@type": "Question",
                "name": "Ele oferece suporte a QoS 2 e retain?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Sim. A publicação aceita QoS 0/1/2 e retain; as assinaturas são gerenciadas em tempo de execução com uma chave independente por entrada, e apenas as habilitadas são restauradas após reconectar."
                }
              },
              {
                "@type": "Question",
                "name": "É gratuito?",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "Sim. O NetAssistant é open source sob Apache-2.0 e todos os recursos estão disponíveis."
                }
              }
            ]
          }
        ]
      }
---

# Cliente MQTT: assinar, publicar e depurar com leveza

Se você só precisa conectar a um broker de vez em quando para verificar se um dispositivo está publicando, se o tópico está certo ou se o QoS está funcionando, instalar um cliente Electron é exagero. O NetAssistant inclui um **cliente MQTT** (MQTT 3.1.1 / 5.0) no mesmo app das ferramentas TCP/UDP, feito em Rust e usando cerca de 20MB de memória.

**Posicionamento**: uma alternativa leve e orientada a cenários a clientes dedicados como o MQTTX — suficiente para o dia a dia de assinatura, publicação e TLS, e mais prática em ambientes com pouca memória, em máquinas de campo Windows ou quando o MQTT precisa ser depurado junto com TCP/UDP. Não tem a pretensão de substituir todos os recursos do MQTTX: scripts e gráficos de valores não são suportados, e o MQTT 5.0 cobre apenas o básico, então o MQTTX continua sendo a melhor escolha nesses casos.

> [Baixar o NetAssistant](/pt-BR/download) · [Comparativo detalhado com o MQTTX](/pt-BR/comparison-mqttx) · [Todos os recursos](/pt-BR/)

## Para quem é

- **Desenvolvedores de IoT e embarcados**: verificar o envio de dados do dispositivo, os comandos da plataforma e o design dos tópicos
- **Desenvolvedores de backend**: conectar rapidamente a um broker e confirmar o caminho de assinatura
- **Quem quer menos apps**: manter a depuração TCP/UDP e MQTT em uma só ferramenta
- **Ambientes com pouca memória**: evitar um cliente de centenas de MB para checagens ocasionais de MQTT

**Não é ideal para**: recursos completos de 5.0, como propriedades do usuário, scripts, gerenciamento de conexões em larga escala ou um cliente independente para o protocolo WebSocket. Nesses casos, use MQTTX, EMQX ou outro cliente dedicado.

## Recursos principais

### Configurações de conexão

Crie uma conexão MQTT com endereço e porta do broker (padrão 1883), ID do cliente, usuário/senha e keep-alive; a versão do protocolo pode ser 5.0 (padrão) ou 3.1.1. O Transporte oferece quatro opções: `mqtt://` (padrão 1883), `mqtts://` (8883), `ws://` (8083) e `wss://` (8084); ao escolher ws ou wss aparece o campo Caminho WebSocket, com padrão `/mqtt`, por exemplo `ws://broker.emqx.io:8083/mqtt`. As conexões salvas continuam compatíveis e não precisam de migração. Configurações adicionais cobrem sessão limpa e mensagens de última vontade (tópico / payload / QoS / retain).

| Campo | Observações |
| --- | --- |
| Nome da conexão | Opcional; a lista de conexões e o título da aba mostram o nome |
| Endereço / Porta | Host e porta do broker (padrão 1883) |
| Versão do protocolo | MQTT 5.0 (padrão) ou 3.1.1 |
| Transporte | `mqtt://` 1883 · `mqtts://` 8883 · `ws://` 8083 · `wss://` 8084; ws/wss adiciona um campo de caminho do WebSocket (padrão `/mqtt`) |
| ID do cliente | Deixe vazio no 5.0 para forçar Clean Start |
| Usuário / Senha | Credenciais opcionais do broker |
| KeepAlive | Intervalo de heartbeat em segundos |
| Mais configurações | Sessão limpa e última vontade (tópico / payload / QoS / retain); no 5.0 também expiração de sessão e receive maximum |

O nome da conexão é opcional: quando definido, a lista e o título da aba mostram o nome (o endereço continua aparecendo no painel de informações e como `name @ host:port [PROTOCOL]` na lista), e um nome vazio volta a exibir o endereço. Clique com o botão direito em uma conexão para "Renomear conexão" ou "Duplicar conexão"; duplicar preenche a nova conexão com a configuração de origem e gera um ID do cliente novo para MQTT, para que dois clientes nunca derrubem um ao outro no mesmo broker.

### MQTT over TLS

Com `mqtts://` ou `wss://` a conexão é criptografada, tanto em 3.1.1 quanto em 5.0. A verificação do certificado tem três modos:

- **Raízes do sistema** (padrão): verifica com o armazenamento de confiança do sistema operacional
- **AC personalizada**: caminho de um arquivo PEM, preenchido pelo seletor de arquivos, para brokers que usam uma AC privada
- **Verificação ignorada**: sem checagem de certificado, apenas para testes com certificado autoassinado; o tráfego continua criptografado

O TLS mútuo aceita opcionalmente um certificado de cliente e uma chave privada (PEM, PKCS#8 / PKCS#1 / SEC1), que devem ser informados em par; o ALPN é opcional, separado por vírgulas e omitido quando vazio. Apenas os caminhos dos arquivos de certificado são salvos, nunca o conteúdo PEM. Falhas de handshake, como certificado expirado, nome de host incompatível ou cadeia não confiável, mostram uma causa legível e uma correção sugerida.

### MQTT 5.0 (opcional)

Use **Versão do protocolo** para alternar entre **5.0** (padrão para novas conexões) e **3.1.1**. Com 5.0 selecionado, as Configurações adicionais expõem duas propriedades de conexão:

- **Expiração de sessão (segundos)**: deixe vazio para omitir; 0 expira a sessão ao desconectar, e um valor positivo a mantém até esse prazo.
- **Receive Maximum**: 1-65535, deixe vazio para omitir; limita quantas publicações QoS 1/2 podem estar em andamento.

No 5.0, um CONNACK recusado, um SUBACK com falha e um DISCONNECT iniciado pelo broker mostram o código de motivo e a string de motivo do broker; o Clean Start reutiliza a chave de sessão limpa e é forçado quando o ID do cliente está vazio. Propriedades do usuário, Will Delay, identificadores de assinatura, assinaturas compartilhadas e outros recursos avançados não são oferecidos; QoS, retain e última vontade se comportam como no 3.1.1.

### Gerenciamento de assinaturas

Adicione, edite ou remova assinaturas em tempo de execução sem reconectar. As assinaturas são isoladas por conexão e apenas as entradas habilitadas são restauradas após uma reconexão automática. Cada assinatura tem sua própria chave: ela só acende depois que o broker confirma (SUBACK), e uma falha ou um timeout de 10 segundos desabilita a entrada com um motivo (o MQTT 5 distingue "não autorizado", enquanto o 3.1.1 só informa uma recusa); o estado desligado é persistido e sobrevive a reinícios e reconexões. Enquanto estiver offline, uma conexão com sessão limpa pode desligar uma entrada diretamente, ao passo que uma sessão persistente (sessão limpa desligada no 3.1.1, ou Clean Start desligado com expiração de sessão positiva no 5.0) ainda mantém a assinatura no broker e pede que você se conecte antes de cancelar. A lista ocupa a barra lateral e rola quando necessário; passe o mouse para ver o tópico completo e clique duas vezes para copiá-lo.

### Publicação

Defina tópico, QoS (0/1/2) e retain; o payload aceita modo texto e hexadecimal. O menu suspenso de tópicos reutiliza os tópicos recentes da conexão atual, incluindo QoS e retain, com até 20 entradas por conexão.

Falhas de publicação geram uma notificação no canto superior direito que informa o tópico de destino e o motivo: uma publicação QoS 1/2 recusada pelo broker mostra o código de motivo (o MQTT 5 distingue casos como "não autorizado", enquanto o PUBACK do 3.1.1 não traz código de motivo e só pode relatar erros locais de envio), e o QoS 0 não tem confirmação do broker, então apenas falhas locais de entrega são relatadas. Quando tarefas de envio ou o envio periódico publicam no mesmo tópico em alta frequência, notificações idênticas aparecem uma vez a cada 3 segundos, enquanto o log de mensagens registra cada entrada. Passe o mouse sobre o selo de QoS para ver seu significado (no máximo uma vez / pelo menos uma vez / exatamente uma vez).

![Interface do cliente MQTT](../../assets/screenshots/en/screenshot_mqtt_client.png)

### Árvore de tópicos e filtragem

O painel lateral do MQTT alterna entre **Assinaturas** e **Tópicos**, com uma contagem ao lado de cada um. A visão Tópicos agrupa os tópicos vistos no log de mensagens da sessão atual pela hierarquia de `/` e mostra quantas mensagens cada nó contém. Com 20 tópicos ou menos, a árvore abre completa; acima disso, apenas os nós raiz expandem, e a seta alterna um nível por vez.

Clique em uma folha para filtrar o fluxo de mensagens por aquele tópico exato, ou em um ramo para filtrar tudo sob aquele prefixo (a barra de filtro mostra `path/#`). Clique no mesmo nó novamente, ou em **Todos os tópicos**, para limpar o filtro. Se o tópico selecionado sair do limite de mensagens, o filtro é redefinido automaticamente. A árvore reflete o que a sessão atual recebeu e publicou, não uma varredura completa dos tópicos retidos do broker.

### Visualização e gerenciamento de mensagens

Cada mensagem mostra uma etiqueta de tópico, com um marcador para mensagens retidas. Clique duas vezes em uma etiqueta de tópico para copiar o tópico bruto. Os resultados da busca são destacados dentro de cada balão, além do destaque da linha atual. O log de mensagens, a busca, a exportação, a formatação JSON e as regras de resposta existentes funcionam no modo MQTT.

### Resposta automática e envio periódico

A resposta automática publica a resposta de volta no tópico que recebeu a mensagem. O envio periódico também usa o tópico de publicação atual, o que é útil para heartbeats ou comandos de plataforma simulados.

## Início rápido

1. Crie uma conexão e escolha **MQTT**
2. Informe endereço do broker, porta, ID do cliente e credenciais
3. Após conectar, adicione uma assinatura como `device/+/status`
4. Preencha tópico, QoS, retain e payload e publique
5. Inspecione as mensagens recebidas; use busca ou exportação ao depurar

## NetAssistant vs MQTTX

| Dimensão | NetAssistant | MQTTX |
| ---- | ---- | ---- |
| Stack | Rust + GPUI nativo | Electron + Vue |
| Memória | Cerca de 20MB | Centenas de MB |
| Versão MQTT | MQTT 3.1.1 / 5.0 (básico) | MQTT 3.1.1 / 5.0 (mais completo) |
| TLS / WebSocket | TLS sim (três modos de verificação, TLS mútuo); MQTT over WebSocket sim (ws:// / wss://, caminho padrão /mqtt) | Ambos sim |
| Scripts | Não | Sim |
| Gerenciamento de conexões | Multiconexão básico | Mais avançado |
| Integração com depuração TCP/UDP | Mesmo app | App separado |
| Preço | Gratuito e open source | Gratuito |

Conclusão: **escolha o NetAssistant para depuração MQTT básica e o MQTTX para scripts ou recursos mais completos de 5.0**. Veja o [comparativo com o MQTTX](/pt-BR/comparison-mqttx) para detalhes.

## FAQ

### O NetAssistant oferece suporte a MQTT 5.0?

Sim. A versão do protocolo pode ser alternada entre 3.1.1 e 5.0, e o 5.0 cobre expiração de sessão, receive maximum, códigos de motivo e outros fundamentos; recursos avançados como propriedades do usuário e identificadores de assinatura não são oferecidos.

### Ele oferece suporte a TLS ou WebSocket?

Ambos são suportados. O TLS funciona para mqtts:// (8883) e wss:// (8084); o MQTT over WebSocket funciona por ws:// (8083) e wss:// (8084) com um caminho configurável (padrão /mqtt). Escolha raízes do sistema, uma AC personalizada ou verificação ignorada, com certificado de cliente e chave privada opcionais para TLS mútuo; vale para 3.1.1 e 5.0.

### Ele pode substituir o MQTTX?

Cobre assinatura, publicação e depuração leve básicas. Para scripts, gráficos de valores ou recursos mais completos de 5.0, o MQTTX é melhor.

### Ele oferece suporte a QoS 2 e retain?

Sim. A publicação aceita QoS 0/1/2 e retain; as assinaturas são gerenciadas em tempo de execução com uma chave independente por entrada, e apenas as habilitadas são restauradas após reconectar.

### É gratuito?

Sim. O NetAssistant é open source sob Apache-2.0 e todos os recursos estão disponíveis.

## Páginas relacionadas

- [Tutorial de MQTT: conectar, assinar e publicar](/pt-BR/guide/mqtt)
- [Solução de problemas de MQTT](/pt-BR/mqtt-troubleshooting)
- [Configuração de TLS do MQTT](/pt-BR/mqtt-tls)
- [Cliente MQTT 5.0](/pt-BR/mqtt-5)
- [Cenários de teste de MQTT](/pt-BR/mqtt-testing)
- [Comparativo com o MQTTX](/pt-BR/comparison-mqttx)
- [Comparativo com o MQTT Explorer](/pt-BR/compare/mqtt-explorer)
- [Comparativo com o MQTT.fx](/pt-BR/compare/mqtt-fx)
- [FAQ de MQTT](/pt-BR/mqtt-faq)
- Instalação por plataforma: [Windows](/pt-BR/download), [macOS](/pt-BR/download), [Linux](/pt-BR/download)
- [Teste de carga TCP/UDP](/pt-BR/)
- [Todos os recursos](/pt-BR/)
- [Baixar o NetAssistant](/pt-BR/download)
