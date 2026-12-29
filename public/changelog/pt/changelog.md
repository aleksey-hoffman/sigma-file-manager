# Registro de alterações

## [2.4.0] - December 2026

**Resumo:** Transferências que podem ser pausadas e continuadas após uma interrupção, lixeira e prateleira de arquivos dentro do aplicativo, arquivos 7z, RAR e tar que abrem como pastas, renomeação em lote, histórico de desfazer, filtros de pesquisa, detalhes de mídia, fotos RAW, zoom de imagens na visualização rápida, uma ferramenta que mostra o que mantém um arquivo em uso, inicialização e indexação da pesquisa muito mais rápidas e um substituto experimental para as janelas de abrir e salvar no Windows.

- [Novos recursos](#novos-recursos)
  - [Pausar, enfileirar e continuar transferências](#pausar-enfileirar-e-continuar-transferências)
  - [Lixeira](#lixeira)
  - [Prateleira de arquivos](#prateleira-de-arquivos)
  - [Arquivos compactados](#arquivos-compactados)
  - [Renomeação em lote](#renomeação-em-lote)
  - [Histórico de desfazer e refazer](#histórico-de-desfazer-e-refazer)
  - [Filtros de pesquisa](#filtros-de-pesquisa)
  - [Detalhes de mídia](#detalhes-de-mídia)
  - [Fotos RAW e mais miniaturas](#fotos-raw-e-mais-miniaturas)
  - [Zoom de imagens na visualização rápida](#zoom-de-imagens-na-visualização-rápida)
  - [Desbloquear arquivos em uso](#desbloquear-arquivos-em-uso)
  - [Itens fixados](#itens-fixados)
  - [Janelas de abrir e salvar](#janelas-de-abrir-e-salvar)
- [Novas configurações](#novas-configurações)
- [Novos atalhos](#novos-atalhos)
- [Novos idiomas](#novos-idiomas)
- [Desempenho](#desempenho)
- [Melhorias de UX](#melhorias-de-ux)
  - [Operações de arquivos](#operações-de-arquivos)
  - [Pesquisa global](#pesquisa-global)
  - [Opções de pasta e visualização dividida](#opções-de-pasta-e-visualização-dividida)
  - [Unidades e locais de rede](#unidades-e-locais-de-rede)
  - [Integração com o Windows](#integração-com-o-windows)
  - [macOS](#macos)
  - [Extensões](#extensões)
  - [Acessibilidade e idiomas da direita para a esquerda](#acessibilidade-e-idiomas-da-direita-para-a-esquerda)
- [Melhorias na interface](#melhorias-na-interface)
- [Segurança](#segurança)
- [Correções de bugs](#correções-de-bugs)

### Novos recursos

#### Pausar, enfileirar e continuar transferências

Controle cópias e movimentações em andamento pela central de status.

- **Pausar e retomar**: pause uma transferência ou todas e retome quando precisar;
- **Fila**: transferências grandes na mesma unidade são feitas uma após a outra em vez de atrasarem umas às outras; mude a ordem ou inicie uma imediatamente;
- **Limite de velocidade**: limite a velocidade de todas as transferências juntas, mesmo durante a execução;
- **Continuar após uma interrupção**: se o aplicativo ou o computador parar no meio de uma transferência, ou se uma unidade for desconectada, continue de onde parou ou descarte os arquivos incompletos e mantenha os concluídos;
- **Progresso por tamanho**: as transferências mostram a quantidade de dados copiados, a velocidade e o tempo restante, então um único arquivo grande não parece mais travado;
- **Sair com segurança**: ao sair pela bandeja do sistema durante uma transferência, o aplicativo pergunta se deve sair agora ou quando ela terminar;

![transfers](./public/changelog/assets/2.4.0/transfers.webp)

#### Lixeira

Abra a lixeira pela barra lateral ou com `Alt+6`, como uma aba normal do explorador.

- **Restaurar**: devolva os itens ao local original, ou copie e mova para outro lugar;
- **Limpar**: exclua definitivamente os itens selecionados ou remova tudo com `Esvaziar lixeira`;
- **Detalhes**: veja de onde e quando cada item foi excluído;
- **Sempre atualizada**: a lista e o ícone da barra lateral acompanham as mudanças feitas em outros aplicativos;

No macOS, ver a lixeira exige acesso total ao disco.

![recycle-bin](./public/changelog/assets/2.4.0/recycle-bin.webp)

#### Prateleira de arquivos

Reúna arquivos e pastas de lugares diferentes na prateleira da barra lateral e depois copie ou mova tudo junto.

- **Adicionar itens**: arraste-os para a prateleira a partir do explorador ou de outros aplicativos, pressione `Ctrl+D` ou use `Adicionar à prateleira` no menu de contexto;
- **Usar os itens**: arraste para fora um por um ou todos juntos, copie ou mova para a pasta aberta, compartilhe ou exclua;
- **Manter aberta**: fixe o painel da prateleira para que fique aberto enquanto você navega; pressione `Alt+7` para abrir ou fechar;

A prateleira mantém os itens após reiniciar.

![shelf](./public/changelog/assets/2.4.0/shelf.webp)

#### Arquivos compactados

- **Mais formatos**: extraia arquivos 7z, RAR e tar, incluindo gz, bz2, xz e zst; crie arquivos 7z e tar.gz além de zip. Alguns arquivos RAR, como os criptografados, precisam do 7-Zip ou do WinRAR no computador;
- **Abrir como pastas**: clique duas vezes em um arquivo compactado para ver o que há dentro, abrir arquivos e copiar ou arrastar itens sem extrair tudo. O conteúdo não pode ser alterado;

Para abri-los no programa padrão, desative `Configurações > Geral > Visualização de arquivos > Abrir arquivos compactados como pastas`.

![open-archive](./public/changelog/assets/2.4.0/open-archive.webp)

#### Renomeação em lote

Selecione vários itens e pressione `F2` para renomear todos de uma vez.

- **Regras**: combine localizar e substituir (com expressões regulares), modelos de nome com contador, data ou pasta superior, inserção e remoção de texto e maiúsculas/minúsculas;
- **Prévia ao vivo**: veja todos os novos nomes antes de qualquer mudança, com conflitos e nomes inválidos indicados;
- **Segura**: arquivos existentes nunca são sobrescritos, itens podem trocar de nome entre si e toda a renomeação é desfeita em uma única etapa;

![bulk-rename](./public/changelog/assets/2.4.0/bulk-rename.webp)

#### Histórico de desfazer e refazer

Desfazer não se limita mais ao botão da notificação.

- **Desfazer**: pressione `Ctrl+Z` para voltar pelas últimas 100 operações de arquivos: copiar, criar, renomear, mover e mover para a lixeira;
- **Refazer**: pressione `Ctrl+Y` ou `Ctrl+Shift+Z` para fazê-las novamente;
- **Itens alterados são mantidos**: desfazer não mexe em itens que mudaram nesse meio-tempo;

O histórico é mantido até o aplicativo ser fechado. Itens substituídos não podem ser recuperados.

#### Filtros de pesquisa

Refine os resultados da pesquisa global e da pesquisa rápida adicionando filtros à consulta.

- **Por tipo**: `kind:image`, `kind:video`, `kind:audio`, `kind:document`, `kind:archive`, `kind:code`, `kind:app`, `kind:font`, `kind:folder`;
- **Por extensão**: `ext:pdf`;
- **Excluir**: adicione um sinal de menos para deixar itens de fora, por exemplo `-ext:tmp`;
- **Texto exato**: coloque o texto entre aspas para pesquisá-lo exatamente como digitado;

Sugestões aparecem enquanto você digita. Na pesquisa global, use um filtro sem nome para ver os itens correspondentes mais recentes.

![search-filters](./public/changelog/assets/2.4.0/search-filters.webp)

#### Detalhes de mídia

Veja os detalhes de imagens, vídeos e arquivos de áudio sem abri-los.

- **Painel de informações**: dimensões, duração, data da captura, câmera, lente, exposição, artista, álbum, codecs, taxa de bits e mais;
- **Colunas da lista**: adicione as colunas `Dimensões`, `Duração`, `Data da captura`, `Câmera`, `Artista`, `Álbum` e `Taxa de bits` e ordene por elas;
- **Duração total**: selecione várias músicas ou vídeos para ver quanto duram juntos;

![media-columns-menu](./public/changelog/assets/2.4.0/media-columns-menu.webp)

![media-columns-music](./public/changelog/assets/2.4.0/media-columns-music.webp)

#### Fotos RAW e mais miniaturas

- **Fotos RAW**: DNG, CR2, CR3, NEF, ARW, ORF, RAF, RW2 e outros formatos RAW agora têm miniaturas e abrem na visualização rápida, usando a prévia que a câmera salva no arquivo;
- **Miniaturas do Windows**: arquivos que o aplicativo não consegue visualizar sozinho, como HEIC, PSD, documentos e vídeos HEVC ou FLV, mostram as mesmas miniaturas do Explorador de Arquivos. Alguns formatos precisam de um codec ou de outro aplicativo;
- **Sem cortes**: se quiser, mostre a imagem ou o vídeo inteiro nas miniaturas da grade e no painel de informações em vez de cortá-los;

#### Zoom de imagens na visualização rápida

- **Zoom**: use a roda do mouse ou `+` e `-`; clique duas vezes para alternar entre o tamanho ajustado e 100%, ou pressione `0` e `1`;
- **Mover**: arraste uma imagem ampliada para movê-la;
- **Barra de informações**: uma nova barra mostra o nome do arquivo, as dimensões, o tamanho e a posição, com botões de zoom e tela cheia;
- **Faixa de arquivos**: a faixa de miniaturas está menor e pode ser ocultada com `T`;
- **TIFF**: imagens TIFF agora abrem no Windows e no Linux;

![quick-view-zoom](./public/changelog/assets/2.4.0/quick-view-zoom.webp)

#### Desbloquear arquivos em uso

Descubra o que impede um arquivo ou uma pasta de ser renomeado, movido ou excluído.

- **Ver os processos**: escolha `Desbloquear` no menu de contexto para listar os processos que usam o item;
- **Liberar o item**: encerre um processo ou, no Windows, feche apenas os identificadores dele;
- **A partir de um erro**: quando uma operação falha porque um item está em uso, a notificação tem um botão que abre a mesma janela;

![unlock](./public/changelog/assets/2.4.0/unlock.webp)

#### Itens fixados

Mantenha arquivos e pastas importantes no topo da pasta em que estão com `Fixar no topo` no menu de contexto. Os favoritos podem ser fixados automaticamente nas configurações.

#### Janelas de abrir e salvar

Experimental. No Windows, use o Sigma File Manager quando outros aplicativos pedirem para abrir um arquivo, salvar um arquivo ou selecionar uma pasta.

- **Abas e locais**: a janela mostra como abas as pastas que você tem abertas no aplicativo, as pastas recentes do aplicativo que a chamou, o acesso rápido e as unidades;
- **Prévias**: pedidos de imagens abrem em grade, e os arquivos selecionados mostram uma prévia;
- **Conflitos de nomes**: quando o nome do arquivo já existe, a janela avisa na hora e oferece um nome livre;
- **Janela do Windows**: você pode mudar para a janela normal do Windows a qualquer momento;

Ative em `Configurações > Experimental > Usar o Sigma File Manager nas janelas de abrir e salvar`. Não está disponível nas versões da Microsoft Store, portátil e ARM. Aplicativos executados como administrador e aplicativos de 32 bits continuam com a janela do Windows.

![save-dialog](./public/changelog/assets/2.4.0/save-dialog.webp)

### Novas configurações

- **Quando a janela for fechada**: mantenha o aplicativo em execução na bandeja do sistema ou feche-o;
  `Configurações > Geral > Quando a janela for fechada`
- **Quando a janela for aberta**: restaure as abas anteriores ou comece com uma aba padrão;
  `Configurações > Guias > Quando a janela for aberta`
- **Copiar e mover**: escolha se as transferências na mesma unidade se revezam e defina um limite de velocidade;
  `Configurações > Geral > Copiar e mover`
- **Animações**: escolha animações curtas ou longas. As animações agora vêm desativadas por padrão;
  `Configurações > Aparência da IU > Animações`
- **Fixar favoritos no topo**: mostre os favoritos em uma seção separada no topo da pasta em que estão;
  `Configurações > Geral > Visualização de arquivos > Fixar favoritos no topo`
- **Abrir arquivos compactados como pastas**: veja dentro dos arquivos compactados no explorador ou abra-os no programa padrão;
  `Configurações > Geral > Visualização de arquivos > Abrir arquivos compactados como pastas`
- **Ajuste das miniaturas na grade**: corte as miniaturas para preencher o cartão ou mostre a imagem inteira;
  `Configurações > Geral > Visualização de arquivos > Ajuste das miniaturas na grade`
- **Ajuste de imagens e vídeos**: a mesma opção para a prévia do painel de informações;
  `Configurações > Aparência da IU > Painel de informações > Ajuste de imagens e vídeos`
- **Monitorar pastas do usuário**: atualize o índice de pesquisa quando outros aplicativos alterarem arquivos nas suas pastas de usuário;
  `Configurações > Pesquisa > Pesquisa global > Monitorar pastas do usuário`
- **Baixar atualizações automaticamente**: as atualizações agora são baixadas em segundo plano por padrão, e o aplicativo avisa quando o instalador está pronto;
  `Configurações > Sobre > Atualizações do aplicativo > Baixar atualizações automaticamente`
- **Extensões de shell ignoradas**: no Windows, veja quais extensões do menu de contexto de outros aplicativos foram ignoradas porque pararam de responder e volte a usá-las;
  `Configurações > Geral > Extensões de shell ignoradas`

### Novos atalhos

- **Desfazer a última operação de arquivo** (`Ctrl+Z`);
- **Refazer a última operação de arquivo desfeita** (`Ctrl+Y` / `Ctrl+Shift+Z`);
- **Abrir a lixeira** (`Alt+6`);
- **Abrir / fechar prateleira** (`Alt+7`);
- **Adicionar os itens selecionados à prateleira** (`Ctrl+D`): pressione novamente para removê-los da prateleira;

### Novos idiomas

- **Húngaro** (`Magyar`): baseado na tradução de @berrybeten-hash (`Configurações > Geral > Idioma`);

### Desempenho

- **Inicialização**: a janela aparece mais cedo, e o trabalho em segundo plano espera o aplicativo ficar pronto;
- **Indexação da pesquisa**: o índice é atualizado em vez de reconstruído, e as varreduras completas são várias vezes mais rápidas e usam prioridade menor;
- **Copiar e mover**: muitos arquivos pequenos são copiados vários por vez;
- **Lixeira e exclusão**: seleções grandes são processadas muito mais rápido;
- **Navegação em pastas**: selecionar, filtrar e agrupar está mais rápido em pastas grandes. Obrigado a @Quantum-Quasar pelas ideias e medições;
- **Miniaturas de fotos**: miniaturas de fotos de câmera aparecem muito mais rápido;
- **Tamanho das pastas**: os tamanhos calculados são lembrados após reiniciar;

### Melhorias de UX

#### Operações de arquivos

- **Itens com falha**: quando alguns itens falham, os outros são processados mesmo assim, e todos os que falharam são listados com o motivo;
- **Tentar novamente como administrador**: quando o Windows nega acesso durante uma cópia ou movimentação, tente novamente como administrador apenas os itens negados;
- **Espaço livre**: o aplicativo verifica o espaço livre antes de copiar;
- **Suspensão**: o computador fica ativo durante transferências longas;
- **Exclusão definitiva**: mostra o progresso de cada arquivo e pode ser cancelada no meio de uma pasta grande;
- **Limites da Lixeira**: no Windows, itens que não podem ir para a Lixeira são encontrados antes da exclusão, e o aplicativo explica o motivo;
- **Confirmação**: excluir itens fixados ou favoritos agora pede confirmação;
- **Abrir vários arquivos**: os arquivos selecionados são abertos juntos, então os reprodutores de mídia recebem todos eles;

#### Pesquisa global

- **Resultados melhores**: os arquivos são encontrados por qualquer parte do nome, incluindo nomes em chinês e japonês, e os nomes mais próximos aparecem primeiro;
- **Resultados atualizados**: as operações de arquivos no aplicativo atualizam o índice imediatamente;
- **Teclado**: use as setas para selecionar um resultado e `Enter` para abri-lo;
- **Unidades de rede e WSL**: são verificadas somente quando você as seleciona;

#### Opções de pasta e visualização dividida

- **Opções de pasta**: o menu tem um novo design e pode ser usado totalmente pelo teclado;
- **Painéis vinculados**: vincule ou desvincule os painéis com o botão no divisor, separadamente em cada aba;
- **Paleta de comandos**: novos comandos para layout, itens ocultos, visualização dividida, painéis vinculados e painéis laterais;

#### Unidades e locais de rede

- **Locais de rede**: a conexão com compartilhamentos de rede agora é confiável e saiu da fase alfa. SMB funciona em todos os sistemas; SSHFS e NFS, no Linux e no macOS;
- **Nome do servidor**: no Windows, digite um nome como `\\server` na barra de endereço para ver as pastas compartilhadas;
- **Unidades reconectadas**: uma aba que não conseguiu abrir uma pasta em uma unidade desconectada a carrega quando a unidade volta;
- **Ejetar**: uma pasta aberta não impede mais a ejeção de uma unidade no Windows;

#### Integração com o Windows

- **OneDrive**: navegar em uma pasta não baixa mais os arquivos dela, e os arquivos somente online são marcados com um ícone de nuvem;
- **Aplicativo Fotos**: quando você abre uma imagem pelo aplicativo, o Fotos e visualizadores parecidos podem passar para a próxima da pasta;
- **Outlook**: anexos podem ser arrastados ou colados do Outlook clássico;
- **Menu de contexto**: uma extensão de outro aplicativo que para de responder não trava mais o menu;

#### macOS

- **Lixeira**: arquivos movidos para a lixeira agora podem ser restaurados ao desfazer;
- **Abrir com**: lista os aplicativos instalados que podem abrir o arquivo;
- **Volumes**: volumes não montados podem ser montados pelo aplicativo;
- **Atalhos**: os rótulos mostram os símbolos de Command, Option e Shift;
- **Atualizações**: o aplicativo encontra e baixa o dmg correto;

#### Extensões

- **Fila de instalação**: instale várias extensões de uma vez; as que estão esperando podem ser canceladas;
- **Tamanho dos downloads**: a janela de configuração mostra o tamanho de cada ferramenta de que uma extensão precisa;
- **Desinstalar**: pede confirmação;

#### Acessibilidade e idiomas da direita para a esquerda

- **Leitores de tela**: a lista e a grade de arquivos anunciam nomes, posição, seleção, ordenação e estado dos itens;
- **Foco do teclado**: `Tab` para em um único item da lista de arquivos em vez de em todos;
- **Layout da direita para a esquerda**: menus, controles deslizantes, painéis e áreas de rolagem agora aparecem corretamente em persa, hebraico e urdu;

### Melhorias na interface

- **Notificações**: um novo design com ícones, botões de fechar e caminhos mais curtos;
- **Página Sobre**: a versão, as atualizações, o registro de alterações e os links do projeto estão na nova guia `Sobre` das configurações; clique na versão para copiá-la em relatórios de bugs;
- **Planos de fundo**: os planos de fundo mudam com uma transição suave, e os que não podem ser baixados não são oferecidos;
- **Diretórios de usuário**: o painel de navegação mostra seus diretórios de usuário no topo da árvore;

### Segurança

- **Correções de segurança**: correções para extensões e arquivos compactados (agradecemos a @EnisAksu e @adityasunny06help-coder por relatarem os problemas). A atualização é recomendada para todos;

### Correções de bugs

- **Substituir**: corrigida a perda do arquivo original quando a substituição falhava;
- **Mover entre unidades**: corrigida a exclusão de arquivos adicionados a uma pasta enquanto ela era movida;
- **Arquivos alterados**: corrigida a substituição de arquivos que mudaram depois da escolha de `Substituir`;
- **Nomes iguais**: corrigido um caso raro em que duas cópias ou dois arquivos compactados que recebiam o mesmo nome ao mesmo tempo podiam sobrescrever um ao outro;
- **Favoritos e tags**: corrigido o apagamento deles ao iniciar com uma unidade desconectada, e a perda do vínculo com os itens quando uma movimentação terminava só em parte;
- **Menu de contexto (Windows)**: corrigida a execução do comando errado com vários arquivos selecionados, por exemplo a criação de um arquivo compactado em vez de uma verificação de vírus;
- **Atalho de exclusão**: corrigidos atalhos como `Delete` agindo sobre os arquivos selecionados com um menu ou popover aberto;
- **Botão Voltar**: corrigida a impossibilidade de voltar à pasta em que uma aba foi aberta;
- **Barra de endereço**: corrigidos caminhos colados que eram somados ao caminho antigo e `Enter` ignorado logo após colar;
- **Pastas negadas**: corrigidos o caminho, o título da aba e o painel de informações que mostravam a pasta anterior quando uma pasta não podia ser aberta;
- **Renomear**: nomes reservados pelo Windows, como `CON`, agora são recusados, e a renomeação funciona em mais unidades de rede;
- **Visualização dividida**: corrigido o divisor que se movia na direção errada após trocar de aba, e problemas de seleção nos painéis;
- **Notificações**: corrigidos os botões que não podiam ser clicados com um diálogo, uma gaveta ou um menu aberto;
- **Tema de ícones**: corrigidos os ícones coloridos de arquivos que ficavam simples após a primeira reinicialização de uma nova instalação;
- **Dicas**: corrigida uma dica da barra lateral que ficava sobre a lista de arquivos e bloqueava os cliques;
- **Extensões**: corrigida a remoção de uma instalação em andamento ao abrir a visualização rápida ou a impressão;
- **Atualizações**: corrigidas verificações de atualização perdidas;
- **Avisos de softwares de segurança (Windows)**: a indexação da pesquisa e o tamanho das pastas não abrem mais as pastas em que o Windows guarda senhas salvas;
- **Tags padrão**: corrigidos os nomes que continuavam em inglês em outros idiomas;
- **Traduções**: corrigidas traduções incorretas e ausentes;

---

## [2.3.0] - November 2026

**Resumo:** Painel de navegação com árvore de pastas, opções de exibição e agrupamento por pasta, desfazer operações de arquivos, versões portátil e assinada para Windows, uma versão experimental com Chromium para Linux, novo design das abas, dos cartões de pastas e do painel inicial, cálculo mais rápido do tamanho das pastas, operações de arquivos mais seguras e maior segurança das extensões.

- [Novos recursos](#novos-recursos)
  - [Painel de navegação](#painel-de-navegação)
  - [Opções de pasta e agrupamento](#opções-de-pasta-e-agrupamento)
  - [Desfazer operações de arquivos](#desfazer-operações-de-arquivos)
  - [Seleção de vários intervalos e pelo teclado](#seleção-de-vários-intervalos-e-pelo-teclado)
  - [Duplicar aba](#duplicar-aba)
  - [Separar abas da visualização dividida](#separar-abas-da-visualização-dividida)
  - [Versões portátil e assinada para Windows](#versões-portátil-e-assinada-para-windows)
  - [Versão com Chromium para Linux](#versão-com-chromium-para-linux)
- [Extensões](#extensões)
  - [Segurança das extensões](#segurança-das-extensões)
- [Novas configurações](#novas-configurações)
- [Novos atalhos](#novos-atalhos)
- [Novos idiomas](#novos-idiomas)
- [Melhorias de UX](#melhorias-de-ux)
  - [Painel inicial](#painel-inicial)
  - [Área de transferência](#área-de-transferência)
  - [Tamanho das pastas](#tamanho-das-pastas)
  - [Acesso rápido e tags](#acesso-rápido-e-tags)
  - [Arquivos compactados](#arquivos-compactados)
  - [Caminhos, terminal e configurações](#caminhos-terminal-e-configurações)
- [Melhorias na interface](#melhorias-na-interface)
- [Correções de bugs](#correções-de-bugs)

### Novos recursos

#### Painel de navegação

Um painel de largura ajustável no lado esquerdo do navegador. Abra-o com o botão `Painel de navegação` na barra de ferramentas da janela.

- **Árvore**: explore a árvore de pastas de todas as unidades e locais, sincronizada com o painel ativo; as pastas superiores expandidas ficam fixas no topo durante a rolagem;
- **Acesso rápido**: veja e gerencie seus itens favoritos e marcados ao lado da lista de arquivos;
- **Operações de arquivos**: as pastas da árvore têm menus de contexto e aceitam arrastar e soltar;
- **Teclado**: `Ctrl+Left` / `Ctrl+Right` movem o foco entre o painel de navegação e os painéis de arquivos; na árvore, as teclas de seta percorrem as pastas expandidas, `Space` expande ou recolhe uma pasta e `Enter` também a abre no painel ativo;

![navigation-panel](./public/changelog/assets/2.3.0/navigation-panel.webp)

#### Opções de pasta e agrupamento

Cada pasta agora lembra seu layout, ordenação, agrupamento e exibição de itens ocultos. Altere-os no novo menu `Opções desta pasta`, ao lado da pesquisa rápida. Na visualização dividida, cada painel tem seu próprio menu.

- **Agrupar**: agrupe os itens por `Tipo` ou `Modificado`, ou escolha `Nenhum`; os cabeçalhos dos grupos aparecem tanto em lista quanto em grade;
- **Ordenação conjunta**: com `Nenhum`, as pastas não ficam mais acima dos arquivos, então a ordenação por data ou tamanho vale para todos os itens;
- **Padrões**: use `Definir as opções atuais como predefinição` para tornar padrão as opções de uma pasta, ou `Repor predefinições` para remover as opções próprias da pasta;

![folder-options](./public/changelog/assets/2.3.0/folder-options.webp)

![group-by](./public/changelog/assets/2.3.0/group-by.webp)

#### Desfazer operações de arquivos

Depois de renomear, mover ou enviar itens para a lixeira, a notificação mostra o botão `Desfazer`. Para a lixeira, isso não está disponível no macOS. A notificação também mostra os caminhos dos itens afetados, com o caminho antigo e o novo dos itens renomeados e movidos.

#### Seleção de vários intervalos e pelo teclado

Selecione vários grupos de arquivos sem perder a seleção atual.

- **Vários intervalos**: mantenha `Ctrl+Shift` pressionado e clique para adicionar outro intervalo à seleção;
- **Seleção pelo teclado**: mantenha `Shift` pressionado e use as teclas de seta para ampliar ou reduzir a seleção;

#### Duplicar aba

Duplique uma aba pelo menu de contexto ou pressione `Ctrl+Alt+T` para duplicar a atual.

#### Separar abas da visualização dividida

Clique com o botão direito em uma aba da visualização dividida e escolha `Separar guias` para abrir cada painel em sua própria aba.

![duplicate-and-separate-tabs](./public/changelog/assets/2.3.0/duplicate-and-separate-tabs.webp)

#### Versões portátil e assinada para Windows

- **Versão portátil (experimental)**: execute o aplicativo sem instalá-lo; os dados ficam na pasta `sigma-file-manager-data` ao lado do aplicativo. Requer o WebView2, incluído no Windows 11;
- **Atualizações da versão portátil**: a nova versão é baixada na pasta do aplicativo e você mesmo substitui a antiga; a pasta de dados é mantida;
- **Versões assinadas**: o instalador para Windows e o aplicativo portátil agora são assinados digitalmente, com assinatura gratuita fornecida pela SignPath.io e certificado da SignPath Foundation;

#### Versão com Chromium para Linux

Um AppImage experimental que inclui o Chromium em vez de usar o WebKitGTK, para sistemas em que a versão normal é lenta. As versões normais para Linux continuam disponíveis.

- **Requisitos**: precisa de X11 ou XWayland; o download é maior, cerca de 175 MB;
- **Atualizações separadas**: cada AppImage é atualizado para a sua própria versão;
- **Dados portáteis**: crie uma pasta `sigma-file-manager-data` ao lado de qualquer um dos AppImages para guardar os dados nela;

### Extensões

#### Segurança das extensões

As extensões estão mais isoladas do aplicativo e da rede.

- **Acesso à rede**: o código das extensões não pode mais se conectar diretamente à rede; as solicitações passam pela API HTTP e por sua lista de hosts permitidos. As visualizações incorporadas ainda podem carregar imagens, fontes e estilos remotos;
- **Páginas da barra lateral**: as páginas HTML das extensões agora são executadas em uma sandbox sem acesso ao aplicativo nem à rede;
- **Permissões**: as permissões de comandos do shell agora são verificadas no backend do aplicativo com base no manifesto da extensão instalada;
- **Downloads**: os downloads de extensões não podem mais alcançar endereços de redes privadas por redirecionamentos ou mudanças de DNS;

### Novas configurações

- **Página de inicialização**: escolha a página exibida ao iniciar o aplicativo ou reabra a última;
  `Configurações > Geral > Página de inicialização`
- **Terminal padrão**: escolha o terminal para `Abrir no terminal` e `Alt+T`, ou informe um comando personalizado;
  `Configurações > Geral > Terminal padrão`
- **Diretório padrão**: escolha a pasta das novas abas: pasta do usuário, locais ou uma pasta personalizada;
  `Configurações > Abas > Diretório padrão`
- **Agrupar**: escolha o agrupamento padrão de todas as pastas;
  `Configurações > Aparência da interface > Agrupar`
- **Pré-visualização automática**: escolha quais tipos de arquivo carregam uma prévia no painel de informações ao serem selecionados; os demais mostram o botão `Carregar pré-visualização`;
  `Configurações > Aparência da interface > Painel de informações > Pré-visualização automática`
- **Limite para arquivos grandes**: não carregar automaticamente PDFs e imagens em tamanho real acima deste tamanho;
  `Configurações > Aparência da interface > Painel de informações > Limite para arquivos grandes`
- **Mesclar com**: mescle o efeito de fundo com a interface ou com uma cor de preenchimento à sua escolha; foi adicionado o modo `Subexposição linear (adicionar)`;
  `Configurações > Aparência da interface > Efeitos visuais > Mesclar com`

![startup-page-setting](./public/changelog/assets/2.3.0/startup-page-setting.webp)

![default-directory-setting](./public/changelog/assets/2.3.0/default-directory-setting.webp)

### Novos atalhos

- **Painel de navegação** (`Alt+Q`): mostrar ou ocultar o painel de navegação;
- **Painel de informações** (`Alt+E`): mostrar ou ocultar o painel de informações;
- **Mover entre painéis** (`Ctrl+Left` / `Ctrl+Right`): seleciona o item na mesma linha do outro painel e agora também move o foco para o painel de navegação;
- **Mudar para a aba seguinte / anterior** (`Ctrl+Tab` / `Ctrl+Shift+Tab`): alterna entre as abas abertas;
- **Duplicar a aba atual** (`Ctrl+Alt+T`): abre uma cópia da aba atual;
- **Abrir nova aba** (`Ctrl+T`): agora abre o diretório padrão, como o botão de mais na barra de abas, em vez do diretório atual;

### Novos idiomas

- **Armênio** (`Հայերեն`): tradução completa (`Configurações > Geral > Idioma`);

### Melhorias de UX

#### Painel inicial

A página do painel tem um novo design com uma visão geral dos itens favoritos, marcados, frequentes e vistos recentemente.

- **Barra lateral de tags**: pesquise, crie, renomeie, mude a cor, exclua e reordene tags;
- **Itens marcados**: filtre por tipo, ordene e alterne entre lista e grade;
- **Cartões de itens**: mostram prévia, tamanho e caminho, e têm um botão que abre a pasta que contém o item;
- **Confirmação**: limpar uma lista ou excluir uma tag agora pede confirmação;

![dashboard-tagged](./public/changelog/assets/2.3.0/dashboard-tagged.webp)

![dashboard-tagged-grid](./public/changelog/assets/2.3.0/dashboard-tagged-grid.webp)

#### Área de transferência

- **Itens de outros aplicativos**: arquivos e imagens copiados em outros aplicativos agora têm um widget compacto próprio, que mostra o aplicativo de origem;
- **Opções de transferência**: cole os itens um a um, cole todos ou arraste-os para qualquer lugar do navegador;
- **Lista da área de transferência**: a lista de itens preparados tem um novo design com prévias, caminhos completos e tamanhos dos arquivos;

![external-clipboard](./public/changelog/assets/2.3.0/external-clipboard.webp)

#### Tamanho das pastas

O tamanho das pastas é calculado mais rápido e não deixa mais a navegação lenta.

- **Pastas visíveis primeiro**: as pastas na tela são calculadas primeiro;
- **Cálculo paralelo**: pastas grandes são analisadas por várias threads de baixa prioridade, e os tamanhos das subpastas são salvos durante o processo;
- **Tamanhos parciais**: quando o tempo de uma análise rápida acaba, o tamanho contado é mostrado como mínimo, por exemplo `14.2 GB+`;
- **Progresso em tempo real**: `Obter tamanho` mostra o tamanho conforme ele cresce e pode ser cancelado a qualquer momento;
- **Pastas ilegíveis**: pastas que não podem ser lidas são sinalizadas em vez de mostrar `0 B`;

![folder-size](./public/changelog/assets/2.3.0/folder-size.webp)

#### Acesso rápido e tags

- **Reordenação**: arraste seções e itens no painel de acesso rápido para reordená-los;
- **Ordem das tags**: arraste as tags no editor para mudar a ordem em que são exibidas;
- **Coluna de tags**: mostra quantas tags couberem em vez de apenas a primeira;

![quick-access-and-tags](./public/changelog/assets/2.3.0/quick-access-and-tags.webp)

#### Arquivos compactados

- **Conflitos**: a extração pergunta o que fazer com arquivos que já existem;
- **Pasta raiz**: `Extrair aqui` agora mantém a pasta raiz do arquivo compactado;
- **Limpeza**: arquivos deixados por uma extração com falha são removidos;

#### Caminhos, terminal e configurações

- **Caminho do usuário**: `~` é expandido para a pasta do usuário na barra de endereço, em caminhos colados e na configuração do diretório padrão;
- **Abrir no terminal**: o terminal padrão aparece primeiro no menu `Abrir no terminal`, e dicas explicam como abrir qualquer terminal como administrador (mantenha `Shift` pressionado);
- **Pesquisa nas configurações**: os atalhos correspondentes agora aparecem nos resultados;
- **Painel de informações**: o navegador lembra se o painel de informações está visível;
- **Unidades de rede**: no Windows, mover para a lixeira itens de locais sem Lixeira pede confirmação antes de excluí-los definitivamente;
- **Recuperação de dados**: configurações e espaços de trabalho danificados são restaurados de um backup na inicialização, com uma notificação;

![settings-search](./public/changelog/assets/2.3.0/settings-search.webp)

### Melhorias na interface

- **Barra de abas**: as abas ficam em uma barra com borda e mostram ícones de pasta, unidade ou pesquisa; as abas da visualização dividida mostram as duas pastas com um divisor entre elas;
- **Cartões de pastas**: na grade, os cartões têm formato de pasta e um medidor de pontos que mostra o tamanho em uma escala de KB a TB; funciona com ícones integrados, do sistema e de extensões;
- **Layout em grade**: mais limpo e com espaçamento uniforme;

![tab-bar-redesign](./public/changelog/assets/2.3.0/tab-bar-redesign.webp)

![folder-cards](./public/changelog/assets/2.3.0/folder-cards.webp)

### Correções de bugs

- **Extração de arquivos**: corrigida a colocação de arquivos fora de suas pastas quando o arquivo compactado tem vários itens no nível superior;
- **Compactação de arquivos**: corrigida a falha ao compactar pastas com links quebrados ou links para pastas;
- **Substituir**: corrigido `Substituir`, que excluía uma pasta que contém o item copiado ou movido;
- **Links**: corrigido o fato de copiar e mesclar seguirem os links em vez de mantê-los, e de links quebrados não poderem ser copiados, movidos, renomeados ou excluídos;
- **Cancelamento**: corrigido o cancelamento, que não interrompia uma cópia no meio de um arquivo grande ou de uma mesclagem;
- **Recortar e colar**: corrigido o fato de itens recortados serem copiados em vez de movidos no Linux e no macOS;
- **Nomes de arquivos**: corrigida a leitura de barras invertidas nos nomes como separadores de caminho no Linux e no macOS;
- **Renomear**: corrigida a impossibilidade de mudar apenas maiúsculas e minúsculas de um nome, e a aceitação de nomes com separadores de caminho;
- **Itens movidos**: corrigido o fato de favoritos, tags, histórico e abas manterem os caminhos antigos;
- **Compartilhamentos SMB**: corrigida a falha ao mover para a lixeira em pastas de rede;
- **Pesquisa rápida**: corrigida a remoção de pontos, hifens, espaços e outros sinais da consulta;
- **Atualização de diretórios**: corrigido o fato de painéis com a mesma pasta pararem de atualizar quando um deles mudava de pasta, e a oscilação da contagem de itens e do estado dos links;
- **Unidades desconectadas**: corrigida a lista de arquivos antiga que permanecia na tela após desmontar ou ejetar uma unidade;
- **Painel ativo**: corrigido o clique na área vazia, que não ativava o painel;
- **Ícones personalizados**: corrigida a oscilação dos ícones no primeiro carregamento;
- **Unidades na barra lateral**: corrigido o fato de não abrirem em uma nova aba com o botão do meio;
- **Cursor de arrastar**: corrigido o cursor que ficava preso após arrastar rapidamente uma aba ou coluna;
- **Estado da janela**: corrigido o tamanho incorreto após tela cheia, maximização e encaixe, e o clique duplo no topo da janela que não a maximizava;
- **Compartilhamento LAN**: corrigido o fato de envios grandes serem mantidos na memória;
- **Temas (Linux)**: corrigida uma falha ao mudar o tema com a composição desativada;
- **Flatpak (Linux)**: corrigida uma falha ao iniciar e atualizado o ambiente GNOME obsoleto;
- **Datas**: corrigidas datas vazias quando a localidade do sistema é `C`;
- **Traduções**: corrigidos rótulos curtos incorretos em muitos idiomas;

---

## [2.2.0] - July 2026

**Resumo:** Integração da área de transferência do sistema com outros aplicativos, seleção por caixa, visualização dividida vinculada, gerenciamento de links, arquivos ZIP protegidos por senha, propriedades nativas no Windows, novas APIs para extensões, suporte ao hebraico e melhorias na navegação.

- [Novos recursos](#novos-recursos)
  - [Integração da área de transferência do sistema](#integração-da-área-de-transferência-do-sistema)
  - [Seleção por caixa](#seleção-por-caixa)
  - [Visualização dividida vinculada](#visualização-dividida-vinculada)
  - [Manipulação de links](#manipulação-de-links)
  - [Janela de Propriedades nativa](#janela-de-propriedades-nativa)
  - [Redimensionamento e reordenação de colunas na lista](#redimensionamento-e-reordenação-de-colunas-na-lista)
  - [Endereço Locais na raiz](#endereço-locais-na-raiz)
- [Extensões](#extensões)
  - [APIs e visualizações de extensões](#apis-e-visualizações-de-extensões)
- [Novas configurações](#novas-configurações)
- [Novos atalhos](#novos-atalhos)
- [Novos idiomas](#novos-idiomas)
- [Melhorias de UX](#melhorias-de-ux)
  - [Extração de arquivos](#extração-de-arquivos)
  - [Ordenação em grade](#ordenação-em-grade)
  - [Extensões shell](#extensões-shell)
  - [Memória da sessão](#memória-da-sessão)
  - [Desempenho do navegador](#desempenho-do-navegador)
  - [Página inicial e menus de contexto](#página-inicial-e-menus-de-contexto)
- [Melhorias na interface](#melhorias-na-interface)
- [Correções de bugs](#correções-de-bugs)

### Novos recursos

#### Integração da área de transferência do sistema

Copie e cole arquivos, pastas e imagens entre o Sigma File Manager e outros aplicativos pela área de transferência do sistema.

- **Transferência entre aplicativos**: copie ou recorte itens no SFM e cole-os em aplicativos como o Explorador de Arquivos, ou cole no navegador caminhos e arquivos copiados de outros aplicativos com `Ctrl+V`;
- **Colar imagens**: cole diretamente em uma pasta as imagens copiadas de navegadores e outros aplicativos;
- **Resolução de conflitos**: quando os itens colados já existem, escolha `Renomear` ou `Mesclar` e resolva cada conflito com Substituir, Ignorar, Manter ambos ou Aplicar a todos;
- **Barra da área de transferência**: exibe opcionalmente uma prévia das imagens e dos caminhos de arquivos copiados de outros aplicativos;

A visibilidade da barra pode ser controlada em `Configurações > Aparência da interface > Área de transferência`. Colar com `Ctrl+V` continua funcionando quando a barra está oculta.

![system-clipboard](./public/changelog/assets/2.2.0/system-clipboard.webp)

#### Seleção por caixa

Arraste em um espaço vazio no navegador para selecionar vários itens com um retângulo de seleção.

- **Modificadores**: mantenha `Ctrl` ou `Shift` para adicionar à seleção atual; mantenha `Alt` para inverter;
- **Seleção mais fácil**: aumente opcionalmente o espaçamento das listas e grades para ter mais espaço onde iniciar o arraste;

Ative em `Configurações > Geral > Visualização de arquivos > Ativar seleção por caixa`.

![box-selection](./public/changelog/assets/2.2.0/box-selection.webp)

#### Visualização dividida vinculada

O novo modo de visualização dividida `Vinculada` oferece um fluxo de trabalho em colunas mais simples: ao clicar em uma pasta no primeiro painel, seu conteúdo aparece no segundo.

O modo independente `Dividida` permanece inalterado. Escolha o modo na opção `Modo de visualização dividida` do menu do navegador ou ative e desative a visualização dividida com `Ctrl+S`.

O ícone do painel de informações também foi atualizado para diferenciá-lo melhor do ícone da visualização dividida.

![linked-split-view](./public/changelog/assets/2.2.0/linked-split-view.webp)

#### Manipulação de links

Crie e inspecione links do sistema de arquivos a partir do navegador.

- **Criar link**: crie links simbólicos, atalhos, links físicos e pontos de junção pelo menu de contexto (`Criar link`);
- **Colunas de links**: colunas opcionais na visualização em lista para Tipo, Links, Destino do link e Status do link (`Válido`, `Quebrado`, `Desconhecido`, `Não suportado`);
- **Comportamento ao abrir**: atalhos de diretórios e pastas com links simbólicos levam aos respectivos destinos; os demais destinos abrem com o aplicativo padrão;

![link-handling](./public/changelog/assets/2.2.0/link-handling.webp)

#### Janela de Propriedades nativa

No Windows, abra a caixa de diálogo nativa de propriedades do sistema para os itens selecionados pelo menu de contexto, pelo menu de ações, com `Alt+Enter` ou com `Alt` + clique duplo.

![native-properties](./public/changelog/assets/2.2.0/native-properties.webp)

#### Redimensionamento e reordenação de colunas na lista

As colunas da visualização em lista podem ser redimensionadas e reordenadas conforme o seu fluxo de trabalho.

- **Redimensionar**: arraste as bordas das colunas para alterar as larguras;
- **Ordem e visibilidade**: gerencie a ordem e a visibilidade no menu `Colunas` do cabeçalho da lista;
- **Opções de largura**: `Preencher largura disponível` e `Definir larguras mínimas`;

![list-column-resize](./public/changelog/assets/2.2.0/list-column-resize.webp)

#### Endereço Locais na raiz

O endereço raiz `Locais` mostra as unidades e os locais virtuais para que você alterne entre eles com mais rapidez.

- **Barra de endereços**: suba um nível a partir da raiz de uma unidade ou abra `Locais` pela barra ou pelo editor de endereços;
- **Favoritos e etiquetas**: `Locais` pode ser adicionado aos favoritos e receber etiquetas como qualquer outro diretório;
- **Visualização dividida**: especialmente útil para trocar unidades entre painéis sem sair do navegador;

![root-locations-address](./public/changelog/assets/2.2.0/root-locations-address.webp)

### Extensões

#### APIs e visualizações de extensões

As extensões ganham mais recursos de integração com o aplicativo e novos componentes de interface.

- **Binários locais**: configure as dependências das extensões pela instalação automática ou selecionando manualmente os binários locais (`Extensões > Dependências`);
- **Requisições HTTP**: as extensões podem fazer requisições HTTP aos servidores permitidos pelo manifesto;
- **Controle da visualização**: as extensões podem aplicar preferências de disposição e ordenação no navegador (com a permissão de visualização);
- **API da área de transferência**: extensões podem ler e escrever na área de transferência (com permissão);
- **Visualização em lista e detalhes**: novo padrão de interface para extensões com uma lista pesquisável e um painel de detalhes;

![extension-local-binaries](./public/changelog/assets/2.2.0/extension-local-binaries.webp)

![extension-dependency-config](./public/changelog/assets/2.2.0/extension-dependency-config.webp)

![extension-list-detail](./public/changelog/assets/2.2.0/extension-list-detail.webp)

![extension-http-api](./public/changelog/assets/2.2.0/extension-http-api.webp)

### Novas configurações

- **Ativar seleção por caixa**: arraste em espaço vazio para seleção múltipla;
  `Configurações > Geral > Visualização de arquivos > Ativar seleção por caixa`
- **Aumentar espaços na visualização de arquivos**: adiciona mais espaço às listas e grades para facilitar a seleção;
  `Configurações > Geral > Visualização de arquivos > Aumentar espaços na visualização de arquivos`
- **Manter a janela de Visualização rápida na memória**: mantém a Visualização rápida carregada para abrir instantaneamente (usa cerca de 200 MB);
  `Configurações > Geral > Desempenho > Manter a janela de Visualização rápida na memória`
- **Manter a janela de impressão na memória**: mantém a janela de Impressão carregada para abrir instantaneamente (usa cerca de 200 MB);
  `Configurações > Geral > Desempenho > Manter a janela de impressão na memória`
- **Barra da área de transferência para imagens externas**: mostra a barra da área de transferência para imagens copiadas em outros aplicativos;
  `Configurações > Aparência da interface > Área de transferência`
- **Barra da área de transferência para caminhos externos**: mostra a barra da área de transferência para caminhos de arquivos copiados em outros aplicativos;
  `Configurações > Aparência da interface > Área de transferência`
- **Tamanho dinâmico do painel de informações**: adapta automaticamente o tamanho do painel; para desativar esta opção, redimensione-o manualmente;
  `Configurações > Aparência da interface > Painel de informações > Tamanho dinâmico do painel de informações`
- **Mostrar imagem em tamanho completo na pré-visualização do painel de informações**: mostra imagens em resolução completa no painel de informações;
  `Configurações > Aparência da interface > Painel de informações > Mostrar imagem em tamanho completo na pré-visualização do painel de informações`
- **Silenciar a pré-visualização de vídeo por padrão**: silencia as pré-visualizações de vídeo do painel de informações ao navegar;
  `Configurações > Aparência da interface > Painel de informações > Silenciar a pré-visualização de vídeo por padrão`
- **Reproduzir automaticamente as pré-visualizações de vídeo**: reproduz automaticamente vídeos no painel de informações quando selecionados;
  `Configurações > Aparência da interface > Painel de informações > Reproduzir automaticamente as pré-visualizações de vídeo`

### Novos atalhos

- **Propriedades nativas** (`Alt+Enter`): abre a janela nativa de Propriedades para os itens selecionados no Windows;

### Novos idiomas

- **Hebraico** (`עברית`): tradução completa com suporte a interfaces da direita para a esquerda (`Configurações > Geral > Idioma`);

### Melhorias de UX

#### Extração de arquivos

A extração de arquivos ZIP agora oferece suporte a arquivos criptografados e nomes de arquivo em codificações diferentes de UTF-8.

- **ZIP protegido por senha**: informe a senha do arquivo quando a extração exigir;
- **Codificação de nomes de arquivo**: escolha a codificação em `Opções de extração do arquivo`; a detecção automática tem prioridade e os grupos de codificações regionais ficam disponíveis como alternativas;

![archive-extraction-options](./public/changelog/assets/2.2.0/archive-extraction-options.webp)

![archive-extraction-encoding](./public/changelog/assets/2.2.0/archive-extraction-encoding.webp)

#### Ordenação em grade

A visualização em grade agora tem seus próprios controles de ordenação no menu de opções do navegador.

- **Ordenar por**: Nome, Itens, Tamanho, Modificado, Criado, Etiquetas, Tipo, Links e Status do link;
- **Direção**: crescente ou decrescente, armazenada separadamente da ordenação da lista;

![grid-sorting](./public/changelog/assets/2.2.0/grid-sorting.webp)

#### Extensões shell

O menu de contexto pode carregar em `Extensões shell` as ações modernas do shell registradas por outros aplicativos.

![shell-extensions](./public/changelog/assets/2.2.0/shell-extensions.webp)

#### Memória da sessão

As posições de rolagem e as abas ativas são restauradas quando você volta a uma página ou painel durante a mesma sessão.

#### Desempenho do navegador

A navegação por pastas grandes e conteúdos de mídia ficou mais rápida e consome menos memória.

- **Carregamento inicial**: os diretórios são exibidos mais rapidamente na primeira abertura;
- **Carregamento de ícones**: ícones personalizados e do sistema aparecem com menos atraso;
- **Rolagem da lista**: rolagem mais suave da lista em diretórios grandes;
- **Pré-visualizações de mídia**: pré-visualizações de imagem, GIF e vídeo são mais responsivas e usam menos memória;
- **Indexação**: indexação da pesquisa global mais estável;

#### Página inicial e menus de contexto

- **Desconectar**: desconecte unidades de rede ou removíveis pelo menu de contexto quando houver suporte do sistema;
- **Fechar todos os duplicados**: a opção `Fechar todos os duplicados` do menu de abas agora fecha todos os caminhos duplicados no espaço de trabalho, não apenas os duplicados da aba atual;
- **Desmarcar com o botão direito**: clicar com o botão direito em uma área vazia do navegador desfaz a seleção atual antes de abrir o menu de contexto do plano de fundo;
- **Ações da página inicial**: os menus de contexto da página inicial fecham após a escolha de uma ação, `Abrir em nova aba` abre o navegador e as novas abas rolam até ficarem visíveis;
- **Área de arraste da janela**: nas barras de título no estilo Linux, a área de arraste se estende sobre os botões da barra de ferramentas para facilitar o movimento da janela;

![window-drag-region](./public/changelog/assets/2.2.0/window-drag-region.webp)

### Melhorias na interface

- **Indicador do painel ativo**: indicação mais clara do painel ativo na barra de status quando a visualização dividida está ativa;
- **Painel de informações redimensionável**: arraste para redimensionar a largura do painel de informações e a divisão entre a pré-visualização e os detalhes;
- **Painel de informações compacto**: disposição mais compacta das propriedades no painel de informações;
- **Ações do menu de contexto**: `Editar cartão` é mostrado como botão de ação, com botões de ação menores no geral;
- **Estilo do navegador**: melhorias na disposição adaptativa, no estado ativo das abas na visualização dividida e na visualização de extensões da paleta de comandos;
- **Disposição RTL**: alinhamento mais limpo para idiomas da direita para a esquerda;

![resizable-info-panel](./public/changelog/assets/2.2.0/resizable-info-panel.webp)

![compact-info-panel](./public/changelog/assets/2.2.0/compact-info-panel.webp)

### Correções de bugs

- **Pesquisa por digitação**: corrigido um problema que impedia a ativação da pesquisa rápida em layouts de teclado não latinos;
- **Carregamento de diretórios**: corrigida a reordenação das entradas após o término do carregamento de um diretório;
- **Ícones personalizados**: eliminado o atraso perceptível no carregamento de ícones personalizados;
- **Cartões da grade**: corrigida a mudança de tamanho dos cartões durante o carregamento;
- **Barra de rolagem da grade**: corrigido um problema que deixava a barra de rolagem oculta atrás dos cabeçalhos fixos;
- **Seleção rápida**: corrigido um problema que às vezes abria o arquivo durante a seleção rápida;
- **Atalho do terminal**: corrigido um problema que fazia `Alt+T` abrir o terminal no diretório atual em vez da entrada selecionada;
- **Abrir arquivos**: corrigida a abertura de arquivos a partir do diretório de trabalho errado;
- **Compartilhamentos SMB**: corrigido um problema que impedia a abertura de arquivos em compartilhamentos SMB;
- **Caminhos WSL**: corrigido o tratamento dos caminhos UNC do host WSL no Windows, incluindo `//wsl.localhost` como lista virtual de distribuições;
- **Gerenciador de arquivos padrão**: a opção continua disponível em instalações diretas do Windows; a versão da Microsoft Store agora a mostra como indisponível;
- **AppImage (Linux)**: corrigido `Could not create default EGL display: EGL_BAD_PARAMETER`;
- **Instalação de extensões (Linux)**: corrigidas falhas ao instalar extensões distribuídas em vários arquivos;
- **Detalhes da extensão**: corrigido o alinhamento da página de visão geral;
- **Retomada do dispositivo**: corrigido um problema que deixava o aplicativo preso no estado de carregamento após a retomada do dispositivo;
- **Notificações de atualização**: corrigidas as notificações de versões ainda não lançadas;
- **RTL**: corrigidos vários problemas na disposição da direita para a esquerda;
- **Traduções**: corrigidos textos de tradução ausentes ou incorretos;

---

## [2.1.0] - May 2026

**Resumo:** Melhorias de desempenho do navegador, geração de miniaturas, temas fornecidos por extensões, impressão, pré-visualizações de arquivos, novos atalhos, melhorias no editor de endereços, reformulação do centro de status e aperfeiçoamento das abas e da navegação.

- [Novos recursos](#novos-recursos)
  - [Impressão](#impressão)
  - [Soltar arquivos nas abas](#soltar-arquivos-nas-abas)
  - [Pré-visualização de arquivos no painel de informações](#pré-visualização-de-arquivos-no-painel-de-informações)
  - [Colunas da lista do navegador](#colunas-da-lista-do-navegador)
- [Extensões](#extensões)
  - [Temas do app a partir de extensões](#temas-do-app-a-partir-de-extensões)
  - [Temas de ícones a partir de extensões](#temas-de-ícones-a-partir-de-extensões)
- [Novas configurações](#novas-configurações)
- [Novos atalhos](#novos-atalhos)
- [Melhorias de UX](#melhorias-de-ux)
  - [Desempenho em diretórios grandes](#desempenho-em-diretórios-grandes)
  - [Pesquisa rápida](#pesquisa-rápida)
  - [Editor de endereço](#editor-de-endereço)
  - [Centro de status](#centro-de-status)
  - [Navegação e abas](#navegação-e-abas)
  - [Gerenciamento de atalhos](#gerenciamento-de-atalhos)
- [Melhorias na interface](#melhorias-na-interface)
- [Correções de bugs](#correções-de-bugs)

### Novos recursos

#### Impressão

Imprima arquivos selecionados diretamente do navegador pelo menu de contexto, menu de ações ou `Ctrl+O`.

- **Formatos suportados**: imagens, PDF, formatos de texto;
- **Saída rápida**: feche a visualização de impressão com `Escape`;

![printing](./public/changelog/assets/2.1.0/printing.webp)

#### Soltar arquivos nas abas

Arraste arquivos ou pastas para as abas para movê-los ou copiá-los para o diretório de outra aba.

- **Abas como destino**: as abas se tornam destinos de soltar ao arrastar arquivos no navegador;
- **Ativação ao passar o mouse**: mantenha o ponteiro sobre uma aba durante o arraste para ativá-la antes de soltar os itens;
- **Abas divididas**: os grupos de abas de diretórios mantêm o comportamento normal como destino sem alterar a estrutura da visualização dividida;

![file-drop-to-tabs](./public/changelog/assets/2.1.0/file-drop-to-tabs.webp)

#### Pré-visualização de arquivos no painel de informações

O painel de informações agora pode mostrar pré-visualizações de todos os tipos de arquivo compatíveis com a Visualização rápida, não apenas de imagens e vídeos.

- **Pré-visualizações de mídia**: as imagens usam miniaturas geradas, os vídeos e áudios incluem controles nativos, e os PDFs são exibidos diretamente no painel;
- **Pré-visualizações de texto**: os arquivos de texto mostram uma pré-visualização compacta do texto decodificado, com um limite seguro de tamanho;
- **Alternativas**: os arquivos e pastas não compatíveis continuam exibindo ícones genéricos;

![info-panel-file-preview](./public/changelog/assets/2.1.0/info-panel-file-preview.webp)

#### Colunas da lista do navegador

A visualização em lista oferece mais colunas opcionais e um controle mais preciso dos metadados exibidos.

- **Coluna Criado**: mostrar e ordenar por data de criação;
- **Coluna Etiquetas**: mostrar etiquetas diretamente na lista e adicionar, remover ou editar etiquetas pela coluna;

![navigator-list-columns](./public/changelog/assets/2.1.0/navigator-list-columns.webp)

### Extensões

#### Temas do app a partir de extensões

As extensões agora podem fornecer temas de cores completos para o aplicativo. Os temas instalados por extensões aparecem no seletor de temas.

#### Temas de ícones a partir de extensões

As extensões agora podem fornecer temas de ícones do navegador para pastas e arquivos.

- **Escolhas separadas**: escolha temas de ícones de pastas e arquivos independentemente em `Configurações > Aparência da interface > Tema de ícones`;
- **Temas integrados e de extensões**: use os temas de ícones padrão do sistema ou qualquer tema fornecido por uma extensão ativada;
- **Correspondência de temas**: os temas fornecidos podem definir ícones conforme a extensão ou o nome do arquivo, o nome da pasta e seu estado expandido;

### Novas configurações

- **Texto da aba ativa em negrito**: deixa o título da aba ativa em negrito (`Configurações > Abas > Aparência das abas > Texto da aba ativa em negrito`);

![bold-active-tab-text-setting](./public/changelog/assets/2.1.0/bold-active-tab-text-setting.webp)

### Novos atalhos

- **Alternar visualização dividida** (`Ctrl+S`): mostrar ou ocultar a visualização dividida no navegador;
- **Restaurar aba fechada** (`Ctrl+Shift+T`): restaurar o grupo de abas fechado mais recentemente;
- **Criar arquivo / diretório** (`Ctrl+Shift+M` / `Ctrl+Shift+N`): criar um novo arquivo ou diretório no diretório atual;
- **Imprimir arquivo selecionado** (`Ctrl+O`): imprimir o arquivo selecionado;
- **Abrir caminho copiado** (`Ctrl+Shift+V`): abrir um caminho válido da área de transferência;
- **Trocar páginas** (`Alt+1` - `Alt+5`): alternar entre Início, Navegador, Painel, Configurações e Extensões;
- **Navegar no histórico do diretório** (`Alt+Left` / `Alt+Right`): voltar ou avançar no histórico do navegador;
- **Navegar para o diretório pai** (`Alt+Up`): ir para o diretório pai;
- **Botões de histórico do mouse** (`Mouse Button 4` / `Mouse Button 5`): navegar para trás e para frente com os botões laterais do mouse;

![create-file-directory-shortcuts](./public/changelog/assets/2.1.0/create-file-directory-shortcuts.webp)

![navigator-shortcuts](./public/changelog/assets/2.1.0/navigator-shortcuts.webp)

### Melhorias de UX

#### Desempenho em diretórios grandes

A navegação, a pesquisa rápida e as pastas com muitos arquivos de mídia ficam mais responsivas e consomem menos memória.

- **Miniaturas geradas**: as miniaturas de imagens e vídeos são geradas em tamanhos menores, em vez de carregar o arquivo de mídia completo em cada cartão;
- **Imagens progressivas**: os cartões de imagem na grade podem mostrar uma miniatura borrada de baixa resolução antes que a miniatura final esteja pronta;
- **Cancelamento de miniaturas**: a geração de miniaturas pode ser cancelada quando a pasta ou as entradas visíveis mudam;
- **Desempenho de renderização**: entradas de diretórios grandes usam renderização mais eficiente e a Visualização rápida usa miniaturas geradas com uma lista virtual;

![low-res-image-thumbnail-preview](./public/changelog/assets/2.1.0/low-res-image-thumbnail-preview.webp)

#### Pesquisa rápida

A pesquisa rápida agora tem dois modos: passivo e ativo:

- **Modo passivo**: é ativado automaticamente quando você começa a digitar, filtra as entradas sem mover o foco para o campo de pesquisa e permite continuar navegando;
- **Modo ativo**: é ativado com `Ctrl+F`, move o foco para o campo de pesquisa e impede a navegação, mas permite controlar com mais precisão o texto digitado;

Outras alterações:

- **Digitar para filtrar**: digitar teclas alfanuméricas agora sempre inicia a pesquisa rápida (modo passivo) no painel ativo;
- **Navegação por teclado**: o primeiro item correspondente é selecionado automaticamente;
- **Painel flutuante**: o painel de pesquisa rápida está mais compacto e não encobre os itens do diretório;

![quick-search](./public/changelog/assets/2.1.0/quick-search.webp)

#### Editor de endereço

O editor de endereços agora funciona como uma ferramenta mais versátil para abrir caminhos.

- **Arquivos e diretórios**: abra arquivos e também diretórios pelo editor de endereços;
- **Caminhos frequentes**: mude para um modo voltado à abertura rápida dos caminhos usados com frequência;
- **Sugestões**: navegue por entradas de diretório, correspondências exatas, caminhos recentes, itens etiquetados, pastas do usuário e unidades do sistema;
- **Ações do teclado**: navegue para trás, para a frente ou para o diretório pai e mostre uma entrada na pasta que a contém;

![address-editor](./public/changelog/assets/2.1.0/address-editor.webp)

#### Centro de status

O centro de status agora é um controle compacto da barra de ferramentas que organiza as operações com mais clareza.

- **Contagem de operações ativas**: o botão da barra de ferramentas se expande para mostrar quantas operações estão em andamento;
- **Grupos de operações**: operações ativas e concluídas são separadas, com as concluídas em uma seção recolhível;
- **Cancelar tudo**: cancele operações ativas em paralelo pelo cabeçalho da seção;
- **Cartões de operações**: os cartões mostram com mais clareza o tipo e o status, como `Copiar | Sucesso` ou `Arquivo | Erro`;
- **Recuperação da área de transferência**: ao colar, a área de transferência é limpa assim que a operação entra na fila e restaurada se ela falhar;

![status-center](./public/changelog/assets/2.1.0/status-center.webp)

#### Navegação e abas

A navegação e o comportamento das abas ficam mais previsíveis.

- **Unidades da barra lateral**: clicar em uma unidade na barra lateral de navegação a abre na aba atual;
- **Diretório atual**: o segmento do endereço que corresponde ao diretório atual fica mais destacado e permite abrir o menu de contexto com o botão direito;
- **Abas fechadas**: as abas restauradas voltam à posição anterior, preservam caminhos renomeados e redirecionam para a página inicial se o caminho tiver sido excluído;
- **Disposição responsiva**: os botões de navegação da barra de ferramentas recolhem mais cedo, as barras de endereço da visualização dividida passam para uma segunda linha em painéis muito estreitos e as abas compactas mantêm uma altura consistente;

![nav-sidebar-drive-current-tab](./public/changelog/assets/2.1.0/nav-sidebar-drive-current-tab.webp)

![current-directory-address-bar](./public/changelog/assets/2.1.0/current-directory-address-bar.webp)

#### Gerenciamento de atalhos

O editor de atalhos agora permite gerenciar conflitos e personalizações com mais clareza.

- **Vários atalhos**: atribua vários atalhos a uma ação;
- **Atalhos não atribuídos**: remova a atribuição de atalhos;
- **Substituição em caso de conflito**: substitua um atalho em conflito diretamente no aviso;
- **Menu da lista de atalhos**: gerencie atalhos por um menu de contexto na lista de atalhos;

![shortcut-editor](./public/changelog/assets/2.1.0/shortcut-editor.webp)

#### Arrastar e soltar

Agora é possível iniciar o arraste para outro aplicativo mesmo alternando entre janelas com `Alt+Tab`; não é mais necessário mover o ponteiro para fora da janela.

### Melhorias na interface

- **Anel de seleção**: melhoradas a opacidade e a distância do anel de seleção, o estilo do cabeçalho do painel e a indicação de foco pelo teclado;
- **Barra de abas**: melhorados os estilos da barra de abas e a legibilidade da aba ativa;
- **Seleção de tema**: melhorada a aparência do seletor de temas;
- **Acesso rápido**: refinado o estilo do painel de acesso rápido;
- **Tela de inicialização**: adicionada uma tela de abertura durante a inicialização do aplicativo;
- **Visibilidade dos painéis flutuantes**: melhorada a visibilidade dos elementos translúcidos;
- **Dicas**: adicionadas dicas a mais botões da barra de ferramentas;
- **Traduções**: melhorados os textos em japonês e vietnamita e reorganizada a estrutura dos idiomas;

![selection-ring](./public/changelog/assets/2.1.0/selection-ring.webp)

![tab-bar-styles](./public/changelog/assets/2.1.0/tab-bar-styles.webp)

![narrow-window-layout](./public/changelog/assets/2.1.0/narrow-window-layout.webp)

### Correções de bugs

- **Unidades mapeadas**: corrigido o arraste de arquivos de unidades de rede mapeadas para outros aplicativos;
- **Rolagem por teclado**: corrigido um problema que deixava a primeira linha oculta atrás do cabeçalho fixo;
- **Congelamento na inicialização**: corrigidos congelamentos raros de vários minutos no Windows, causados por chamadas síncronas lentas ao sistema durante a inicialização e a verificação de atualizações;
- **Extração de arquivos**: preservadas as permissões de arquivo do Unix durante a extração;
- **HTTP de extensões**: restaurado o tratamento permanente de respostas diferentes de 2xx, e as esperas entre novas tentativas agora podem ser canceladas;
- **Paleta de comandos**: corrigido o botão da barra de ferramentas quando seu atalho era personalizado;
- **Seleção por intervalo na grade**: corrigido um problema que selecionava entradas fora do intervalo indicado;
- **Menus de contexto**: corrigidos os menus do item selecionado e do diretório atual que permaneciam abertos após a escolha de uma ação;
- **Registro de atalhos**: corrigidos erros de registro após o recarregamento da janela;
- **Aplicação de tema**: corrigido um problema que impedia a aplicação dos temas selecionados em todas as janelas;
- **Movimentações no macOS**: corrigido o tratamento de movimentações entre volumes e ativado o uso de pacotes de aplicativos como destino;
- **Gerenciador de arquivos padrão**: a restauração do registro do Windows ficou mais segura quando a ativação do gerenciador de arquivos padrão falha ou quando os valores anteriores do sistema são recuperados;

![keyboard-scroll-floating-header](./public/changelog/assets/2.1.0/keyboard-scroll-floating-header.webp)

---

## [2.0.0-beta.3] - April 2026

**Resumo:** Sistema de extensões com marketplace, compartilhamento de arquivos em rede local, menu de acesso rápido, arquivos zip, unidades WSL, edição de etiquetas, melhorias na visualização rápida e pesquisa, melhorias nos efeitos visuais e muitas melhorias de UX e estabilidade.

- [Novos recursos](#novos-recursos)
  - [Sistema de extensões](#sistema-de-extensões)
  - [Gerenciador de arquivos padrão](#gerenciador-de-arquivos-padrão)
  - [Compartilhamento em rede local](#compartilhamento-em-rede-local)
  - [Menu de acesso rápido](#menu-de-acesso-rápido)
  - [Arquivos Zip](#arquivos-zip)
  - [Detecção de unidades WSL](#detecção-de-unidades-wsl)
  - [Edição de etiquetas](#edição-de-etiquetas)
  - [Atualizações integradas](#atualizações-integradas)
  - [Copiar caminho](#copiar-caminho)
  - [Fechar abas duplicadas](#fechar-abas-duplicadas)
  - [Menus de contexto Home e Painel](#menus-de-contexto-home-e-painel)
  - [Modo de mesclagem dos efeitos visuais](#modo-de-mesclagem-dos-efeitos-visuais)
- [Novas configurações](#novas-configurações)
- [Novos atalhos](#novos-atalhos)
- [Novos idiomas](#novos-idiomas)
- [Melhorias de UX](#melhorias-de-ux)
  - [Melhorias na visualização rápida](#melhorias-na-visualização-rápida)
  - [Melhorias na pesquisa rápida](#melhorias-na-pesquisa-rápida)
  - [Operações de arquivos](#operações-de-arquivos)
  - [Efeitos visuais](#efeitos-visuais)
- [Melhorias na interface](#melhorias-na-interface)
- [Correções de bugs](#correções-de-bugs)

### Novos recursos

#### Sistema de extensões

Sistema completo de extensões com marketplace aberto.

- **Marketplace**: navegue, instale e gerencie extensões do marketplace;
- **Instalação local**: você pode instalar extensões de uma pasta local;
- **Paleta de comandos**: nova forma de ativar comandos do aplicativo e das extensões;
- **Capacidades**: extensões podem registrar atalhos locais e globais, itens do menu de contexto, configurações, páginas inteiras e comandos;
- **Versionamento**: você pode instalar diferentes versões de extensões e ativar a atualização automática;
- **Localização**: extensões podem fornecer traduções para diferentes idiomas;
- **Gerenciamento de binários**: extensões podem usar binários (ffmpeg, deno, node, yt-dlp, 7z e qualquer outro binário existente);
- **Execução isolada**: extensões são executadas em sandboxes ESM isoladas com permissões granulares;

#### Gerenciador de arquivos padrão

Agora você pode definir o SFM como gerenciador de arquivos padrão no Windows (`Configurações > Experimental`). Quando esta configuração está ativada, a maioria das ações do sistema em arquivos será direcionada para o SFM:

- Ícone do aplicativo Explorador de Arquivos;
- Atalho `Ctrl+E`;
- Revelar arquivo na pasta;
- Mostrar downloads (quando você baixa um arquivo no navegador);
- Comandos do terminal: "start {path}", "code {path}", etc.
- E mais;

Visualizações nativas do sistema como "Lixeira", "Painel de Controle" e outros programas profundamente integrados são delegados ao Explorador de Arquivos nativo.

#### Compartilhamento em rede local

Compartilhe e transmita arquivos e diretórios pela sua rede local diretamente do aplicativo.

Acesse o compartilhamento em rede local pelo botão da barra de ferramentas no navegador ou pelo menu de contexto em qualquer arquivo ou diretório. Quando um compartilhamento está ativo, um código QR e URLs compartilháveis são exibidos. Dois modos estão disponíveis:

- **Transmissão**: transmita arquivos e diretórios para qualquer dispositivo na sua rede via um navegador web;
- **FTP**: compartilhe arquivos via FTP para acesso direto de outros aplicativos. Você pode tanto baixar quanto enviar arquivos de e para o computador a partir de outro dispositivo;

#### Menu de acesso rápido

O botão "Painel" na barra lateral agora funciona como um menu de acesso rápido. Ao passar o mouse sobre ele, um painel se abre mostrando seus Favoritos e itens Etiquetados.

Todos os itens no painel são entradas reais de diretório — você pode arrastar e soltar itens para dentro e para fora, abrir menus de contexto com o clique direito e executar qualquer operação padrão de arquivos.

Pode ser desativado em `Configurações > Aparência da interface > Abrir painel de acesso rápido ao passar o mouse`.

#### Arquivos Zip

Comprima e extraia arquivos zip diretamente do menu de ações do navegador de arquivos:

- **Extrair**: extraia um arquivo `.zip` para o diretório atual ou para uma pasta nomeada;
- **Comprimir**: comprima arquivos e diretórios selecionados em um arquivo `.zip`;

#### Detecção de unidades WSL

No Windows, o aplicativo agora detecta automaticamente as distribuições WSL instaladas e exibe suas unidades no navegador, permitindo que você navegue pelos sistemas de arquivos WSL nativamente.

#### Edição de etiquetas

Agora você pode editar nomes e cores das etiquetas. Abra o seletor de etiquetas em qualquer arquivo ou diretório para renomear etiquetas, alterar sua cor ou excluí-las.

#### Atualizações integradas

Agora você pode baixar e instalar atualizações diretamente da notificação de atualização sem sair do aplicativo.

#### Copiar caminho

Adicionada a opção "Copiar caminho" ao menu de contexto de arquivos e diretórios.

#### Fechar abas duplicadas

Adicionada a capacidade de fechar abas duplicadas na barra de abas, removendo todas as abas que apontam para o mesmo diretório.

#### Menus de contexto Home e Painel

Os itens na página inicial e no painel agora têm menus de contexto completos, correspondendo à funcionalidade disponível no navegador.

### Novas configurações

- **Mostrar banner de mídia da home**: mostrar ou ocultar o banner de mídia da página inicial (`Configurações > Aparência da interface > Banner de mídia da página inicial`);
- **Atraso das dicas**: configurar o atraso antes do aparecimento das dicas (`Configurações > Aparência da interface > Dicas`);
- **Tempo relativo**: exibir timestamps recentes em formato relativo, ex. "5 min atrás" (`Configurações > Geral > Data / hora`);
- **Formato de data e hora**: configurar formato do mês, formato regional, relógio de 12 horas, segundos e milissegundos (`Configurações > Geral > Data / hora`);
- **Desfoque do fundo dos diálogos**: definir a intensidade do desfoque para o fundo dos diálogos (`Configurações > Aparência da interface > Configurações de estilo`);
- **Filtros de brilho e contraste**: ajustar os filtros de estilo de brilho e contraste para a interface do aplicativo (`Configurações > Aparência da interface > Configurações de estilo`);
- **Brilho da mídia de sobreposição**: ajustar o brilho da mídia de sobreposição dos efeitos visuais (`Configurações > Aparência da interface > Efeitos visuais`);
- **Modo de mesclagem dos efeitos visuais**: ajustar o modo de mesclagem para efeitos visuais, permitindo escolher como a mídia de fundo se mescla com a interface do aplicativo (`Configurações > Aparência da interface > Efeitos visuais`);
- **Pausar vídeo de fundo**: pausar o banner da home e o vídeo de fundo quando o aplicativo está inativo ou minimizado (`Configurações > Aparência da interface > Efeitos visuais`);
- **Gerenciador de arquivos padrão**: definir Sigma File Manager como o explorador de arquivos padrão no Windows (`Configurações > Experimental`);
- **Iniciar no login do sistema**: iniciar automaticamente o aplicativo quando você faz login no seu sistema (`Configurações > Geral > Comportamento na inicialização`);

### Novos atalhos

- **Copiar caminho do diretório atual** (`Ctrl+Shift+C`): copiar o caminho do diretório atual para a área de transferência;
- **Recarregar o diretório atual** (`F5`): atualizar a lista de arquivos do navegador;
- **Aumentar / diminuir zoom** (`Ctrl+=` / `Ctrl+-`): aumentar ou diminuir o zoom da interface;
- **Tela cheia** (`F11`): alternar o modo de tela cheia;

### Novos idiomas

- **Hindi**;
- **Urdu**;

### Melhorias de UX

#### Melhorias na visualização rápida

- **Navegação de mídia**: navegue entre os arquivos no diretório atual sem fechar a visualização rápida;
- **Pré-visualização de arquivos de texto**: pré-visualização melhorada de arquivos de texto com detecção correta de codificação, edição em linha e renderização de markdown;

#### Melhorias na pesquisa rápida

- **Todas as propriedades**: pesquise por qualquer propriedade do arquivo — nome, tamanho, contagem de itens, modificado, criado, acessado, caminho ou tipo MIME (ex. `modified: today`, `mime: image`);
- **Intervalos de tamanho**: filtre por tamanho usando comparações e intervalos (ex. `size: >=2mb`, `size: 1mb..10mb`);

#### Operações de arquivos

- **Segurança na resolução de conflitos**: melhorada a segurança dos arquivos na janela de resolução de conflitos para prevenir perda acidental de dados;
- **Colagem de uso único**: itens copiados só podem ser colados uma vez, prevenindo colagens duplicadas acidentais;
- **Copiar texto**: permite copiar texto da interface com `Ctrl+C` quando nenhum arquivo está selecionado;

#### Efeitos visuais

- **Gerenciador de fundo**: adicionado gerenciador de fundo na página de configurações para personalização centralizada do fundo;
- **Redefinição dos efeitos de fundo**: adicionado um botão de redefinição para as configurações de efeitos de fundo;

#### Outro

- **Redução do tamanho do aplicativo**: reduzido o tamanho do pacote do aplicativo excluindo fundos integrados de alta resolução e usando pré-visualizações comprimidas no editor do banner de mídia;
- **Pesquisa global**: exibição de um botão "mostrar configurações" no estado vazio e aumento da profundidade de pesquisa padrão;
- **Atalhos do Windows**: arquivos `.lnk` agora abrem seu destino no navegador em vez de serem executados externamente;
- **Painel**: melhorado o layout da seção de etiquetas;
- **Menu de contexto da barra de endereços**: adicionado menu de contexto aos itens da barra de endereços;
- **Menu de contexto do navegador**: mostrar menu de contexto ao clicar em uma área vazia no navegador;
- **Abrir em nova aba**: abrir diretórios em uma nova aba com o clique do botão do meio do mouse;
- **Rolagem das abas**: novas abas adicionadas rolam automaticamente para ficarem visíveis;
- **Foco dos menus**: os menus não retornam mais o foco para o botão de ativação quando são fechados com um clique externo;
- **Fechar pesquisa**: fechar a pesquisa global com `Escape`;
- **Inicialização mais rápida**: melhoria ligeira na velocidade de inicialização do aplicativo pré-carregando as configurações em Rust;
- **Diretórios do usuário**: adicionada a capacidade de adicionar e remover diretórios do usuário na página inicial;
- **Limites das listas**: diminuídos os limites para entradas frequentes e de histórico para melhorar o desempenho;

### Melhorias na interface

- **Ícones da barra de ferramentas**: cores unificadas dos ícones da barra de ferramentas em todo o aplicativo;
- **Animações dos cartões**: adicionados efeitos de escalonamento e aparecimento gradual aos cartões;
- **Tema claro**: melhoradas as cores e o contraste do tema claro;
- **Estabilidade na inicialização**: melhorada a estabilidade visual durante a inicialização do aplicativo para reduzir a cintilação;
- **Notificações**: melhorado o design das notificações para maior consistência;
- **Rolagem automática das abas**: rolagem automática da aba selecionada para ficar visível ao abrir a página do navegador;
- **Rótulos do caminho raiz**: normalizados os rótulos do caminho raiz nas abas e no painel de informações;
- **Traduções**: melhoradas as traduções em todo o aplicativo;

### Correções de bugs

- Corrigido o congelamento da interface ao copiar ou mover muitos itens; adicionado progresso das operações de arquivos ao centro de estado;
- Corrigido o congelamento da interface ao excluir muitos itens; adicionado progresso da exclusão ao centro de estado;
- Corrigido o menu de contexto na visualização em grade que não abria para o diretório atual quando outro item já tinha um menu aberto;
- Corrigido o painel de informações que não exibia todas as informações do diretório atual;
- Corrigidos os atalhos do aplicativo sendo registrados na janela de visualização rápida em vez de apenas na janela principal;
- Corrigido o tratamento de arquivos arrastados de navegadores web;
- Corrigidos os nomes de arquivos de URLs externos soltos que não mantinham segmentos válidos;
- Corrigido o banner da home sendo arrastável;
- Corrigido o cache de ícones do sistema não sendo indexado por caminho de arquivo, causando ícones incorretos;
- Corrigidas entradas raiz do Windows inacessíveis aparecendo no navegador;
- Corrigidos atalhos personalizados não identificados em alguns layouts de teclado;
- Corrigidas conexões SSHFS no Linux;
- Corrigida a barra de endereços criando entradas duplicadas no histórico ao clicar no breadcrumb;
- Corrigidos os resultados da pesquisa global não respondendo à navegação por teclado;
- Corrigidos os resultados da pesquisa global não abrindo ao clicar;
- Corrigido o status da pesquisa global não sincronizando após a indexação incremental;
- Corrigido o arrastar e soltar de arquivos para fora não funcionando em alguns aplicativos;
- Corrigido o design inconsistente dos emblemas de atalhos em todo o aplicativo;
- Corrigida a visibilidade das colunas do navegador em painéis estreitos;

---

## [2.0.0-beta.2] - February 2026

**Resumo:** Atalhos globais, novas configurações, novos recursos, filtragem de arquivos melhorada, barra de endereços melhorada, melhorias no banner da home e correções de bugs.

### Atalhos globais

Agora você pode usar atalhos de teclado para interagir com o aplicativo mesmo quando ele não está em foco.

Atalhos adicionados:

- `Win+Shift+E` para mostrar e focar a janela do aplicativo;

### Novas configurações

Adicionada configuração para escolher o que acontece quando a última aba é fechada.

![Configuração fechar última aba](./public/changelog/assets/beta-2/setting-close-last-tab.png)

### Novos recursos

Adicionados novos recursos em pré-visualização:

- Locais de rede: permite conectar um local de rede (SSHFS (SSH) / NFS / SMB / CIFS);
- [Linux] Montagem de unidades: permite desmontar locais;

### Filtro de arquivos

O filtro de arquivos foi melhorado:
- Agora quando você muda de diretório, ele limpa e fecha automaticamente;
- O recurso "filtrar ao digitar" é ativado no painel selecionado, não no primeiro;

### Barra de endereços

- Design melhorado e lógica de auto-completar;
- Os divisores do caminho agora são menus suspensos que fornecem navegação rápida para qualquer diretório pai;

![Menus dos divisores](./public/changelog/assets/beta-2/divider-menus.png)

### Banner da home / Efeitos de fundo

- Design melhorado do editor de banner de mídia:
  - O menu de opções do banner de mídia agora abre para baixo para evitar obscurecer a visualização;
  - Agora você pode clicar fora para fechar o editor de posição do fundo;
  - Campo de URL movido acima dos fundos personalizados;
- Imagens/vídeos personalizados podem ser usados nos efeitos visuais de fundo;
- Removidas algumas imagens padrão do banner de mídia;
- Adicionada nova imagem de banner "Exile by Aleksey Hoffman";

### Melhorias de UX

- O aplicativo restaura a posição anterior da janela ao iniciar;
- A aba atual agora pode ser fechada com o atalho `Ctrl+W` ou clique do botão do meio do mouse;
- Aumentado o tamanho dos ícones de arquivos na visualização em grade;

### Correções de bugs

- Corrigido o movimento de arquivos entre abas que às vezes os movia para o local errado;
- Corrigido o navegador que às vezes mostrava ícones de sistema errados para diretórios;
- Corrigida a criação de múltiplas instâncias do aplicativo e da bandeja do sistema;
- Corrigido o menu de extensões shell que buscava dados periodicamente, forçando a lista a rolar para o topo o tempo todo;

## [2.0.0-beta.1] - February 2026

**Resumo:** Grandes melhorias de usabilidade e design incluindo navegação por teclado, novos atalhos, abertura no terminal, atualização automática de diretórios, arrastar e soltar e melhorias na pesquisa e nas visualizações em lista.

### Navegação por teclado

Navegue pelos arquivos usando o teclado com suporte completo para layouts em grade e lista e visualização dividida.

- Teclas de seta para navegação espacial na visualização em grade e navegação sequencial na visualização em lista;
- Enter para abrir o diretório ou arquivo selecionado, Backspace para voltar;
- Ctrl+Esquerda / Ctrl+Direita para alternar o foco entre os painéis da visualização dividida;
- Ctrl+T para abrir o diretório atual em uma nova aba;
- Todos os atalhos de navegação são personalizáveis em Configurações > Atalhos;

### Atualização automática de diretórios

A visualização do navegador atualiza automaticamente quando arquivos são criados, excluídos, renomeados ou modificados no diretório atual.

- Os tamanhos dos arquivos atualizam automaticamente quando alterados por aplicativos externos;
- Monitoramento eficiente do sistema de arquivos com debouncing para evitar atualizações excessivas;
- Atualizações inteligentes baseadas em diferenças que só alteram itens afetados, preservando a posição de rolagem e a seleção;

### Arrastar e soltar

<video width="100%" mute autoplay loop controls src="./public/changelog/assets/beta-1/drag-and-drop.mp4"></video>

Agora você pode arrastar arquivos e pastas para copiá-los/movê-los facilmente. Arraste entre painéis, de ou para listas de resultados de pesquisa, de ou para aplicativos externos.

### Conflitos de cópia

Adicionada janela modal para fácil resolução de conflitos de cópia/movimentação.

### Atualização automática

Adicionada verificação automática de atualizações (pode ser controlada nas configurações).

### Editor de mídia do banner da home

Adicionado editor para personalização do banner da página inicial. Agora você pode enviar imagens e vídeos personalizados (são suportados tanto arquivos locais quanto URLs remotos)

### Melhorias na visualização em lista

- Design melhorado e corrigidos pequenos incômodos;
- Adicionada personalização da visibilidade das colunas: escolha quais colunas exibir;
- Adicionada ordenação por colunas: clique nos cabeçalhos das colunas para ordenar as entradas;
- O layout padrão do navegador foi alterado para visualização em lista;

### Melhorias na pesquisa global

- Layout e design atualizados com suporte para arrastar e soltar;
- A pesquisa agora está disponível enquanto as unidades ainda estão sendo indexadas;

### Abrir no terminal

Abra diretórios no seu terminal preferido diretamente do menu de contexto.

- Detecção automática de terminais instalados no Windows, macOS e Linux;
- O Windows Terminal mostra todos os perfis de shell configurados com ícones dos executáveis;
- O terminal padrão do Linux é auto-detectado e mostrado primeiro;
- Inclui modos normal e administrador/elevado;
- Atalho padrão: Alt+T;

### Localização

- Adicionado idioma esloveno (graças a: @anderlli0053);

### Melhorias de UI / UX

- Adicionado seletor de fontes: escolha a fonte da interface entre as fontes do sistema instaladas;
- Adicionado menu "Criar novo" para criar rapidamente arquivos ou diretórios;
- Exibição de uma visualização de estado vazio ao navegar para diretórios vazios;
- A barra de status mostra o total de itens com contagem oculta quando a lista está filtrada;
- Itens recém-criados, copiados e movidos rolam automaticamente para ficarem visíveis;
- Barra de ferramentas da área de transferência exibida uma vez abaixo dos painéis em vez de em cada painel;
- Design simplificado da janela de renomeação;
- Ícones responsivos da barra de ferramentas que se recolhem em um menu suspenso em janelas pequenas;
- Removida a aba "Navegação" vazia das configurações;
- Renomear um diretório agora atualiza seu caminho em todas as abas, espaços de trabalho, favoritos, etiquetas, histórico e itens frequentes;
- Excluir um arquivo ou diretório agora o remove de todas as listas armazenadas e navega as abas afetadas para a home;
- Caminhos inexistentes nos favoritos, etiquetas, histórico e itens frequentes agora são limpos automaticamente na inicialização;

### Correções de bugs

- Corrigido o status de indexação da pesquisa global não atualizando em tempo real;
- Corrigido o painel da visualização dividida não atualizando quando seu diretório é excluído ou renomeado do outro painel;
- Corrigidas as abas carregando com erro quando seu caminho armazenado não existe mais;
- Corrigidos os ícones do sistema mostrando o mesmo ícone para todos os arquivos do mesmo tipo em vez de ícones únicos por arquivo;
- Corrigidos os atalhos de teclado não funcionando no segundo painel da visualização dividida;
- Corrigidos os atalhos de teclado parando de funcionar após a navegação entre páginas;
- Corrigido vazamento de memória com ouvintes de tecla do filtro não limpos na desmontagem;
- Linux: adicionado suporte para recuperação do aplicativo padrão no menu "abrir com";

---

## [2.0.0-alpha.6] - January 2026

**Resumo:** Janela de Novidades, Visualização rápida, melhorias no menu de contexto e novas configurações.

### Janela de Novidades

Uma janela de registro de alterações que mostra novos recursos e melhorias para cada versão.

- Aparece automaticamente após atualizações (pode ser desativado);
- Navegue por todas as versões;
- Veja descrições detalhadas e capturas de tela para cada recurso;

### Visualização rápida

Pré-visualize arquivos sem abri-los completamente usando uma janela de pré-visualização leve.

- Pressione `Espaço` ou a opção "Visualização rápida" no menu de contexto para visualizar rapidamente os arquivos;
- Feche instantaneamente com `Espaço` ou `Escape`.
- Suporta imagens, vídeos, áudio, arquivos de texto, PDFs e mais;

<video width="100%" mute autoplay loop controls src="./public/changelog/assets/alpha-6/quick-view.mp4"></video>

### Cálculo do tamanho dos diretórios

- O tamanho dos diretórios agora é calculado automaticamente;
- Você pode ver o tamanho total de todos os diretórios, incluindo todos os subdiretórios e arquivos, assim que abrir qualquer diretório;

![Abrir com](./public/changelog/assets/alpha-6/size.png)

### Novas opções do menu de contexto

#### Abrir com

- Escolha qual aplicativo usar para abrir um arquivo;
- Configure predefinições personalizadas para abrir arquivos em aplicativos com parâmetros;
- Visualize todos os aplicativos compatíveis para qualquer tipo de arquivo;
- Defina aplicativos padrão para tipos de arquivos específicos;

![Abrir com](./public/changelog/assets/alpha-6/open-with.png)

#### Extensões do shell

- Acesse itens do menu de contexto do shell do Windows;
- Acesse extensões do shell de terceiros (7-Zip, Git, etc.);

![Extensões do shell](./public/changelog/assets/alpha-6/shell-extensions.png)

### Novas configurações

#### Detecção de unidades

- Foca o aplicativo quando dispositivos removíveis são conectados (pode ser desativado);
- Controle o comportamento de abertura automática do Explorador do Windows para unidades removíveis;

#### Filtrar ao digitar

Comece a digitar em qualquer lugar no navegador para filtrar instantaneamente os itens no diretório atual;

#### Atalho de pesquisa nas configurações

Novo atalho de teclado para acesso rápido à pesquisa nas configurações;

#### Dados estatísticos do usuário

- Adicionada seção de configurações de estatísticas;
- Na página do painel você pode ver, navegar, limpar o histórico, favoritos e itens usados com frequência;

### Melhorias na pesquisa

Pesquisa global melhorada com um sistema híbrido indexado + direto para resultados mais confiáveis e atualizados.

- As pesquisas agora levam consistentemente menos de 1 segundo (~1 TB de unidade cheia), não importa onde os arquivos estejam nas suas unidades;
- Quando você pesquisa nos seus "caminhos prioritários" (os que você abre com frequência), obtém resultados instantaneamente e encontra os arquivos mesmo que tenham acabado de ser criados e ainda não tenham sido indexados.

#### Os caminhos prioritários incluem:
- Diretórios do usuário: Downloads, Documentos, Área de Trabalho, Imagens, Vídeos, Música;
- Favoritos;
- Abertos recentemente;
- Usados com frequência;
- Etiquetados;

---

## [2.0.0-alpha.5] - January 2026

**Resumo:** Operações de arquivos, pesquisa global e personalização de atalhos.

### Pesquisa global

Pesquisa poderosa em todo o disco que indexa e pesquisa arquivos em todas as suas unidades. Inclui correspondência aproximada para encontrar arquivos mesmo com erros de digitação, re-indexação automática periódica, indexação prioritária para diretórios usados com frequência e varredura paralela opcional para indexação mais rápida.

![Pesquisa global](./public/changelog/assets/alpha-5/search.png)

### Operações de arquivos

Suporte completo a operações de arquivos com funcionalidades de copiar, mover e excluir incluindo rastreamento de progresso. Inclui também renomeação de arquivos e pastas no local.

### Editor de atalhos

Personalize todos os atalhos de teclado no aplicativo. Visualize as associações atuais, detecte conflitos e restaure os padrões.

### Melhorias no navegador

Adicionada opção para exibir ícones nativos do sistema para arquivos e diretórios em vez de glifos minimalistas. As abas de navegação das configurações agora ficam fixas no topo da página durante a rolagem.

---

## [2.0.0-alpha.4] - January 2026

**Resumo:** Página inicial, efeitos visuais e opções de personalização do usuário.

### Página inicial

Uma bela página inicial com um banner de mídia animado, lista de unidades e acesso rápido a diretórios comuns do usuário como Documentos, Downloads, Imagens e mais.

### Efeitos visuais

Seção de efeitos visuais personalizáveis nas configurações que adiciona desfoque, opacidade e efeitos de ruído ao fundo do aplicativo. Suporta configurações diferentes para cada página.

### Editor de diretórios do usuário

Personalize seus cartões de diretórios do usuário com títulos, ícones e caminhos personalizados. Personalize a aparência dos seus diretórios de acesso rápido na página inicial.

### Editor de posição do banner

Ajuste com precisão a posição dos fundos do banner da página inicial. Ajuste zoom, posicionamento horizontal e vertical para o visual perfeito.

### Melhorias nas configurações

- A pesquisa nas configurações agora funciona em qualquer idioma, não apenas no atual;
- O aplicativo restaura a última aba de configurações visitada ao recarregar em vez de abrir a primeira toda vez;

---

## [2.0.0-alpha.3] - December 2025

**Resumo:** Visualização do navegador com abas, espaços de trabalho e um novo sistema de design.

### Visualização do navegador

A experiência principal de navegação de arquivos com um sistema moderno de abas com suporte a espaços de trabalho, um novo design da barra de ferramentas da janela com controles integrados e navegação de painel duplo para gerenciamento eficiente de arquivos.

### Miniaturas de vídeo

Adicionadas miniaturas de pré-visualização para arquivos de vídeo no navegador.

### Migração do sistema de design

Migração do aplicativo de Vuetify para Sigma-UI para um design mais espaçoso e moderno com melhor qualidade de código.

---

## [2.0.0-alpha.1] - January 2024

**Resumo:** Reescrita completa usando tecnologias modernas.

### Migração Tauri

Sigma File Manager v2 foi reconstruído do zero usando Vue 3 Composition API, TypeScript e Tauri v2. O tamanho de instalação do aplicativo foi reduzido de 153 MB para apenas 4 MB no Windows. O tamanho do aplicativo instalado foi reduzido de 419 MB para 12 MB.

### Painéis redimensionáveis

Adicionado recurso de painéis redimensionáveis que permite dividir a visualização do navegador ao meio e trabalhar com 2 diretórios lado a lado.

### Recursos iniciais

Navegação básica de arquivos com listagem de diretórios, gerenciamento de janela com controles de minimizar, maximizar e fechar, e uma estrutura inicial da página de configurações.
