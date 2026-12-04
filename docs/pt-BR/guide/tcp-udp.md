---
title: "Tutorial de depuração TCP/UDP - Conectar, enviar e responder automaticamente"
description: "Tutorial passo a passo de depuração TCP/UDP: decodificadores, envio em texto e hexadecimal, tarefas periódicas, regras de resposta, busca de mensagens, IPv6 e descoberta de dispositivos UDP."
---

# Depuração TCP/UDP

> [Baixar o NetAssistant](/pt-BR/download) · [Ferramenta de depuração TCP](/pt-BR/tcp-debug-tool) · [Todos os recursos](/pt-BR/features)

## Decodificadores TCP

O TCP é um protocolo de fluxo de bytes e sofre com problemas de sticky/split packet. O NetAssistant oferece decodificadores bruto, linha, prefixo de comprimento e JSON na página de detalhes da conexão; escolha um conforme o formato do seu protocolo. Veja [Sticky packets TCP](/pt-BR/tcp-sticky-packet) para as regras de limite, os trade-offs e a solução de problemas.

![Captura de tela do decodificador TCP](../../../assets/screenshots/en/screenshot_tcp_decoder.png)

## Modos de mensagem

Escolha o modo de envio acima da caixa de entrada na parte inferior:

- **Modo texto**: digite mensagens de texto simples; ao inserir JSON, use os botões "Prettify" e "Minify" para formatar o payload enviado
- **Modo hexadecimal**: insira dados em formato hexadecimal, por exemplo `0A0B0C`, adequado para depuração de protocolos binários

A área de recebimento alterna globalmente entre os formatos de exibição Raw/Prettified/Minified: prettified mostra JSON indentado, minified remove os espaços em branco, e conteúdo que não é JSON é exibido como está.

### Conversão ASCII ↔ Hex

Alternar entre o modo texto e o modo hexadecimal converte o conteúdo de entrada como UTF-8, então não é necessário reescrevê-lo manualmente:

- **Texto → Hex**: cada caractere é codificado como dois dígitos hexadecimais maiúsculos por byte UTF-8, por exemplo `ok` → `6F 6B`
- **Hex → Texto**: os bytes são decodificados de volta em caracteres; bytes não imprimíveis são escapados como `\n` `\r` `\t` `\\` e `\xNN`, por exemplo `00 FF` → `\x00 \xFF`

Como resultado, `Hex → Text → Hex` faz round-trip byte a byte, então dados binários nunca se perdem na conversão; placeholders de variável `${...}` são preservados como estão.

Você também pode **clicar com o botão direito** dentro da entrada e escolher "Convert to Hex / Convert to Text": o texto selecionado (ou o conteúdo inteiro quando nada está selecionado) é convertido e o resultado é mostrado em uma janela somente leitura da qual você pode copiar — a entrada em si **não** é reescrita.

![Captura de tela da conversão ASCII para hexadecimal](../../../assets/screenshots/en/screenshot_text_hex_convert.png)

### Importando conteúdo de um arquivo

Clique no botão "Open File" da barra de ferramentas para ler um arquivo local na caixa de envio:

1. Escolha um arquivo (limite de 1 MiB; o tamanho é mostrado em forma legível baseada em 1024, como `256 KB`)
2. Escolha a codificação do arquivo: UTF-8 (decodificação estrita — bytes inválidos pedem que você escolha outra codificação), GBK ou ANSI (página de código do sistema)
3. Faça a prévia do resultado e clique em "OK" para preencher a caixa de envio

No modo hexadecimal, o arquivo é importado como **bytes brutos**, sem codificação envolvida; conteúdo acima de 4096 bytes volta para a edição de texto enquanto o payload permanece completo.

![Captura de tela da fonte de dados em arquivo](../../../assets/screenshots/en/screenshot_file_source.png)

## Envio periódico e tarefas de envio

**Envio periódico**: habilite o envio periódico na aba da conexão, defina o intervalo de envio (em milissegundos) e clique em `[Send]` para repetir o conteúdo atual da caixa de envio nesse intervalo; desmarque para parar. Adequado para testes de estabilidade de longa duração ou para simular heartbeats de dispositivos.

**Envio linha a linha**: após importar um arquivo ou colar várias linhas, escolha "Send Line by Line" como modo de envio para enviá-las uma por linha; você pode definir um intervalo por linha, repetição e um número máximo de rodadas. O painel de tarefas mostra o progresso em tempo real com pausar / retomar / parar / excluir.

**Tarefa agendada (heartbeat)**: cada conexão suporta uma tarefa agendada que repete uma única mensagem (com variáveis `${...}`) em intervalo fixo, podendo iniciar automaticamente com a conexão; o intervalo pode ser editado no painel de tarefas e se aplica imediatamente.

Um seletor "Suffix" na área de envio (None / LF / CRLF) se aplica a toda mensagem enviada, e também a tarefas de envio por linha e resposta automática.

## Resposta automática (regras de resposta)

1. Clique em `[Manage Rules]` na aba da conexão para criar ou editar regras
2. Cada regra é uma **condição** mais uma **ação**: as condições suportam aninhamento de "all of / any of / not" e predicados como contém bytes, exato fixo/mascarado, prefixo + faixa de comprimento, byte/inteiro em deslocamento, sufixo, regex, endereço de origem e validação de checksum; a ação é o conteúdo de resposta enviado em caso de correspondência e pode usar variáveis de frame recebido como `${rx.*}`
3. O interruptor "Auto Reply" da página da conexão é o portão mestre único dessa conexão, e as regras só se aplicam dentro da própria conexão (avaliadas de cima para baixo, a primeira que casa vence)
4. O editor oferece um "teste embutido": insira um frame de teste para ver imediatamente se ele casa, a primeira condição não satisfeita e a resposta renderizada

![Captura de tela das regras de resposta](../../../assets/screenshots/en/screenshot_reply_rule.png)

Adequado para simular respostas de servidor ou cliente e verificar a lógica de tratamento do par.

## Gerenciamento de mensagens

- **Copiar mensagem**: clique no botão de cópia em um item de mensagem para copiar seu conteúdo para a área de transferência (formatos texto e hexadecimal suportados)
- **Mensagens favoritas**: clique no botão de favorito para adicionar uma mensagem aos favoritos, adicione uma observação no popup e localize-a rapidamente pela busca por palavra-chave
- **Exportar histórico de mensagens**: clique no botão de exportação e escolha TXT / JSON / CSV para salvar localmente
- **Log em tempo real**: ative "Log Recording" e todas as mensagens são gravadas de forma assíncrona em um arquivo de log em tempo real (cada mensagem é descarregada em disco automaticamente). Por padrão, os logs são salvos em `Documents/NetAssistant/logs/`; clique no botão de lápis para personalizar o caminho, clique no nome do arquivo de log para abrir seu diretório, e o log é descarregado e fechado automaticamente ao desconectar

### Busca de mensagens

Pressione `Ctrl+F` ou clique no ícone de lupa da barra de ferramentas para abrir a sobreposição de busca (não modal, flutuando no canto superior direito da área de mensagens):

1. Digite uma palavra-chave para ver o contador de correspondências `i/n` em tempo real (`0/0` quando nada corresponde)
2. `Enter` ou `↓` pula para a próxima correspondência; `Shift+Enter` ou `↑` pula para a anterior, com retorno circular nas extremidades
3. A linha correspondente é destacada com um fundo cinza claro e rolada para a visualização
4. `Esc` ou `✕` fecha a sobreposição

A busca corresponde ao **conteúdo bruto** das mensagens (independentemente do formato de exibição Raw/Prettified/Minified) e cobre apenas as mensagens atualmente mantidas em memória (após a aplicação do filtro por cliente). Ao navegar, a rolagem automática é desligada para que o descarte não faça a posição mudar.

![Captura de tela da busca de mensagens](../../../assets/screenshots/en/screenshot_search.png)

### Limite de mensagens

O campo "Keep last" ao lado da rolagem automática na barra de ferramentas tem como padrão `10000`:

- Ao ultrapassar o limite, as mensagens mais antigas são descartadas para que a memória não cresça em execuções de carga prolongadas. Pressione Enter ou clique em outro lugar (blur) para aplicar o valor
- `0` significa ilimitado (a memória então continua crescendo com o volume de mensagens)
- Desligar a rolagem automática define o valor como `0` e a desabilita: nada é descartado e a lista fica totalmente congelada, o que torna confortável reler o histórico
- Religar a rolagem automática restaura o valor anterior, apara a lista até ele imediatamente e rola até o fim
- Observação: com o descarte desativado (`0` ou rolagem automática desligada), as mensagens continuam se acumulando, então a memória cresce de forma perceptível sob tráfego intenso ou prolongado. Para recuperá-la, clique em "Clear" na barra de ferramentas, ou reative a rolagem automática com um limite menor — o excesso é descartado imediatamente e o uso de memória cai

## Suporte a IPv6

Os endereços suportam IPv4 e IPv6 ao criar uma conexão — insira `::1` ou `fe80::xxxx` para depurar em um ambiente IPv6.

![Captura de tela do IPv6](../../../assets/screenshots/en/screenshot_ipv6.png)

## Vinculação de porta local

Por padrão, as conexões cliente deixam o sistema operacional escolher a interface local e uma porta efêmera. Quando o par usa lista de permissões por endereço/porta de origem (dispositivos industriais, regras de firewall etc.), especifique-os em Nova/Editar conexão → "More Settings":

- **Local Address**: o IP local a usar (por exemplo, `192.168.1.100`); deixe vazio para seleção automática. Apenas IP — nomes de host não são aceitos
- **Local Port**: a porta local a usar (por exemplo, `50000`); deixe vazio para atribuição automática

Após conectar, a linha "Local" no painel de informações à esquerda mostra o endpoint local efetivo (incluindo portas UDP atribuídas automaticamente). A família do endereço local deve corresponder à remota: remoto IPv4 ↔ local IPv4, o mesmo para IPv6.

Observação: com uma porta local fixa, reconexões TCP rápidas podem falhar brevemente com um erro claro enquanto a porta está em TIME_WAIT; uma porta local ocupada por outro processo também falha com uma mensagem de erro explícita.

## Cenários UDP

Para cliente/servidor UDP, broadcast e respostas de vários dispositivos em profundidade, veja a [ferramenta de depuração UDP](/pt-BR/udp-debug-tool).

### Adição manual de clientes

O UDP não tem conexão, então um servidor não consegue detectar seus clientes por natureza. No modo servidor UDP:

1. Clique no botão `[+ Add Client]`
2. Insira o IP e a porta do cliente de destino
3. Após adicionar, você pode enviar mensagens de forma proativa para esse endereço

![Captura de tela da adição manual de cliente UDP](../../../assets/screenshots/en/screenshot_udp_add_client.png)

### Descoberta de dispositivos (estação de trabalho / depuração de IoT)

Quando precisar descobrir dispositivos IoT/embarcados na rede local:

Para escolhas de endereço de broadcast, tratamento de respostas inesperadas e solução de problemas de respostas ausentes, veja [Descoberta de dispositivos via broadcast UDP](/pt-BR/udp-broadcast-device-discovery).

1. Envie um comando de descoberta para o endereço de broadcast (por exemplo, `192.168.1.255`)
2. As respostas de todos os dispositivos são exibidas normalmente (nunca filtradas por endereço de origem)
3. Respostas de dispositivos de endereços não alvo são marcadas com um **destaque vermelho claro** no endereço de origem, com um tooltip "Unexpected address reply" ao passar o mouse
4. Nenhuma resposta importante de dispositivo se perde, enquanto as respostas de broadcast ficam claramente distinguidas das respostas normais ao endereço de destino

![Captura de tela do broadcast UDP no modo escuro](../../../assets/screenshots/en/screenshot_udp_stress_dark.png)

## Múltiplas conexões e visão por cliente

- **Gerenciamento de múltiplas abas**: alterne entre conexões usando as abas; clique no `×` de uma aba para fechar a conexão; clique com o botão direito em uma conexão para excluir ou editar sua configuração salva
- **Visão de mensagens por cliente**: no modo servidor, o painel esquerdo mostra a lista de clientes conectados; clique em um endereço de cliente para ver apenas as mensagens dele, e clique novamente para desmarcar e mostrar todas as mensagens

## Modo hexadecimal e editor HEX

Para o modo hexadecimal, a conversão de texto e os checksums em profundidade, veja [envio em hexadecimal](/pt-BR/hex-send).

![Captura de tela do modo hexadecimal](../../../assets/screenshots/en/screenshot_hex.png)

## Atalhos de teclado

| Atalho | Ação |
| -------- | ------ |
| `Ctrl+Enter` | Enviar a mensagem da aba atual |
| `Ctrl+F` | Abrir a sobreposição de busca de mensagens (refoca se já estiver aberta; não a fecha) |
| `Ctrl+Tab` / `Ctrl+Shift+Tab` | Alternar para a próxima / anterior aba |
| `Ctrl+PageDown` / `Ctrl+PageUp` | Mudar para a próxima / anterior aba |
| `Ctrl+1` … `Ctrl+9` | Ir diretamente para a N-ésima aba |
| `Ctrl+W` | Fechar a aba atual |
| `Ctrl+N` | Nova conexão |
| `Ctrl+K` | Focar a entrada de mensagens |
| `Esc` | Fechar a sobreposição de busca ou a lista de favoritos |

Use `Cmd` em vez de `Ctrl` no macOS. Os atalhos funcionam independentemente do foco atual: estão disponíveis com o foco em uma entrada, no editor HEX ou em espaço vazio. Uma exceção: dentro de um editor de código (entrada de mensagens, resposta automática, payload de carga), `Ctrl+F` abre o painel de busca do próprio editor em vez da sobreposição de busca de mensagens.
