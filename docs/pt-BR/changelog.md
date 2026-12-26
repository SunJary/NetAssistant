---
title: "Changelog"
description: "Changelog do NetAssistant: decodificadores TCP, descoberta de dispositivos via broadcast UDP, teste de carga, interface multilíngue e editor hexadecimal no Windows, Linux e macOS."
---

# Changelog

Todas as notas de versão oficiais são publicadas na página [GitHub Releases](https://github.com/sunjary/netassistant/releases).

## v1.6.2 <Badge type="tip" text="2026-12-26" />

Correções e melhorias:

- Corrigido o caso em que a barra de rolagem da lista de mensagens cobria os balões de mensagens enviadas alinhados à direita; a lista agora reserva uma margem própria para a barra de rolagem e o espaçamento à direita fica equilibrado

## v1.6.1 <Badge type="tip" text="2026-12-25" />

Correções e melhorias:

- Corrigido o caso em que os popups de seleção de campos e de variáveis dentro dos diálogos ficavam cobertos pela camada do diálogo e ignoravam cliques; agora eles aparecem acima do diálogo

## v1.6.0 <Badge type="tip" text="2026-12-21" />

- **Pipeline de exibição de mensagens**: cada conexão de recebimento pode executar um pequeno pipeline que transforma o quadro bruto em texto legível
  - Etapas por linha com valor principal implícito, variáveis `let`, argumentos nomeados e pipes `|>`; o pipeline afeta apenas a exibição — os bytes na rede e a visão Hex não mudam
  - 114 funções integradas: codecs Base64 / Hex / URL / GBK / UTF-8; SM4 / AES / DES3 / ChaCha20 / RC4 em ECB / CBC / CTR / CFB / OFB / GCM com PKCS#7, zeros e sem preenchimento; SM3 / SHA-1 / SHA-256 / SHA-512 / MD5 / HMAC / CRC16 / CRC32; compressão e descompressão zlib; leitura, escrita e mesclagem de caminhos JSON; análise e formatação de horário; captura por regex; condições e verificação de tipos
  - A validação antes de salvar indica funções desconhecidas, nomes ou números de argumentos errados, variáveis não definidas e chaves não cadastradas com a etapa e a coluna; o editor mostra o valor e o tipo de cada etapa antes de salvar
- **Editor de pipeline**: editor de dois painéis com lista de funções pesquisável (filtros por tag, inserção com duplo clique, documentação embutida), aba de chaves, prévia passo a passo para a mensagem selecionada e janela de ajuda da linguagem
- **Gerenciamento de chaves**: chaves nomeadas referenciadas como `secret.nome`
  - As chaves são salvas como texto puro e nunca entram no pipeline; usa-se o Gerenciador de Credenciais do Windows e o Keychain do macOS quando disponíveis, senão um arquivo local com aviso de que não está criptografado
  - As prévias mostram `***` e um pipeline não pode devolver uma chave como resultado
- **Modos de exibição e status**: a lista alterna entre o quadro bruto e o resultado do pipeline; cada mensagem traz um selo de sucesso ou falha, e a falha indica a etapa e o motivo
- **Gráficos**: transforme valores do pipeline em uma série temporal ao vivo
  - **Janela de gráfico**: escolha x e y com expressões do pipeline e teste-as na última mensagem recebida antes de salvar; um erro é apontado por eixo e coluna, não por etapa do pipeline
  - **Seleção de campos e modelos**: os campos da última mensagem recebida são listados (folhas JSON até três níveis, no máximo 20 por eixo) e inseridos como `float(json_parse["a"]["b"])` com um clique; quatro modelos e o teste ao vivo dispensam digitar os dois eixos
  - **Gráfico a partir da mensagem**: o menu de contexto do balão define qualquer campo da mensagem como eixo y
  - **Dock do gráfico**: fica fixo abaixo da lista de mensagens (240px por padrão), redimensiona arrastando a borda superior, volta ao padrão com duplo clique e recolhe para uma linha de 36px que mantém o sparkline, as estatísticas de tráfego e o selo de falha; o eixo x mostra os últimos 50 (padrão), 100, 500 ou 2000 pontos
- **Barra lateral de conexões**: reconstruída em torno de uma lista pesquisável e de uma barra de informações recolhível
  - **Busca**: filtra conexões por nome, endereço ou porta, com chips de protocolo (Tudo mais cada protocolo com sua contagem) e um estado explícito de "nenhuma conexão correspondente"
  - **Barra recolhida**: o painel de informações recolhe para uma barra de ícones de 28px que mantém o selo do protocolo, o ponto de status de três estados, os botões de log e resposta automática, edição, lista de clientes e assinaturas; ao passar o mouse o ícone explica o estado, e o modo recolhido é lembrado
  - **Painel de informações**: propriedades, tráfego e recursos ficam em linhas rotuladas; enviado / recebido / total aparecem em números grandes, uma conexão ativa também mostra tempo conectado e reconexões, e os três últimos erros permanecem visíveis
- **Link do changelog**: o aviso de nova versão abre as notas da versão no idioma atual da interface antes de instalar
- **Cobertura completa em sete idiomas**: erros de validação e execução do pipeline, erros de bind e envio/recepção da rede, rótulos de exportação TXT/CSV, resumo e cabeçalhos do CSV do relatório de estresse, e resumos das regras de resposta e textos de status inline agora seguem o idioma da interface
  - Ao trocar o idioma da interface, o placeholder da busca de conexões da barra lateral também é atualizado, sem manter o idioma anterior
  - Em interfaces que não são em chinês, a janela de ajuda do pipeline usa a documentação em inglês, e as descrições e a busca do painel de funções aceitam inglês
- **Documentação**: [referência da linguagem](/pt-BR/pipeline-language) e um [livro de receitas](/pt-BR/pipeline-cookbook) com 8 receitas e uma introdução de cinco minutos, tudo protegido por testes
  - Também são incluídas as versões em inglês da [referência da linguagem](/pipeline-language) e do [livro de receitas](/pipeline-cookbook); a ajuda integrada usa essas versões fora do chinês

Correções e melhorias:

- O botão do changelog no diálogo de atualização não desaparece mais durante um download manual
- Corrigido o corte do botão de filtro de tópicos MQTT e dos chips de visualização do pipeline em janelas estreitas ou com nomes longos: o cabeçalho quebra em várias linhas, os chips são truncados com reticências e mostram o nome completo ao passar o mouse
- A renderização foi atualizada para gpui-kit 1.1 e o backend gpui-fast foi restaurado, corrigindo quedas de quadros no Windows

## v1.5.2 <Badge type="tip" text="2026-12-05" />

- **MQTT sobre WebSocket e seletor de esquema**: as conexões MQTT agora podem usar WebSocket, escolhido em um novo seletor de esquema no diálogo de conexão
  - **Quatro esquemas**: `mqtt://` (1883), `mqtts://` (8883), `ws://` (8083) e `wss://` (8084); ao escolher, a porta padrão é preenchida
  - **Caminho WebSocket**: `ws://` e `wss://` mostram um campo de caminho (padrão `/mqtt`); a `/` inicial é adicionada quando falta e as query strings são preservadas
  - **TLS inalterado**: `wss://` reutiliza os mesmos modos raízes do sistema / CA personalizada / ignorar verificação e a autenticação mútua de `mqtts://`
  - As conexões salvas continuam em TCP e não exigem migração
- **Árvore de tópicos e filtros MQTT**: o painel lateral alterna entre Assinaturas e Tópicos, com contagem em cada um
  - Os tópicos vistos na sessão atual são agrupados pela hierarquia `/`, com o número de mensagens em cada nó
  - Com 20 tópicos ou menos a árvore abre completa; acima disso só os nós raiz expandem e a seta abre um nível por vez
  - Clique em uma folha para filtrar por aquele tópico exato, ou em um ramo para filtrar pelo prefixo (`path/#`); clicar de novo ou em Todos os tópicos remove o filtro, que é limpo automaticamente quando o tópico selecionado sai do limite de mensagens
  - A árvore reflete o que a sessão atual recebeu e publicou, não uma varredura completa de tópicos retidos do broker
- **Ocorrências destacadas nas bolhas**: além do destaque da linha atual, o texto correspondente é destacado dentro de cada mensagem, até 200 ocorrências por mensagem
- **Atualizações automáticas no aplicativo**
  - Na inicialização o manifesto de atualização é consultado (builds de desenvolvimento pulam) e o pacote é baixado em segundo plano com progresso
  - Os downloads são verificados pelo SHA-256 do manifesto e só aceitos de URLs https em github.com, objects.githubusercontent.com, release-assets.githubusercontent.com e codeload.github.com
  - A atualização é instalada ao sair, ou imediatamente por Reiniciar e atualizar
  - Cobre Windows x64, macOS universal e Linux x86_64 AppImage; outras plataformas recorrem ao download manual
  - Um recibo gravado antes da instalação informa na próxima inicialização «Atualizado para vX» ou «A última atualização não foi concluída»
- **Sete idiomas de interface**: 日本語, Deutsch, Русский, Português (Brasil) e Español se juntam a chinês e inglês; a escolha no menu de idioma é persistida

## v1.5.1 <Badge type="tip" text="2026-11-23" />

- **Geração de dados aleatórios**: a caixa de ferramentas ganha um grupo Aleatório para UUIDs, strings aleatórias e chaves de criptografia nacional chinesa
  - **UUID / strings**: UUID v4 no formato padrão de 36 caracteres ou em um formato de 32 caracteres sem hífens; strings hexadecimais (maiúsculas opcionais) e dígitos decimais de 1 a 1024 caracteres; um charset personalizado escolhido por caixas de seleção (dígitos / minúsculas / maiúsculas / símbolos) com exclusão de caracteres ambíguos e presets Random password / Letters + digits
  - **Chaves SM2 / SM4**: o SM2 produz uma chave privada (64 caracteres hexadecimais) e uma chave pública não comprimida SEC1 (130 caracteres hexadecimais, iniciando com 04); o SM4 produz uma chave e IV de 16 bytes (32 caracteres hexadecimais cada)
  - **Em lote e cópia**: gere de 1 a 100 valores de uma vez e depois copie linhas individualmente ou todas de uma vez; os resultados ficam congelados e só se atualizam quando você clica em Generate, enquanto alterar qualquer parâmetro limpa o resultado anterior
  - Tudo usa o CSPRNG do sistema operacional com amostragem por rejeição para evitar viés de módulo; a geração é totalmente offline e nunca grava em disco
- **Nomes de conexão, renomear e duplicar**: os diálogos de criar/editar aceitam um nome opcional; a lista de conexões e o título da aba mostram o nome (a lista renderiza `name @ host:port [PROTOCOL]` com reticências e um tooltip com o nome completo); o menu de contexto acrescenta "Rename Connection" (limpe para mostrar apenas o endereço) e "Duplicate Connection" (preenche uma nova conexão com a configuração de origem, com um novo Client ID para MQTT, para que dois clientes nunca se desconectem mutuamente do mesmo broker); o painel de informações agora mostra o nome de usuário
- **Interruptor por assinatura no MQTT**: cada assinatura pode ser alternada individualmente; ela só acende depois que o broker confirma (SUBACK), e uma falha ou um timeout de 10 segundos desativa essa entrada com o tópico na mensagem; o estado desligado é persistido e apenas as entradas habilitadas são restauradas após reconectar; para uma sessão persistente, um cancelamento de assinatura offline solicita que você se conecte primeiro
- **Avisos de falha de publicação MQTT**: quando uma publicação QoS 1/2 é rejeitada pelo broker no MQTT 5, ou um envio local falha em qualquer versão de protocolo, uma notificação no canto superior direito informa o tópico de destino e o código de motivo (o MQTT 5 distingue casos como "não autorizado"); notificações idênticas são mostradas uma vez a cada 3 segundos, enquanto o log de mensagens continua registrando cada entrada
- **Novas conexões usam MQTT 5.0 por padrão**: a versão do protocolo agora é 5.0 por padrão para novas conexões, enquanto as configurações existentes mantêm a versão salva
- Passar o mouse sobre uma pílula de QoS mostra sua semântica (at most once / at least once / exactly once), e as linhas da lista de conexões mostram o rótulo completo ao passar o mouse

Correções e melhorias:

- As gravações de configuração agora são atômicas (arquivo temporário + `sync_all` + `rename`) e a geometria da janela foi movida para um arquivo próprio, de modo que um crash não pode mais deixar uma configuração parcialmente gravada nem permitir que duas cópias em memória se sobrescrevam
- As notificações de falha de assinatura e de publicação agora incluem o tópico e são deduplicadas, para que tarefas de envio ou rejeições de ACL não inundem mais a área de notificações

## v1.5.0 <Badge type="tip" text="2026-11-15" />

- **MQTT over TLS**: as conexões MQTT agora podem usar TLS (disponível tanto para 3.1.1 quanto para 5.0), configurado na seção MQTT do diálogo de nova / editar conexão
  - **Três modos de verificação**: raízes do sistema (padrão), AC personalizada (caminho de arquivo PEM, com seletor de arquivo) ou verificação ignorada (inseguro, apenas para depuração com certificado autoassinado - o tráfego continua criptografado)
  - **TLS mútuo**: certificado de cliente e chave privada opcionais (PEM, PKCS#8 / PKCS#1 / SEC1), fornecidos em par
  - **ALPN**: opcional e separado por vírgulas, omitido quando vazio; a maioria dos brokers não precisa dele, apenas gateways ou balanceadores de carga específicos
  - **Falhas de handshake legíveis**: certificados expirados, incompatibilidade de hostname e cadeias não confiáveis reportam a causa concreta e uma correção sugerida em vez de um código de erro bruto
  - Apenas caminhos de arquivo de certificado são armazenados, nunca o conteúdo PEM, então as configurações continuam seguras para exportar ou compartilhar; o TLS se aplica a 3.1.1 e 5.0
- **MQTT 5.0**: um novo cliente MQTT 5.0 (baseado no rumqttc v5) ao lado do cliente 3.1.1, selecionável por conexão
  - **Versão do protocolo**: um novo seletor oferece 3.1.1 ou 5.0; as configurações existentes permanecem em 3.1.1 com comportamento inalterado
  - **Propriedades de conexão 5.0**: Session Expiry (segundos; deixe vazio para omitir, 0 expira ao desconectar) e Receive Maximum (1-65535; deixe vazio para omitir)
  - **Clean Start**: segue a opção Clean Session e é forçado quando o Client ID está vazio, para que os brokers não rejeitem um ID vazio com sessão persistente
  - **Códigos de motivo legíveis**: recusas CONNACK, falhas SUBACK e DISCONNECTs iniciados pelo broker mostram o código de motivo mais a string de motivo do broker
  - Gerenciamento de assinaturas, publicação (QoS / retain), última vontade, log de mensagens, resposta automática e restauração de assinaturas após reconexão se comportam como em 3.1.1

Correções e melhorias:

- O caminho de recebimento do MQTT pula uma cópia de frame completo, reduzindo o custo de CPU e memória para payloads grandes
- O instalador agora exige Windows 10 versão 1709 (Build 16299) ou superior e mostra uma mensagem clara em sistemas não suportados, como Windows Server 2016, em vez de instalar um app que não inicia

## v1.4.2 <Badge type="tip" text="2026-11-10" />

- **Importação / exportação de regras de resposta**: exporte as regras de resposta de uma conexão como um arquivo de bundle, ou importe um bundle para a conexão atual; a importação suporta mesclar ou substituir, facilitando mover regras entre máquinas
- **Copiar regras de resposta para outra conexão**: copie as regras da conexão atual para outras conexões em um clique, em vez de recriá-las uma a uma; útil quando várias conexões compartilham a mesma lógica de resposta

## v1.4.1 <Badge type="tip" text="2026-10-31" />

- **Barra de rolagem alcança a mensagem mais recente**: corrigido um problema em que arrastar a barra de rolagem até o fim ainda parava no meio do histórico quando as alturas das bolhas excediam a altura de linha estimada (JSON multilinha, payloads longos), deixando as mensagens mais recentes inacessíveis — a alça agora ancora a mensagem mais recente na parte inferior da trilha sem alterar a opção de rolagem automática
- **Lista de assinaturas MQTT**: a visão geral de assinaturas agora preenche a altura restante do painel lateral (como a lista "client connections" do servidor) e rola dentro da caixa em vez de aumentar o painel; passar o mouse abre um cartão acima da linha com o tópico completo (tópicos longos são elididos inline e a dica não é mais cortada pelo contêiner de rolagem), e o clique duplo copia o tópico
- **Bolhas de mensagem mais largas**: as bolhas agora ocupam até 75% da área de mensagens em vez de uma largura fixa, então payloads longos e JSON multilinha quebram menos linhas
- **Feedback de cópia**: clicar duas vezes em um endereço de origem `ip:port` ou em um tópico MQTT agora mostra um toast "copiado para a área de transferência" no canto superior direito
- **Menus de contexto permanecem visíveis**: os menus de contexto das linhas de conexão e de assinatura agora usam o componente de menu compartilhado e permanecem dentro da janela; o painel de favoritos é limitado aos limites da janela para não ser mais cortado nas bordas
- As dicas de reconexão e de "reassinado após reconexão" agora são renderizadas em cor de sucesso e desaparecem após 5 segundos em vez de permanecerem em vermelho; dicas antigas também são limpas quando uma conexão é estabelecida, fechada, inicia a escuta ou falha

## v1.4.0 <Badge type="tip" text="2026-10-24" />

- **Cliente MQTT**: um novo cliente MQTT 3.1.1 (baseado no rumqttc) que reutiliza integralmente o fluxo de depuração existente
  - **Configurações de conexão**: crie/edite conexões com o protocolo MQTT, configurando o endereço e a porta do broker (padrão 1883), Client ID, usuário/senha, KeepAlive, Clean Session e uma mensagem de última vontade (tópico / payload / QoS / retain)
  - **Gerenciamento de assinaturas**: adicione / edite / cancele assinaturas em tempo de execução sem reconectar; as assinaturas têm escopo por conexão e são restauradas automaticamente após uma reconexão automática
  - **Publicação**: a área de envio suporta tópico, QoS 0/1/2 e retain enquanto o payload continua usando os modos texto / hexadecimal; o menu suspenso à direita do campo de tópico reutiliza tópicos recentes dessa conexão (com QoS / retain), persistidos por conexão com até 20 entradas
  - **Mensagens e resposta automática**: as mensagens mostram uma pílula de tópico (retain é marcado separadamente), e o clique duplo nela copia o tópico bruto; as respostas automáticas são publicadas de volta no tópico em que a mensagem chegou; o envio periódico usa o tópico de publicação atual
  - **Restrições de protocolo**: decodificadores e o seletor de sufixo ficam ocultos para MQTT, e teste de carga, tarefas de envio por linha e tarefas agendadas não são oferecidos; a primeira versão não suporta TLS, MQTT 5.0 nem MQTT over WebSocket
- **Caixa de ferramentas integrada**: abra pelo ícone de chave inglesa à direita da barra de abas — uma aba permanente da caixa de ferramentas com os grupos Convert / Checksum / Hash / Time / JSON / Encoding; cada grupo mantém sua própria entrada, os resultados aparecem enquanto você digita e cada linha de resultado tem um botão de cópia
  - **Conversão**: blocos separados de texto → Hex e Hex → texto
  - **Checksum**: XOR, Sum8, LRC, CRC16-Modbus, CRC16-CCITT-FALSE e CRC32
  - **Hash**: MD5 / SHA-1 / SHA-224 / SHA-256 / SHA-384 / SHA-512; hashes de senha bcrypt / Argon2id / PBKDF2-SHA256 (salt aleatório); resumos de arquivo (vários algoritmos, leitura única) e comparação de hash (detecta o algoritmo pelo comprimento e marca uma correspondência)
  - **Tempo**: conversão bidirecional timestamp ⇄ data (segundos / milissegundos, local / UTC, ISO 8601, dia da semana e tempo relativo)
  - **JSON**: beautify / minify com fallback para JSON5 quando a análise estrita de JSON falha
  - **Codificação**: codificação/decodificação Base64 e de URL
- **Texto de mensagem selecionável com ferramentas de contexto**: arraste para selecionar, dê um clique duplo em uma palavra ou triplo em uma linha de uma bolha e copie com `Ctrl/Cmd+C`; o menu de contexto copia a seleção ou a mensagem inteira e executa a conversão texto ⇄ Hex ou seis algoritmos de checksum sobre a seleção (ou a mensagem inteira); o destaque da seleção acompanha o mouse em tempo real e é legível em temas claros
- **Condições de campo JSON nas regras de resposta**: um novo predicado de campo JSON suporta caminhos como `data.items[0].temp` com `== / != / > / >= / < / <= / contains / exists`; as variáveis de mensagem ganham `${rx.json:path}`
- **Interação com a lista de mensagens**: as bolhas de mensagem entram com animação, a lista acompanha o final com mais suavidade e a alça da barra de rolagem é mais estável; clicar duas vezes em um endereço de origem copia `ip:port` (no MQTT, clicar duas vezes na pílula do tópico copia o tópico)
- **Desempenho**: `TCP_NODELAY` é habilitado para clientes TCP, servidores e conexões de carga; o flush de fallback de meio frame cai de 50ms para 10ms, reduzindo picos de RTT nos testes de carga de ida e volta; gpui-kit atualizado para 0.8 com gpui-fast habilitado

Correções e melhorias:

- Arquivos de configuração ilegíveis não causam mais panic, e configurações de conexão não reconhecidas são preservadas para evitar perda de dados
- Os formulários de criar/editar conexão dão feedback de validação instantâneo, e a análise de endereços UDP foi corrigida
- O buffer de recebimento UDP foi aumentado para 64 KiB, corrigindo datagramas maiores que 1024 bytes sendo truncados ou encerrando o loop de leitura; datagramas acima de 65507 bytes são rejeitados com uma mensagem clara antes do envio, e as falhas de envio agora dão feedback explícito
- Corrigidas gravações obsoletas de resultados de hash da caixa de ferramentas e o bloqueio da thread principal pelo hashing de senha (KDF)

## v1.3.0 <Badge type="tip" text="2026-10-09" />

- **Regras de resposta personalizadas**: a antiga "resposta automática" fixa agora é um motor de regras — cada regra é uma condição de correspondência mais uma ação de resposta, casando frames recebidos e respondendo automaticamente
  - **Condições de correspondência**: aninhamento arbitrário de "all of / any of / not", além de uma gama de predicados atômicos — contém bytes, exato fixo, fixo mascarado, prefixo + faixa de comprimento (com restrições de posição opcionais), faixa de comprimento de frame, byte em deslocamento, inteiro em deslocamento, sufixo, regex, endereço de origem (CIDR permitido), valor de campo e validação de checksum
  - **Ação de resposta**: o conteúdo pode usar variáveis de frame recebido `${rx.*}` e variáveis gerais; cada regra pode definir sua própria codificação (Raw / append LF / append CRLF / herdar da conexão) — escolha "Raw" para protocolos binários para que nenhuma terminação de linha seja anexada e o checksum continue válido
  - **Escopo por conexão**: uma regra só se aplica à sua própria conexão, e o interruptor "Auto Reply" da página da conexão é o portão mestre único dessa conexão; suporta ativar/desativar, duplicar, arrastar para reordenar (de cima para baixo, o primeiro que casa vence), contagem de disparos e redefinição
  - **Teste embutido**: insira um frame de teste no editor para ver imediatamente se ele casa, a primeira condição não satisfeita, a resposta renderizada e as variáveis de frame recebido usadas
  - O conteúdo legado de resposta automática fixa pode ser migrado para uma regra equivalente em um clique
- **Variáveis de mensagem**: a caixa de envio, as tarefas agendadas e as regras de resposta suportam variáveis — além das existentes `${seq}` / `${timestamp}` / `${uuid}` / `${random:min:max}`, novas variáveis de frame recebido `${rx.*}` (`raw` / `hex` / `ascii` / `base64` e acessores inteiros como `u8` / `u16be` / `i32le`), checksums gerados no momento do envio (`${crc16modbus:off:len}` e outros) e `${= expression }`; no modo hexadecimal, variáveis numéricas são convertidas automaticamente para hexadecimal
- **Tarefas de envio (linha a linha)**: importe um arquivo ou cole várias linhas para enviá-las uma por linha, com intervalo por linha, repetição e número máximo de rodadas; o painel de tarefas mostra o progresso em tempo real e suporta pausar / retomar / parar / excluir
- **Tarefas agendadas (heartbeat)**: cada conexão suporta uma tarefa agendada que repete uma única mensagem em intervalo fixo, podendo iniciar automaticamente com a conexão; visível no painel de tarefas, com um intervalo que você pode editar e aplicar imediatamente
- **Caractere final (LF / CRLF)**: um novo seletor "Suffix" na área de envio (None / LF / CRLF) se aplica a toda mensagem enviada, e também a tarefas de envio por linha e resposta automática; a configuração do teste de carga tem sua própria opção "Trailer" (Inherit / None / LF / CRLF) anexada a cada pacote no envio, onde "Inherit" segue a configuração de sufixo do painel de mensagens
- **Menu de contexto de entrada hexadecimal**: adicionados recortar / copiar / colar / selecionar tudo, além de ferramentas de checksum que calculam XOR, Sum8, Modbus LRC, CRC16-Modbus, CRC16-CCITT-FALSE e CRC32 diretamente na entrada
- **Pacote deb para Linux**: novo empacotamento deb para x86_64 e ARM64 — Debian/Ubuntu e derivados podem instalar com `sudo apt install ./netassistant-*.deb`, que resolve as dependências automaticamente

Correções e melhorias:

- Dependências migradas para gpui-kit

## v1.2.0 <Badge type="tip" text="2026-09-23" />

- **Atalhos de teclado**: novos atalhos em nível de aplicação — `Ctrl+Enter` para enviar, `Ctrl+Tab` / `Ctrl+Shift+Tab` e `Ctrl+PageDown/PageUp` para alternar abas, `Ctrl+1..9` para ir a uma aba, `Ctrl+W` para fechar uma aba, `Ctrl+N` para uma nova conexão, `Ctrl+K` para focar a entrada de mensagens, `Ctrl+F` para busca de mensagens; funcionam tanto com o foco em uma entrada quanto em espaço vazio
- **Busca de mensagens**: abra uma sobreposição de busca não modal pela lupa da barra de ferramentas ou `Ctrl+F`, com contador de correspondências `i/n` em tempo real; navegue circularmente com `Enter` / `Shift+Enter` ou os botões de cima/baixo, com a linha correspondente destacada e rolada para a visualização; `Esc` a fecha, e ao navegar a rolagem automática é desligada para manter a posição estável
- **Conversão ASCII ↔ Hex**: alternar entre os modos texto e hexadecimal converte o conteúdo como UTF-8; "Convert to Hex / Convert to Text" no menu de contexto mostra o resultado em uma janela somente leitura com botão de cópia, sem reescrever a entrada; bytes não imprimíveis são escapados como `\n` `\r` `\t` `\\` e `\xNN`, então `Hex → Text → Hex` faz o round-trip byte a byte; a saída hexadecimal é sempre em maiúsculas
- **Fonte de dados em arquivo**: o botão "Open File" da barra de ferramentas lê um arquivo local para a caixa de envio, com seleção de codificação UTF-8 / GBK / ANSI e prévia do conteúdo, tamanho de arquivo legível e limite de 1 MiB; o modo hexadecimal importa bytes brutos, e conteúdo grande demais volta para a edição de texto
- **Limite de mensagens (manter as últimas N)**: um novo campo de contagem ao lado da rolagem automática (padrão 10000, `0` = ilimitado) descarta as mensagens mais antigas ao ultrapassar, para limitar o uso de memória; ele está vinculado à rolagem automática — desligá-la define o valor como `0` e para o descarte, e religá-la restaura o valor anterior. Com o descarte desativado (`0` ou rolagem automática desligada), as mensagens continuam se acumulando, então a memória cresce sob tráfego intenso ou prolongado; limpar as mensagens ou reduzir o limite descarta o excesso imediatamente e reduz a memória

Correções e melhorias:

- Recursos de rede e assinaturas agora são limpos ao fechar uma aba, evitando vazamentos
- Corrigido o cursor sendo redefinido e uma nova linha sobrando após enviar com `Ctrl+Enter` na entrada multilinha
- As abas agora são ordenadas por hora de abertura; atualizações de dependências (reqwest 0.13 e outros, certificados raiz TLS agora vêm do repositório do sistema)

## v1.1.2 <Badge type="tip" text="2026-09-17" />

- **Instalador para Windows**: novo instalador oficial Inno Setup (`netassistant-windows-x86_64-setup.exe`) que cria atalhos no Menu Iniciar e na área de trabalho automaticamente, e suporta instalação e atualização automática via winget
- **Desempenho do teste de carga**: eventos de rede separados dos eventos de interface e processados em lotes, mantendo a lista de mensagens do servidor sincronizada durante enxurradas intensas enquanto reduz o uso de memória e as travadas da interface
- **Otimização do caminho TCP/UDP**: fluxo de envio/recebimento e decodificação reformulado para maior vazão e estabilidade

## v1.1.1 <Badge type="tip" text="2026-09-13" />

- **Vinculação de endereço/porta local do cliente**: especifique o IP local e a porta local em "More Settings" ao criar/editar uma conexão, para configurações com múltiplas placas de rede ou pares que filtram por endereço de origem; o endpoint local efetivo é mostrado no painel de informações após conectar
- **Refatoração da escuta TCP**: implementação da escuta TCP reformulada e corrigidos problemas de recebimento de mensagens TCP
- Melhorias de desempenho: flush de log em lote, recálculo de exibição de mensagens preguiçoso, histograma de latência do teste de carga e editor hexadecimal mais rápidos
- Corrigido vazamento de socket UDP ao parar e o relatório de erro de vinculação de porta

## v1.1.0 <Badge type="tip" text="2026-08-31" />

- **Interface multilíngue (i18n)**: suporte a vários idiomas construído sobre rust-i18n, com internacionalização completa dos textos de interface, diálogos e painéis
- **Editor hexadecimal**: novo editor hexadecimal com visões duplas hex/texto para editar payloads
- **Painel de carga**: painel rolável e interações de diálogo aprimoradas

## v1.0.1 <Badge type="tip" text="2026-08-25" />

- **Templates de variáveis nas configurações de carga**: insira variáveis dinâmicas nos payloads das mensagens
- Corrigido um problema de atraso na interface do teste de carga
- **Build AppImage para Linux**: corrigidos problemas de dependência do AppRun / GTK, distribuição AppImage para Linux

## v1.0.0 <Badge type="tip" text="2026-08-13" />

Primeira versão estável. Recursos principais:

- Cliente e servidor TCP/UDP com pilha dupla IPv4/IPv6
- Quatro decodificadores TCP (bruto / delimitado por linha / prefixo de comprimento / JSON) que resolvem problemas de sticky packet
- Log de mensagens estilo chat com favoritos, observações e busca por palavra-chave
- Exportação de mensagens (TXT/JSON/CSV) e log em tempo real
- Resposta automática e envio periódico
- Exibição inteligente de respostas de broadcast UDP para depuração de descoberta de dispositivos IoT
- Motor de carga TCP/UDP de alta concorrência integrado (QPS, percentis de latência, detalhamento de falhas, relatórios CSV)
- Modo escuro, múltiplas abas, interface multilíngue
- Editor hexadecimal

Destaques desta versão:

- **Teste de carga TCP/UDP**: novo motor de carga, diálogo de configuração e painel de carga
- Otimizações do decodificador TCP e do decodificador JSON
- Renderização da lista de mensagens otimizada com menor uso de memória
- Corrigidos problemas como saída anormal do app

## v0.9.1 <Badge type="tip" text="2026-08-07" />

- Polimento geral da interface: ajustes de cores do tema e alterações nos níveis de log

## v0.9.0 <Badge type="tip" text="2026-08-02" />

- **Edição de conexões**: edite configurações de conexão salvas existentes
- **Formatação JSON**: exibição formatada de JSON para o conteúdo das mensagens
- Fonte monoespaçada para a área de mensagens, mais fácil de ler
- Versão do framework GPUI atualizada

## v0.8.0 <Badge type="tip" text="2026-07-22" />

- **Destaque de origem inesperada**: quando o servidor UDP recebe respostas, endereços de origem inesperados são destacados para identificar remetentes anormais
- **Adição manual de clientes**: adicione endereços de cliente manualmente no modo servidor UDP

## v0.7.1 <Badge type="tip" text="2026-07-21" />

- Corrigido o problema de filtragem de endereço de origem do cliente UDP, para que respostas de broadcast sejam recebidas corretamente

## v0.7.0 <Badge type="tip" text="2026-07-15" />

- **Exportação de mensagens**: exporte o histórico de mensagens (TXT/JSON/CSV) com log em tempo real para arquivo

## v0.6.1 <Badge type="tip" text="2026-06-05" />

- Corrigido o arraste de janela no GNOME (mudança para o componente TitleBar)

## v0.6.0 <Badge type="tip" text="2026-05-20" />

- **Favoritos de mensagens**: favorite mensagens usadas com frequência com observações para reutilização rápida

## v0.5.1 <Badge type="tip" text="2026-05-11" />

- Corrigido o fechamento incorreto de conexões ao desconectar

## v0.5.0 <Badge type="tip" text="2026-03-15" />

- **Reescrita da lista de mensagens**: lista de mensagens e barra de rolagem reconstruídas sobre GPUI List para rolagem mais suave em listas longas
- Suporte a build no Ubuntu 22

## v0.4.5 <Badge type="tip" text="2026-03-10" />

- **Suporte a IPv6**: conexões TCP/UDP agora suportam IPv6
- **Envio de mensagens pelo servidor**: servidores TCP/UDP podem enviar mensagens de forma proativa aos clientes
- **Opção de rolagem automática**: a rolagem automática da lista de mensagens agora é configurável
- Versão atual mostrada na interface

## v0.4.4 <Badge type="tip" text="2026-03-01" />

- Corrigidos problemas de envio de mensagens e layout de interface adaptativo aprimorado
- Mudança para `smol::channel` para evitar travadas da interface sob carga intensa de mensagens

## v0.4.3 <Badge type="tip" text="2026-02-16" />

- **Sistema de decodificador TCP aprimorado**: novo diálogo de seleção de decodificador com múltiplas opções de decodificação
- Corrigidos problemas de atualização em tempo real de mensagens e de tema

## v0.4.2 <Badge type="tip" text="2026-02-12" />

- **Copiar / limpar mensagens**: copie uma única mensagem ou limpe a lista inteira de uma vez
- **Resposta automática hexadecimal**: a resposta automática agora suporta conteúdo hexadecimal
- Barra de rolagem adicionada à lista de mensagens; refatoração da interface de rede das conexões e do remetente de mensagens
- Atualizações de tema e cores

## v0.4.1 <Badge type="tip" text="2026-01-31" />

- Corrigido o receptor TCP dividindo uma única mensagem em várias mensagens
- Corrigidos problemas do modo escuro; o fluxo de lançamento agora inclui logs de commit

## v0.4.0 <Badge type="tip" text="2026-01-27" />

- **Modo escuro**: alternância entre tema claro e escuro
- Corrigido o build para macOS

## v0.3.0 <Badge type="tip" text="2026-01-20" />

- Corrigida a incompatibilidade entre conexão e aba introduzindo IDs de conexão; abas multilinha suportadas

## v0.2.0 <Badge type="tip" text="2026-01-20" />

- Corrigido o fechamento de conexões ao fechar uma aba

## v0.1.0 <Badge type="tip" text="2026-01-20" />

- Primeira versão pública: cliente e servidor TCP/UDP, múltiplas abas, configurações de conexão persistentes, resposta automática

## Roadmap

- [x] Interface multilíngue (v1.1.0)
- [x] Fonte de dados em arquivo (v1.2.0)
- [ ] Depuração SSE
- [ ] Mais codecs de formato de dados
- [x] MQTT sobre WebSocket (v1.5.2)
- [x] Pipeline de exibição de mensagens e gráficos (v1.6.0)
- [ ] Cliente independente do protocolo WebSocket
