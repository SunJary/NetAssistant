---
title: Solução de problemas de MQTT - Erros de conexão, assinatura e TLS
description: "Diagnostique problemas de MQTT por sintoma: conexão recusada, falha de autenticação, nenhuma mensagem após assinar, erros de handshake TLS, texto corrompido, mensagens QoS 1 duplicadas e problemas de reconexão, com códigos de motivo e correções."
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
            "name": "Qual é o motivo mais comum de uma conexão MQTT ser recusada?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Host ou porta errados, tipo de conexão ou porta incompatíveis, ID do cliente duplicado, credenciais inválidas e permissões de ACL ausentes são as causas usuais. Códigos de retorno CONNACK do 3.1.1 e códigos de motivo do 5.0 ajudam a distinguir esses casos."
            }
          },
          {
            "@type": "Question",
            "name": "Por que não recebo mensagens após assinar?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Confirme se a chave está ligada e se o tópico corresponde ao filtro, depois confira retain, QoS, ACL e configurações de sessão. Confira com mosquitto_sub."
            }
          },
          {
            "@type": "Question",
            "name": "Como corrijo erros de certificado do MQTT TLS?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Use uma AC personalizada para cadeias não confiáveis, um nome de host do SAN do certificado para incompatibilidades, renove certificados expirados e adicione um certificado de cliente mais a chave para TLS mútuo."
            }
          },
          {
            "@type": "Question",
            "name": "Onde vejo os códigos de motivo do MQTT 5.0?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "Conexões recusadas, assinaturas com falha e desconexões do broker os mostram no estado da conexão ou na notificação do canto superior direito; o 3.1.1 fornece apenas códigos de retorno CONNACK."
            }
          },
          {
            "@type": "Question",
            "name": "Por que o QoS 1 entrega mensagens duplicadas?",
            "acceptedAnswer": {
              "@type": "Answer",
              "text": "O QoS 1 é pelo menos uma vez, então retransmissões ou reconexões podem duplicar. Elimine duplicatas na aplicação; o QoS 2 oferece entrega exatamente uma vez."
            }
          }
        ]
      }
---

# Solução de problemas de MQTT: conexões, mensagens ausentes e erros de TLS

A maioria das falhas de MQTT se encaixa em poucos grupos: a rede está inacessível, as credenciais ou permissões estão erradas, o tópico não corresponde ou as configurações de TLS divergem. Percorra os sintomas abaixo — cada seção lista a causa e a ação. Se você não sabe por onde começar, execute as três verificações primeiro.

## Três verificações rápidas

1. **A porta está acessível?** No Windows, execute `Test-NetConnection broker.example.com -Port 1883`; no macOS ou Linux, execute `nc -vz broker.example.com 1883`. Timeouts normalmente indicam problemas de rede, VPN, firewall ou grupo de segurança na nuvem.
2. **Host, porta e tipo de conexão correspondem?** 1883 é mqtt://, 8883 é mqtts://, 8083 é ws:// e 8084 é wss://. Usar mqtt:// ou ws:// em 8883/8084, ou mqtts:// ou wss:// em 1883/8083, faz o handshake falhar. Para `ws://` e `wss://`, verifique também se o Caminho WebSocket corresponde ao do broker (padrão `/mqtt`). Um cliente independente para o protocolo WebSocket continua não sendo oferecido.
3. **O ID do cliente e as credenciais estão corretos?** IDs do cliente devem ser exclusivos por broker; reutilizar um derruba a conexão anterior. Credenciais inválidas ou negação de ACL aparecem no código de retorno do CONNACK.

> Se apenas a sua máquina não conecta, verifique primeiro redes corporativas, proxies, VPNs e listas de IP permitidos na nuvem.

## Conexão recusada ou que nunca conecta

| Sintoma / código | Causa provável | Ação |
| ---- | ---- | ---- |
| Connection refused | Broker não está em execução, porta errada, firewall | Verifique o processo do broker e a porta em escuta; teste 127.0.0.1 ou um endereço interno |
| Timeout | Rede, VPN, grupo de segurança, lista de IP permitidos | Execute a verificação de porta acima e depois revise as regras de acesso na nuvem |
| 3.1.1 código 1 / 5.0 `0x84` | O broker não oferece suporte à versão de protocolo selecionada | Mude de 5.0 para 3.1.1 ou atualize o broker |
| 3.1.1 código 2 / 5.0 `0x85` | ID do cliente vazio, muito longo, inválido ou duplicado | Use um ID do cliente exclusivo; duplicar uma conexão deve gerar um novo |
| 3.1.1 código 3 / 5.0 `0x88` | Broker indisponível, sobrecarregado ou em manutenção | Verifique os logs e recursos do broker e tente novamente mais tarde |
| 3.1.1 código 4 / 5.0 `0x86` | Usuário ou senha inválidos | Confira as credenciais, incluindo espaços e caracteres especiais |
| 3.1.1 código 5 / 5.0 `0x87` | Não autorizado; a ACL bloqueia este usuário | Adicione a ACL ou a política de permissão necessária no broker ou na plataforma na nuvem |
| 5.0 `0x89` / `0x8A` / `0x9F` | Servidor ocupado, cliente banido, taxa de conexão excedida | Reduza a frequência de reconexão e peça ao administrador do broker para desbanir o cliente |

Os códigos de motivo do 5.0 aparecem no estado da conexão ou na notificação. O 3.1.1 é menos específico, então verifique os logs do broker. Evite loops rápidos de reconexão; alguns brokers banem clientes que excedem a taxa de conexão.

## Falhas de handshake TLS

| Mensagem | Causa | Ação |
| ---- | ---- | ---- |
| certificate verify failed / unknown CA | Cadeia não confiável, comum com AC privada | Escolha **AC personalizada** e aponte para o arquivo PEM da AC |
| hostname mismatch | O host conectado não está no SAN do certificado | Conecte com um nome do certificado ou reemita-o para esse endereço |
| certificate expired | Certificado expirado | Renove o certificado do broker; ignore a verificação temporariamente para testes locais |
| Broker requires a client certificate | O TLS mútuo está habilitado | Informe um certificado de cliente e uma chave privada (PEM) em par |
| handshake failure / no response | Tipo de conexão e porta não correspondem, Caminho WebSocket errado ou exigências de ALPN | Use mqtts:// (8883) ou wss:// (8084) para TLS, e mqtt:// (1883) ou ws:// (8083) para texto simples; ajuste o Caminho WebSocket; preencha o ALPN se o broker exigir |

**Ignorar verificação** ignora apenas as checagens de identidade; o tráfego continua criptografado. Destina-se a certificados de desenvolvimento autoassinados, não à produção.

## Falhas de assinatura

Depois que você liga a chave de uma assinatura, o NetAssistant aguarda a confirmação do broker (SUBACK). Uma falha ou um timeout de 10 segundos desliga a entrada com um motivo:

- **5.0 `0x87` não autorizado**: a ACL não permite este tópico; verifique a política de permissão do broker ou da nuvem
- **5.0 `0x8F` filtro de tópico inválido**: a sintaxe do curinga está errada; `#` deve ser o último e `+` deve ocupar um nível inteiro
- **5.0 `0x97` cota excedida**: assinaturas demais; remova entradas não utilizadas
- **3.1.1 recusado**: normalmente só um resultado de falha; verifique os logs do broker para a decisão de ACL
- **Nenhuma resposta por 10 segundos**: broker travado, rede caiu ou a conexão se perdeu; verifique o estado da conexão primeiro

Assinaturas compartilhadas (`$share/...`) e identificadores de assinatura do 5.0 não são suportados, então esses tópicos falham na assinatura. Tópicos de sistema que começam com `$` precisam ser assinados explicitamente; `#` não os abrange.

## Assinou, mas nenhuma mensagem chega

Verifique nesta ordem:

1. **A chave da assinatura está ligada?** O estado desligado é persistido e sobrevive a reinícios e reconexões.
2. **O tópico corresponde mesmo?** `sensor/1/temp` corresponde a `sensor/+/temp`, mas não a `sensor/temp`; use `sensor/#` para vários níveis.
3. **A mensagem foi publicada antes de você assinar?** Mensagens comuns não são reproduzidas; apenas uma publicação com retain é entregue a novos assinantes.
4. **O retain é o que você espera?** Sem retain o broker não mantém nada; publicar um payload vazio limpa uma mensagem retida.
5. **QoS e sessões**: o QoS 0 pode se perder em oscilações de rede; mensagens offline exigem uma sessão persistente (sessão limpa desligada no 3.1.1, ou Clean Start desligado com expiração de sessão positiva no 5.0).
6. **A ACL permite apenas assinar?** Alguns brokers restringem publicação e assinatura separadamente, então uma publicação recusada significa que nada chega aos assinantes.
7. **Regras do lado do broker**: bridge, reescrita de tópicos e transformações de modelo da plataforma na nuvem podem alterar o tópico.

Confira com outro cliente ou com `mosquitto_sub -h <broker> -t 'test/#' -v` enquanto publica pelo NetAssistant. Se a CLI receber, o problema está nas configurações locais de assinatura; se não, investigue o broker, o publicador ou a ACL.

## Falhas de publicação

No MQTT 5, uma publicação QoS 1/2 recusada pelo broker informa um código de motivo:

- `0x87` não autorizado: a ACL de publicação bloqueia este tópico
- `0x90` tópico inválido: vazio, com curingas ou muito longo
- `0x97` cota excedida: limite de mensagens em andamento ou de fila atingido
- `0x99` formato de payload inválido: o broker declarou um formato de payload e o conteúdo não corresponde
- `0x9A` / `0x9B`: o broker não oferece suporte a retain ou àquele QoS

O PUBACK do 3.1.1 não traz código de motivo, então apenas falhas locais de envio são relatadas; verifique os logs do broker. O QoS 0 não tem confirmação alguma, então apenas falhas locais de entrega são relatadas. Ao publicar com frequência no mesmo tópico, notificações idênticas aparecem uma vez a cada 3 segundos, mas o log de mensagens registra cada entrada — use o log na depuração.

## Texto não ASCII corrompido

Os payloads MQTT são fluxos de bytes. O modo texto do NetAssistant decodifica como UTF-8, então textos enviados em GBK ou outra codificação aparecem corrompidos:

- Mude a visualização de recebimento para hexadecimal e decodifique os bytes com a codificação do emissor
- Padronize o emissor em UTF-8 e verifique a codificação da serialização JSON
- Os tópicos devem ser UTF-8 segundo o protocolo; um tópico corrompido significa que o publicador já está errado

## Mensagens QoS 1 duplicadas

O QoS 1 é pelo menos uma vez: retransmissão ou reconexão podem entregar uma mensagem duas vezes, o que o protocolo permite. Elimine duplicatas na aplicação por ID de mensagem, timestamp mais chave de negócio ou uma tabela de idempotência. Use QoS 2 quando duplicatas forem inaceitáveis, com custo maior.

## Assinaturas desaparecem ou parecem erradas após reconectar

- Apenas assinaturas que estavam ligadas são restauradas; entradas desabilitadas manualmente continuam desligadas
- Com uma sessão persistente, o broker ainda mantém a assinatura, então um cancelamento offline pede que você se conecte primeiro
- Sessão limpa / Clean Start definido como verdadeiro limpa a sessão e as mensagens offline
- Duplicar uma conexão gera um novo ID do cliente, então o estado da sessão anterior não é transferido

## Mensagem de última vontade não recebida

A vontade é publicada pelo broker apenas em uma desconexão anormal, como queda de rede ou timeout de keep-alive. Clicar em desconectar é uma desconexão limpa e não a dispara. Verifique também a permissão de publicação para o tópico da vontade e se algum filtro de assinatura o abrange. O Will Delay do MQTT 5.0 não é suportado.

## Ainda travado

Reúna o seguinte antes de pedir ajuda:

- Host, porta, versão do protocolo e tipo de conexão do broker (mqtt://, mqtts://, ws:// ou wss://)
- A mensagem de erro completa ou o código de motivo (uma captura de tela serve)
- ID do cliente, usuário (nunca a senha), tópico de assinatura e tópico de publicação
- QoS e retain usados na publicação
- Logs do broker e uma conferência com `mosquitto_sub` ou outro cliente

Abra uma issue em [GitHub Issues](https://github.com/SunJary/NetAssistant/issues) e oculte senhas, chaves privadas e endereços internos.

## FAQ

### Qual é o motivo mais comum de uma conexão MQTT ser recusada?

Host ou porta errados, tipo de conexão ou porta incompatíveis, ID do cliente duplicado, credenciais inválidas e permissões de ACL ausentes são as causas usuais. Códigos de retorno CONNACK do 3.1.1 e códigos de motivo do 5.0 ajudam a distinguir esses casos.

### Por que não recebo mensagens após assinar?

Confirme se a chave está ligada e se o tópico corresponde ao filtro, depois confira retain, QoS, ACL e configurações de sessão. Confira com `mosquitto_sub`.

### Como corrijo erros de certificado do MQTT TLS?

Use uma AC personalizada para cadeias não confiáveis, um nome de host do SAN do certificado para incompatibilidades, renove certificados expirados e adicione um certificado de cliente mais a chave para TLS mútuo.

### Onde vejo os códigos de motivo do MQTT 5.0?

Conexões recusadas, assinaturas com falha e desconexões do broker os mostram no estado da conexão ou na notificação do canto superior direito; o 3.1.1 fornece apenas códigos de retorno CONNACK.

### Por que o QoS 1 entrega mensagens duplicadas?

O QoS 1 é pelo menos uma vez, então retransmissões ou reconexões podem duplicar. Elimine duplicatas na aplicação; o QoS 2 oferece entrega exatamente uma vez.

## Páginas relacionadas

- Comece do início: [Tutorial de MQTT](/pt-BR/guide/mqtt)
- Recursos e configurações: [Cliente MQTT](/pt-BR/mqtt-client)
- Diferenças em relação ao MQTTX: [Comparativo da alternativa MQTTX](/pt-BR/comparison-mqttx)
- Verifique o comportamento de QoS, retain e última vontade: [Cenários de teste de MQTT](/pt-BR/mqtt-testing)
- [Baixar o NetAssistant](/pt-BR/download)
