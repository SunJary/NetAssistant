---
title: "Recursos - Depuração TCP/UDP e teste de carga"
description: "Recursos do NetAssistant: cliente e servidor TCP/UDP, MQTT 3.1.1 / 5.0, IPv4/IPv6, quatro decodificadores TCP, caixa de ferramentas integrada e teste de carga TCP/UDP no Windows, Linux e macOS."
---

# Recursos

O NetAssistant é uma ferramenta de depuração de rede **multiplataforma** moderna e de alto desempenho, escrita em Rust, pensada para desenvolvedores e disponível para Windows, Linux e macOS, com builds nativos para x64 e ARM64.

Por plataforma: [Ferramenta de depuração de rede para Windows](/pt-BR/windows-network-debug-tool) · [Ferramenta de depuração de rede para Mac](/pt-BR/mac-network-debug-tool) · [Ferramenta de depuração de rede para Linux](/pt-BR/linux-network-debug-tool).

## Recursos principais

- **Suporte a múltiplos protocolos**: suporte completo aos modos cliente e servidor TCP/UDP, além de um cliente MQTT 3.1.1 / 5.0; veja a [ferramenta de depuração TCP](/pt-BR/tcp-debug-tool), a [ferramenta de depuração UDP](/pt-BR/udp-debug-tool) e a [ferramenta de depuração de socket](/pt-BR/socket-debug-tool)
- **Caixa de ferramentas integrada**: abra pelo ícone de chave inglesa à direita da barra de abas; alterne entre os grupos Conversão / Checksum / Hash / Tempo / JSON / Codificação / Aleatório, com resultados instantâneos enquanto você digita e botão de cópia em cada linha
- **Pilha dupla IPv4/IPv6**: suporta IPv4 e IPv6, adaptando-se a qualquer ambiente de rede
- **Múltiplos decodificadores TCP**: decodificadores de dados brutos, delimitado por linha, prefixo de comprimento e JSON para diferentes formatos de protocolo, resolvendo de forma eficaz os problemas de sticky packet do TCP
- **Formatação JSON**: a caixa de envio oferece botões "Prettify/Minify" no modo texto para formatar o payload enviado; a área de recebimento alterna globalmente entre os formatos de exibição Raw/Prettified/Minified, mostrando conteúdo que não é JSON como está
- **Log de mensagens estilo chat**: exibição intuitiva das trocas de pacotes, facilitando a depuração e a análise
- **Configuração persistente**: as configurações de conexão são salvas automaticamente e restauradas na próxima inicialização
- **Nomes e cópias de conexões**: os diálogos de criar/editar aceitam um nome opcional; a lista de conexões mostra `name @ host:port [PROTOCOL]` e o título da aba mostra o nome, com reticências e tooltip com o nome completo; o menu de contexto oferece "Rename Connection" (limpe para mostrar apenas o endereço) e "Duplicate Connection" (preenche uma nova conexão com a configuração de origem e salva, com um novo Client ID para MQTT, para que dois clientes nunca se desconectem mutuamente do mesmo broker)
- **Lista de conexões pesquisável**: uma caixa de busca acima da lista filtra por nome, endereço ou porta, chips de protocolo mostram "Tudo" e a contagem de cada protocolo, e quando nada corresponde aparece "Nenhuma conexão correspondente"
- **Fonte de dados em arquivo**: leia um arquivo local para a caixa de envio como payload, com seleção de codificação UTF-8 / GBK / ANSI e prévia do conteúdo, tamanho de arquivo legível e limite de 1 MiB
- **Conversão ASCII ↔ Hex**: alternar entre os modos texto e hexadecimal converte o conteúdo como UTF-8; "Convert to Hex / Convert to Text" no menu de contexto mostra o resultado em uma janela da qual você pode copiar; bytes não imprimíveis são escapados como `\xNN`, a conversão de ida e volta é byte a byte e [envio em hexadecimal](/pt-BR/hex-send) cobre o fluxo de trabalho

Para as causas, as quatro soluções de framing e os passos de depuração, veja [Sticky packets TCP](/pt-BR/tcp-sticky-packet).

![Captura de tela do decodificador TCP](../../assets/screenshots/en/screenshot_tcp_decoder.png)

![Captura de tela do envio e recebimento hexadecimal](../../assets/screenshots/en/screenshot_hex.png)

## Gerenciamento de mensagens

- **Copiar mensagem**: copie rapidamente uma mensagem para a área de transferência, em texto ou hexadecimal
- **Texto de mensagem selecionável**: arraste para selecionar, dê um clique duplo em uma palavra ou triplo em uma linha e copie com `Ctrl/Cmd+C`; o menu de contexto copia a seleção ou a mensagem inteira e executa a conversão texto ⇄ Hex ou seis algoritmos de checksum sobre ela, com o destaque acompanhando o mouse em tempo real
- **Clique duplo para copiar a origem**: dê um clique duplo no endereço de origem de uma mensagem para copiar `ip:port`; em conexões MQTT, dê um clique duplo na pílula do tópico para copiar o tópico bruto
- **Mensagens favoritas**: adicione mensagens importantes aos favoritos com observações opcionais e localize-as rapidamente pela busca por palavra-chave
- **Log em tempo real**: uma vez habilitado manualmente, todas as mensagens enviadas e recebidas são gravadas de forma assíncrona em um arquivo de log em tempo real (descarregado em disco a cada mensagem), com caminho de salvamento personalizável; o log é descarregado e fechado automaticamente ao desconectar
- **Exportação manual a qualquer momento**: exporte o histórico de mensagens atual para arquivos TXT/JSON/CSV a qualquer momento para arquivamento, compartilhamento e análise
- **Exibição inteligente de respostas de broadcast UDP**: otimizada para cenários de descoberta de dispositivos em estações de trabalho / IoT — envie um comando para um endereço de broadcast e receba respostas de todos os dispositivos; respostas de endereços inesperados são destacadas em vermelho para que nenhuma resposta importante se perca; veja [Descoberta de dispositivos via broadcast UDP](/pt-BR/udp-broadcast-device-discovery)
- **Edição da configuração de conexão**: as configurações de conexão salvas podem ser editadas diretamente, sem precisar excluir e recriar
- **Busca de mensagens**: `Ctrl+F` ou a lupa da barra de ferramentas abre uma sobreposição de busca não modal com contador de correspondências `i/n` em tempo real; navegue circularmente com `Enter` / `Shift+Enter` ou os botões de cima/baixo, com a linha correspondente destacada e rolada para a visualização, e o texto encontrado destacado dentro de cada bolha (até 200 resultados por mensagem)
- **Limite de mensagens**: configure a opção "Keep last N" mensagens (padrão 10000, `0` = ilimitado); ao ultrapassar, as mensagens mais antigas são descartadas para limitar o uso de memória. Ela está vinculada à rolagem automática, então nada é descartado enquanto a rolagem automática estiver desligada

![Captura de tela da busca de mensagens](../../assets/screenshots/en/screenshot_search.png)

## Pipeline de exibição de mensagens e gráficos

- **Pipeline por conexão**: cada conexão de recebimento pode transformar o quadro bruto em texto legível — decodificar Base64, descriptografar SM4/AES, analisar JSON, extrair campos ou verificar somas de verificação; os bytes na rede e a visão Hex não mudam, apenas a mensagem exibida
- **Linguagem de pipeline**: etapas por linha com valor principal implícito, variáveis `let`, argumentos nomeados e pipes `|>`; 114 funções integradas para codecs (Base64 / Hex / URL / GBK), cifras (SM4 / AES / DES3 / ChaCha20 / RC4 em ECB / CBC / CTR / CFB / OFB / GCM), hashes (SM3 / SHA / MD5 / HMAC / CRC16 / CRC32), zlib, JSON, horário e regex
- **Editor com prévia**: dois painéis, lista de funções pesquisável com filtros por tag e documentação embutida, aba de chaves e prévia do valor e do tipo de cada etapa para a mensagem selecionada; antes de salvar, a validação indica funções desconhecidas, parâmetros errados e chaves não cadastradas com a etapa e a coluna
- **Gerenciamento de chaves**: chaves nomeadas `secret.nome` ficam no cofre do sistema (Gerenciador de Credenciais do Windows / Keychain do macOS), com aviso ao usar um arquivo local; nunca aparecem no texto do pipeline e as prévias são mascaradas
- **Modos de exibição e selos de falha**: alterne entre o quadro bruto e o resultado do pipeline; cada mensagem mostra um selo de sucesso ou falha que indica a etapa e o motivo
- **Gráficos**: escolha x e y com expressões do pipeline e desenhe os valores derivados como série temporal na janela de gráficos — não é preciso escrever nada à mão: campos, modelos e teste rápido substituem a digitação (os campos vêm da última mensagem recebida), e o menu de contexto de uma bolha de mensagem define um de seus campos como eixo Y

- **Dock do gráfico**: o gráfico fica não só na janela, mas também sob a lista de mensagens — 240px por padrão, arraste a borda superior para redimensionar, duplo clique para voltar e recolha para uma linha de 36px que mantém o título, o sparkline, as estatísticas de tráfego e o selo de falha; o eixo x mostra os últimos 50 (padrão), 100, 500 ou 2000 pontos

![Captura de tela do editor de pipeline](../../assets/screenshots/en/screenshot_pipeline_editor.png)

![Captura de tela do menu de visualização de dados](../../assets/screenshots/en/screenshot_view_menu.png)

![Captura de tela da janela do gráfico](../../assets/screenshots/en/screenshot_chart_dialog.png)

Comece pelo [livro de receitas](/pt-BR/pipeline-cookbook), pela [referência da linguagem](/pt-BR/pipeline-language) ou pelo [guia do editor](/pt-BR/guide/pipeline).

## Testes automatizados

- **Regras de resposta**: um motor de regras por conexão que casa frames recebidos por condições em nível de byte (contém bytes, exato fixo/mascarado, prefixo + faixa de comprimento, byte/inteiro em deslocamento, sufixo, regex, endereço de origem com CIDR, campos JSON, validação de checksum e mais, aninhados arbitrariamente com all/any/not) e responde automaticamente; condições de campo JSON aceitam caminhos como `data.items[0].temp` com `== / != / > / >= / < / <= / contains / exists`; as respostas suportam variáveis de frame recebido e dinâmicas e podem definir sua própria codificação; as regras têm escopo por conexão, com ativar/desativar, arrastar para reordenar, contagem de disparos e teste embutido; as regras podem ser importadas/exportadas como um arquivo de bundle (mesclar ou substituir) e copiadas para outras conexões em um clique
- **Variáveis de mensagem**: a caixa de envio, as tarefas agendadas e as regras de resposta compartilham variáveis gerais como `${seq}`, tempo, `${uuid}` e `${random:min:max}`, além de variáveis de frame recebido `${rx.*}`, acesso a campos JSON `${rx.json:path}`, checksums gerados no envio e `${= expression }`
- **Tarefas de envio e tarefas agendadas**: envie arquivos importados ou linhas coladas uma por linha (com intervalo, repetição e limite de rodadas); cada conexão pode adicionar uma tarefa agendada para enviar um heartbeat em intervalo fixo — ambas mostram o progresso no painel de tarefas com pausar/retomar/parar
- **Envio periódico**: repita o conteúdo atual da caixa de envio em um intervalo definido para testes de estabilidade de longa duração ou simulação de heartbeat de dispositivos
- **Teste de carga**: motor integrado de teste de carga TCP/UDP de alta concorrência; veja [Teste de carga TCP/UDP](/pt-BR/tcp-stress-test) e o [Guia de teste de carga](/pt-BR/guide/stress)

![Captura de tela do teste de carga](../../assets/screenshots/en/screenshot_stress.png)

## Depuração MQTT

- **Cliente MQTT**: escolha MQTT 5.0 (padrão para novas conexões) ou 3.1.1 como versão do protocolo, integrado ao sistema de conexões do cliente — escolha MQTT ao criar uma conexão e preencha o endereço e a porta do broker (padrão 1883), o Client ID, usuário/senha opcionais e o KeepAlive; "More Settings" contém Clean Session e configurações de última vontade (tópico / payload / QoS / retain); o transporte oferece `mqtt://` (1883), `mqtts://` (8883), `ws://` (8083) e `wss://` (8084), e ws/wss adicionam um campo de caminho do WebSocket (padrão `/mqtt`); as conexões salvas existentes continuam compatíveis, sem migração
- **MQTT over TLS**: escolher `mqtts://` ou `wss://` criptografa a conexão tanto em 3.1.1 quanto em 5.0; a verificação do certificado tem três modos: raízes do sistema (padrão), AC personalizada (caminho de arquivo PEM, com seletor de arquivo) e verificação ignorada (inseguro, apenas para testes com certificado autoassinado; o tráfego continua criptografado); um certificado de cliente e chave privada opcionais (PEM, fornecidos em par) habilitam o TLS mútuo; o ALPN é opcional, separado por vírgulas e omitido quando vazio; falhas de handshake reportam uma causa legível e uma correção sugerida
- **MQTT 5.0**: as propriedades de conexão incluem expiração de sessão (segundos, omitida quando vazia, 0 expira ao desconectar) e receive maximum (1-65535, omitido quando vazio); Clean Start reutiliza a opção Clean Session e é forçado quando o Client ID está vazio; CONNACK rejeitado, SUBACK com falha e DISCONNECT iniciado pelo broker mostram o código de motivo e a string de motivo do broker
- **Gerenciamento de assinaturas**: adicione / edite / cancele assinaturas em tempo de execução sem reconectar; as assinaturas têm escopo por conexão e apenas as entradas habilitadas são restauradas após uma reconexão automática; cada assinatura tem seu próprio interruptor, que só acende depois que o broker confirma (SUBACK) e é desativado automaticamente com um motivo em caso de falha ou timeout de 10 segundos (o MQTT 5 distingue "não autorizado"), com o estado desligado persistido; a lista preenche o painel lateral e rola dentro dele, mostra o tópico completo ao passar o mouse e copia o tópico com clique duplo
- **Árvore de tópicos e filtragem**: o painel lateral do MQTT tem uma visão "Topics" que agrupa os tópicos vistos na sessão atual pela hierarquia `/` e mostra as contagens de mensagens; com 20 tópicos ou menos a árvore abre inteira, caso contrário apenas os nós raiz se expandem; clicar em uma folha filtra o fluxo de mensagens para aquele tópico exato e clicar em um ramo filtra por prefixo (equivalente a `path/#`), clicar novamente ou escolher "All topics" limpa o filtro, e o filtro é limpo automaticamente quando o tópico selecionado sai do limite de mensagens
- **Publicação**: defina tópico, QoS (0/1/2) e retain na área de envio enquanto o payload continua usando os modos texto / hexadecimal; o menu suspenso à direita do campo de tópico reutiliza tópicos recentes dessa conexão (com QoS e retain), persistidos por conexão com até 20 entradas; falhas de publicação (QoS 1/2 rejeitado pelo broker no MQTT 5, ou um erro de envio local) geram uma notificação no canto superior direito com o tópico de destino e o código de motivo, deduplicada para uma a cada 3 segundos, enquanto o log continua registrando cada entrada; passe o mouse sobre uma pílula de QoS para ver seu significado (at most once / at least once / exactly once)
- **Exibição de mensagens**: cada mensagem carrega uma pílula de tópico (retain é marcado), e um clique duplo na pílula copia o tópico bruto; o log, a busca, a exportação, a formatação JSON e as regras de resposta existentes continuam funcionando como antes
- **Resposta automática**: as respostas são publicadas de volta no tópico em que a mensagem chegou; o envio periódico também usa o tópico de publicação atual
- **Restrições de protocolo**: decodificadores e o seletor de sufixo ficam ocultos para MQTT, e teste de carga, tarefas de envio por linha e tarefas agendadas não são oferecidos; o MQTT over WebSocket é suportado via ws:// e wss://, mas um cliente independente para o protocolo WebSocket não, e recursos avançados de 5.0 (propriedades do usuário, Will Delay, identificadores de assinatura, assinaturas compartilhadas etc.) não são fornecidos

Para os parâmetros completos de conexão, o gerenciamento de assinaturas e os limites de recursos, veja o [Cliente MQTT](/pt-BR/mqtt-client).

## Caixa de ferramentas integrada

Clique no ícone de chave inglesa à direita da barra de abas para abrir a caixa de ferramentas. É uma aba permanente que não pode ser fechada; os grupos alternam à esquerda, cada um mantém sua própria entrada e os resultados aparecem enquanto você digita:

- **Conversão**: blocos separados de texto → Hex e Hex → texto
- **Checksum**: digite bytes hexadecimais e obtenha XOR / Sum8 / LRC / CRC16-Modbus / CRC16-CCITT-FALSE / CRC32 instantaneamente; veja [Depuração Modbus TCP](/pt-BR/modbus-tcp) para o caso de uso do CRC16
- **Hash**: resumos MD5 / SHA-1 / SHA-224 / SHA-256 / SHA-384 / SHA-512; hashes de senha bcrypt / Argon2id / PBKDF2-SHA256 (salt aleatório); resumos de arquivo (selecione vários algoritmos, leitura única) e comparação de hash (cole um hash para detectar o algoritmo pelo comprimento e marcar uma correspondência)
- **Tempo**: timestamp → data (local / UTC, detectando segundos e milissegundos automaticamente), data → timestamp (segundos / milissegundos, com dia da semana e tempo relativo), suporte a ISO 8601 e "Fill now"
- **JSON**: beautify / minify com fallback para JSON5 (chaves sem aspas, aspas simples, vírgulas finais, comentários) quando a análise estrita de JSON falha
- **Codificação**: codificação / decodificação Base64 e codificação / decodificação de URL
- **Aleatório**: UUID v4 (com ou sem hífens), strings hexadecimais de qualquer comprimento (maiúsculas opcionais), dígitos decimais, senhas com charset personalizado (escolha dígitos / minúsculas / maiúsculas / símbolos, exclua caracteres ambíguos, presets Random password / Letters + digits), além de pares de chaves SM2 e chave + IV SM4; gere de 1 a 100 valores, copie linhas individualmente ou todas de uma vez, e os resultados ficam fixos até você clicar em Generate

![Captura de tela da caixa de ferramentas: hash de arquivo com vários algoritmos e comparação](../../assets/screenshots/en/screenshot_toolbox.png)

## Interface moderna

- **Modo escuro**: acompanha automaticamente o tema do sistema para uma experiência confortável à noite
- **Gerenciamento de múltiplas abas**: gerencie várias conexões ao mesmo tempo, com facilidade para alternar e comparar
- **Visão de mensagens por cliente**: no modo servidor, veja as mensagens de um cliente específico
- **Adição manual de clientes para UDP**: no modo servidor UDP, adicione endereços de cliente manualmente para enviar dados de forma proativa a um endereço específico
- **Barra de informações recolhível**: o painel de informações recolhe para uma barra de ícones de 28px e mantém o selo do protocolo, o ponto de status de três estados, os botões de log e resposta automática, edição, lista de clientes e assinaturas; o tooltip explica o estado, o modo recolhido é lembrado e os erros aparecem numa sobreposição em vez de se perderem
- **Painel de informações organizado**: propriedades, tráfego e recursos ficam em linhas rotuladas, enviado / recebido / total aparecem em números grandes, uma conexão ativa mostra tempo conectado e reconexões, e os três últimos erros permanecem visíveis
- **Atalhos de teclado**: `Ctrl+Enter` para enviar, `Ctrl+Tab` / `Ctrl+1..9` / `Ctrl+W` para gerenciar abas, `Ctrl+F` para buscar mensagens, `Ctrl+N` para uma nova conexão e `Ctrl+K` para focar a entrada de mensagens — todos funcionam independentemente do foco atual

## Destaques técnicos

### ⚡ Desempenho excepcional

- **Feito em Rust**: abstrações de custo zero, segurança de memória, sem garbage collection
- **Runtime assíncrono Tokio**: loop de eventos de alto desempenho baseado em epoll/kqueue, suportando conexões simultâneas na casa dos milhões

### 🎨 Interface moderna

- **Framework GPUI**: renderização e renderização de texto aceleradas por GPU, experiência suave a 60fps
- **Tema adaptativo**: acompanha automaticamente o modo claro/escuro do sistema
- **Design responsivo**: layout adaptativo que se ajusta a diferentes tamanhos de tela

### 🔧 Arquitetura

- **Motor de carga independente**: camada puramente lógica com zero dependência do GPUI, fácil de reutilizar e testar; limitação de taxa por token bucket para controle preciso da taxa de envio
- **Lógica central e interface desacopladas**: os manipuladores de mensagens são independentes da camada de interface; a camada de protocolo de rede e a camada de interface são claramente separadas

## Benchmarks

Durante o desenvolvimento, o NetAssistant foi testado contra si mesmo usando o motor de carga integrado, o que ajudou a descobrir e otimizar vários gargalos de desempenho (atualizações de mensagens em lote, gravações de log em lote etc.):

| Métrica | Resultado |
| ------ | ------ |
| Tempo de inicialização | < 100ms |
| Consumo de memória | < 20MB |
| Responsividade da interface | Renderização a 60fps |

## Casos de uso

- **Verificação de comunicação em desenvolvimento**: desenvolvedores de backend simulam o envio de dados por hardware antes de integrá-lo; testam a lógica de comunicação e os formatos de dados entre cliente e servidor para verificar a correção e a robustez do servidor
- **Teste de dispositivos de hardware**: engenheiros de hardware testam sensores, controladores e outros dispositivos; desenvolvedores embarcados verificam a implementação da pilha de protocolos de rede e a eficiência de transmissão de sistemas com recursos limitados
- **Teste de carga de desempenho de serviços**: avalie a vazão de concorrência, a distribuição de latência e a estabilidade do seu próprio servidor, e localize gargalos de desempenho rapidamente

## Páginas relacionadas

- [Baixar o NetAssistant](/pt-BR/download)
- [Guia de introdução](/pt-BR/guide/)
- [FAQ](/pt-BR/faq)
- [Changelog](/pt-BR/changelog)
