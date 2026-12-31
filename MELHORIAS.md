# PeDeeFe: lista de melhorias

A lista de pedidos de melhorias. A ronda de 31/12 juntou pela sétima vez o código original
(PdfCraft de 30/12, versão 0.24.0); as de 22/12, 11/12, 03/12, 23/11 e 7/11 já o tinham feito. A versão de teste publicada instala-se por
cima da anterior (Ajuda › Procurar atualizações, ou o aviso ao abrir).

## Por fazer

1. **Voltar a pôr o que a junção de 03/12 deixou para trás.** O PdfCraft refez a vista das
   páginas, as teclas e as janelas sobre uma biblioteca nova (craft-libs), e estas partes do
   PeDeeFe ainda não foram refeitas por cima dela:
   - página única a rolar por todas as páginas;
   - Espaço / Shift+Espaço e Page Down / Page Up a saltar para o topo da página seguinte/anterior;
   - deslocamento com o botão do meio que fica preso e anda em todas as direções;
   - arrastar um separador para fora para abrir outra janela (há a vista dividida do PdfCraft).
2. **Aparência: o tema chamado "ArtCraft"** em Preferências › Aparência vem da biblioteca do
   PdfCraft; mudar-lhe o nome precisa de uma alteração nessa biblioteca.

## Feito a 31/12 (sétima junção com o PdfCraft original)

1. **"Não consigo abrir nenhum PDF" (recorrente).** Quando o PeDeeFe já está aberto, abrir um
   PDF (duplo clique, Outlook) entrega o ficheiro à janela que já existe. Se essa janela tivesse
   encravado (ou nunca tivesse chegado a aparecer), continuava a aceitar os ficheiros sem os
   mostrar, e nenhum PDF abria até se terminar o PeDeeFe no Gestor de Tarefas. Agora, antes de
   aceitar um ficheiro, o PeDeeFe confirma que a janela está a responder (até 4 segundos); se
   não estiver, o ficheiro abre num PeDeeFe novo, com janela própria.
2. **Um PDF por janela em vez de separadores.** A correção acima confirmava que a janela
   respondia vendo-a desenhar-se. Mas uma janela minimizada, ou totalmente tapada (pelo Outlook
   maximizado, por exemplo), não se desenha, e então cada PDF abria numa janela nova. Agora a
   confirmação vem da parte do PeDeeFe que abre os ficheiros, que continua a trabalhar com a
   janela minimizada ou tapada: os PDF voltam a abrir em separadores da mesma janela.
3. **Junção com o PdfCraft de 30/12** (726 alterações), entre elas:
   - o texto que ainda se está a escrever numa caixa de texto ou num campo de formulário entra
     na impressão (e, se mudar o número de páginas de um formulário, o PeDeeFe avisa antes de
     imprimir);
   - quando a janela não arranca, outro PDF aberto nesse momento abre numa janela própria;
   - a janela vem para a frente no Windows ao abrir um PDF de fora, sem truques de teclado;
   - "Retirar tipos de letra incorporados" ao otimizar, medições exportáveis, modelos de
     página, e muitas correções pequenas.
   O diálogo de impressão, o instalador e as atualizações continuam a ser os do PeDeeFe.

## Feito a 22/12 (sexta junção com o PdfCraft original)

1. **"O PeDeeFe às vezes não abre".** Quando se fecha o PeDeeFe com uma impressão ainda a
   decorrer, o programa fica aberto sem janela até a impressão chegar à impressora (para não a
   cortar a meio). Nesse tempo continuava a aceitar os ficheiros que se abriam a seguir (do
   Explorador ou do Outlook), mas nunca os mostrava: parecia que o PeDeeFe não abria. Agora, a
   partir do momento em que as janelas fecham, deixa de aceitar ficheiros e o ficheiro seguinte
   abre um PeDeeFe novo, com janela.
2. **Impressões presas.** Com "Imprimir como imagem" (o normal no Windows), uma impressão que
   deixasse de avançar (impressora ou controlador que não responde, janela escondida do
   controlador, fila de impressão parada) podia ficar à espera até 30 minutos, com o PeDeeFe
   aberto e a gastar memória. Agora o PeDeeFe acompanha a impressão folha a folha e desiste ao
   fim de 5 minutos sem avanço, com uma mensagem a dizer para ver a impressora e a fila de
   impressão. Uma impressão grande que continua a avançar não é interrompida.
3. **Porque aparecia "junto com o Outlook".** Não é um erro: o Gestor de Tarefas mostra debaixo
   do Outlook os programas que o Outlook abriu (um anexo aberto ou impresso a partir do Outlook).
   A memória era do PeDeeFe; ao fechar o Outlook passa a aparecer em separado.
4. **Junção com o PdfCraft de 22/12** (cerca de 1800 alterações desde 11/12). Chegam, entre
   outras coisas: Redimensionar páginas (Organizar páginas), semelhança página a página em
   Comparar, propriedades da imagem (opacidade, rodar, espelhar, guardar imagem como…), ignorar o
   rodapé ao selecionar texto (Preferências), miniaturas maiores/mais pequenas no painel de
   páginas, aviso ao guardar um anexo de e-mail aberto a partir do Outlook (é uma cópia
   temporária), grupos de medições guardados no ficheiro, e muitas correções. Os textos novos
   estão em português de Portugal.

## Feito a 11/12 (quinta junção com o PdfCraft original)

1. **Imprimir em A4 sempre por omissão.** O diálogo Imprimir abre sempre em A4, mesmo que a
   impressão anterior tenha sido em A3 (no PeDeeFe, nesta ou numa sessão anterior). O papel deixa
   de ficar guardado; a impressora, frente e verso, cor e qualidade continuam a ser lembradas.
2. **Impressão Rápida sempre em A4.** A impressão a partir do Explorador ou do Outlook usa sempre
   A4; uma página maior (um desenho em A3, por exemplo) é ajustada ao A4. Antes passava para A3
   quando a página era maior do que A4. O tamanho do papel vai sempre indicado à impressora, por
   isso não fica com o tamanho da última impressão feita noutro programa.
3. **Junção com o PdfCraft de 11/12** (cerca de 270 alterações desde 03/12). Chegam, entre outras
   coisas: numeração Bates de uma lista de ficheiros (cópias numeradas, os originais não mudam),
   medições de ângulo e de raio/diâmetro num círculo, botão de ecrã inteiro nos controlos da
   página, os controlos de navegação podem ficar numa barra em cima (Preferências), comentários
   copiados colam na mesma posição noutra página, "Copiar para grelha" nos campos de formulário e
   "Copiar informação da versão" em Acerca. Os textos novos já estão em português de Portugal.

## Feito a 03/12 (quarta junção com o PdfCraft original)

1. **Junção com o PdfCraft 0.23.1 de 03/12** (cerca de 900 alterações desde 23/11). O PdfCraft
   passou a assentar numa biblioteca comum (craft-libs): menus, caixas de escolha, teclas e
   avisos novos. Chegam, entre outras coisas, grupos de separadores, separadores fixos e
   verticais, tipos de letra próprios (e Unicode) no texto acrescentado, marcas de impressão e
   sangria, e confirmação ao apagar páginas pelo botão direito. Mantém-se o que é do PeDeeFe: nome,
   atualizações (o aviso ao abrir e Ajuda › Procurar atualizações), o nosso diálogo Imprimir,
   Impressão Rápida, Editar texto e imagens (seleção, colar, imagem à frente do texto) e o
   português de Portugal. O que ainda falta refazer está em "Por fazer".
2. **"Selecionar área" passa a ser um comando** (barra de ferramentas, painel Editar um PDF e
   paleta de comandos), e o aviso "Clique em texto ou numa imagem…" só aparece quando se liga
   Editar texto e imagens, não de cada vez que se carrega de novo.
3. **Imprimir: carregar no campo das páginas escolhe "Páginas".** Antes o campo estava desligado
   enquanto não se escolhia "Páginas"; agora um clique (ou escrever) no campo escolhe logo
   "Páginas", e escolher "Páginas" põe o cursor no campo.
4. **Imprimir: menos espaço vazio em "Dimensionamento e processamento de páginas".** A caixa de
   Tamanho fica só com as duas linhas (Ajustar… e Escala personalizada); as outras abas crescem
   só o que precisam.
5. **Versão para Mac.** A versão de teste passa a trazer também `pedeefe-…-macos-universal.dmg`
   (Apple Silicon e Intel): abrir o DMG e arrastar o PeDeeFe para Aplicações. Não está
   notarizada pela Apple (não há certificado de programador), por isso da primeira vez é preciso
   botão direito no PeDeeFe › Abrir (ou Definições do Sistema › Privacidade e segurança › Abrir
   na mesma). **Em pausa:** por agora só se publica a versão Windows; a do Mac volta quando
   pedires (a compilação já está preparada).

## Feito a 23/11 (terceira junção com o PdfCraft original)

1. **Junção com o PdfCraft de 23/11** (mais cerca de 2240 alterações desde 7/11). Mantém-se tudo o
   que é do PeDeeFe (nome, atualizações, o nosso diálogo de Imprimir, Impressão Rápida, uma só app
   com várias janelas, página única a rolar, Espaço / Page Down, Editar texto e imagens). Do
   PdfCraft chegam, entre outras coisas, a vista dividida em dois painéis, "Combinar ficheiros" no
   menu do Explorador, imprimir uma área escolhida com a ferramenta Instantâneo (abre o nosso
   diálogo com essa área como Janela) e o apagar de vários objetos de uma vez do próprio PdfCraft.
   Arrastar um separador para fora da barra continua a levá-lo para outra janela.
2. **Clicar fora da página larga a seleção.** Em Editar texto e imagens, um clique na zona cinzenta
   (ao lado ou entre páginas) tira a seleção (imagem, objetos, parágrafo aberto sem alterações).
   Clicar noutro objeto substitui a seleção; só com Shift (ou Ctrl) se junta mais um. Com a
   ferramenta Selecionar, o mesmo clique tira a seleção de texto (também a da página toda).
3. **Ctrl+V cola imagens no modo Editar onde está o rato.** Uma imagem copiada (no PeDeeFe ou
   noutro programa) cola centrada no rato; se o rato estiver fora da página, ou a imagem não couber
   ali, vai para o ponto válido mais próximo, sempre dentro da parte da página que se vê no ecrã,
   para se poder editar logo. O mesmo para objetos copiados no modo Editar.
4. **Botão direito › Colar** cola com o canto superior esquerdo no ponto onde se carregou (também os
   objetos copiados no modo Editar); se passar da borda, entra na página o mínimo necessário.
5. **Imagem por cima de texto grande.** Quando uma imagem fica por cima de um parágrafo maior do
   que ela, o clique passa a apanhar a imagem (o objeto mais pequeno debaixo do rato), em vez de
   abrir o parágrafo; pode-se mover e redimensionar diretamente. Fora da imagem, o clique continua a
   abrir o parágrafo. Com Shift, o mesmo critério.
6. **Copiar uma imagem redimensionada guarda o tamanho.** "Copiar imagem" (ou Ctrl+C com a imagem
   selecionada) lembra o tamanho com que a imagem aparece na página; ao colar fica com esse tamanho,
   não com o tamanho em píxeis.

## Feito a 20/11 (segunda parte)

1. **"Selecionar área" no painel Editar um PDF**, em primeiro lugar em "Adicionar conteúdo" (antes
   de Texto). Fica marcado enquanto estiver ligado; carregar de novo desliga. Liga também Editar
   texto e imagens, se não estiver. Continua também na barra de ferramentas.
2. **Deslocamento com o botão do meio em todas as direções.** O clique no botão do meio (o círculo
   com setas) passa a deslocar para os lados e na diagonal, não só para cima e para baixo; o
   círculo mostra quatro setas.

## Feito a 20/11

1. **Impressões cortadas.** Havia duas causas:
   - Com "Imprimir como imagem" e "Ajustar", a folha era desenhada a partir do canto do papel, em
     tamanho inteiro; as impressoras não imprimem os últimos 3–6 mm junto à borda, por isso os PDF
     com conteúdo perto da margem perdiam essa parte. Agora a folha encolhe só o necessário para
     caber na área que a impressora consegue imprimir, centrada nela (Ajustar, Reduzir páginas
     grandes e a Impressão Rápida). "Tamanho real", escala própria e cartaz ficam exatos.
   - A impressão corre em segundo plano; sair logo a seguir a Imprimir matava o trabalho a meio
     (umas vezes saía bem, outras cortado ou nada). Agora, ao sair, as janelas fecham logo, mas o
     programa continua a correr escondido até a impressão estar toda entregue à impressora, e
     depois sai mesmo (liberta a memória). Abrir o PeDeeFe entretanto abre uma app nova.
2. **Botão "Selecionar área" em Editar texto e imagens.** Na barra de ferramentas, ao lado do botão
   de Editar texto e imagens (ícone de quadrado tracejado). Ligado, qualquer arrastar na página
   desenha um retângulo, mesmo começando por cima de texto, e seleciona todas as caixas em que toca
   (por exemplo 40 campos empilhados uns em cima dos outros); depois Delete apaga-os todos de uma
   vez (um só Anular). Shift ou Ctrl ao arrastar acrescenta à seleção. Volta a carregar no botão
   para o desligar.

## Feito na ronda de 7/11 (segunda junção com o PdfCraft original)

O PdfCraft reorganizou quase todo o código (a interface foi dividida em muitos ficheiros e as
traduções passaram para um repositório à parte). As nossas alterações foram transportadas para a
nova organização; onde o PdfCraft passou a fazer o mesmo, ficou o dele:

- **Mantém-se do PeDeeFe:** nome, ícones e "Acerca do"; atualizações a partir das versões de teste
  deste repositório (aviso ao abrir, "Transferir e instalar", o reinício reabre os ficheiros);
  Imprimir com o nosso diálogo (A4/A3, Janela, cartaz, "Imprimir como imagem" predefinido no
  Windows, Enter imprime, cada documento começa em "Todas"); Impressão Rápida do Explorador e do
  Outlook; uma só app por utilizador, com separadores que passam de uma janela para outra e se
  destacam numa janela nova; Página única = uma página por janela, a rolar, com Espaço / Page Down a
  ir para o topo da página seguinte; rolagem automática com o botão do meio também no Windows;
  Editar texto e imagens: apagar vários de uma vez (um só Anular, sem juntar parágrafos vizinhos),
  Ctrl+A, um clique abre o parágrafo, Esc aplica o texto e sai da ferramenta; o painel da direita só
  abre sozinho com as miniaturas de documentos com várias páginas; o painel das ferramentas começa
  fechado; abrir um ficheiro que já está aberto (mesmo nome e tamanho, como um anexo aberto duas
  vezes) mostra o separador dele; linha entre separadores; idioma: Inglês ou Português (Portugal),
  perguntado no primeiro arranque.
- **Passa a ser o do PdfCraft:** clique do meio para fechar um separador e Ctrl+Tab (já os tinha);
  memória da janela (tamanho, posição, maximizada; o PdfCraft corrigiu o mesmo problema de outra
  forma); a correção do 1905.pdf (o PdfCraft corrigiu o mesmo erro no leitor); as palavras da
  assinatura visível no idioma da interface.
- **Traduções:** as tuas 2480 traduções mantêm-se. As cerca de 3000 frases novas do PdfCraft foram
  convertidas do português do Brasil para o de Portugal por regras (Arquivo → Ficheiro, Salvar →
  Guardar, Tela → Ecrã, gerúndios → "a" + infinitivo, etc.). Podem aparecer frases com sabor
  brasileiro: diz-me as que vires e corrijo-as.
- **Novidades do PdfCraft que vêm com esta versão** (entre muitas): Combinar ficheiros em grelha,
  OCR com verificação, mais ferramentas de formulários, comparação de documentos, preferências com
  pesquisa, impressão de etiquetas (no diálogo do PdfCraft, que o nosso substitui), e muitas
  correções de leitura e de desenho de PDF.

## Feito na ronda de 14/10 (junção com o PdfCraft original)

O código original (PdfCraft) foi juntado com as nossas alterações. Onde ambos fizeram o mesmo,
ficou o que serve melhor: no Windows continua predefinida a nossa "Imprimir como imagem" (a que
testaste na Epson), e a impressão nativa do PdfCraft (vetorial, com o botão Propriedades… da
impressora) fica a um clique, desmarcando essa opção; a nossa Página única (uma página por janela, a rolar), o
arrastar do separador para outra janela, a instância única e a rolagem com o botão do meio
mantêm-se; Ctrl+Tab e a reordenação de separadores vêm do PdfCraft.

1. **Abrir no topo da 1.ª página.** Teste novo com 1 e 3 páginas, Ajustar largura, Ajustar
   página, 139% e 400%, contínuo e Página única, e a janela a crescer nos primeiros instantes
   (como ao abrir maximizada): abre sempre no topo da página 1.
2. **1905.pdf.** Causa: ao procurar o fim da imagem do código QR (imagem "em linha"), o leitor
   via acentos mais à frente no texto ("Nº", "ç") e julgava que ainda estava dentro da imagem; a
   palavra "SUJEITO" (tem "EI", o marcador de fim de imagem) fazia a imagem "engolir" o resto da
   página: o QR e todo o texto desapareciam. Corrigido no leitor, com testes sintéticos (o teu
   ficheiro não foi para o repositório). As letras Arial não incorporadas são trocadas por uma
   letra sem serifa embutida.
3. **Aviso de atualizações em cada abertura.** Sempre que o PeDeeFe abre, verifica em segundo
   plano (um pedido pequeno; sem rede, falha em silêncio). Se houver versão nova, abre uma janela
   com "Transferir e instalar", "Mais tarde" e "Não voltar a avisar". "Mais tarde" volta a
   aparecer na abertura seguinte; "Não voltar a avisar" é só para essa versão (volta a avisar
   quando sair outra; desligar de vez continua nas Preferências). A janela espera que outra
   janela (Imprimir, Preferências, palavra-passe…) feche; a impressão rápida (`--print`) não a
   mostra.
4. **Imprimir: cada documento começa em "Todas".** A escolha de páginas (e a Janela) fica
   ligada ao documento; noutro documento volta a Todas. Impressora, papel, cópias e o resto
   continuam lembrados.

## Ideias por decidir

- **Ver desenhos DWG/DXF/DWF/DWFx (só visualização).** **Decisão de 13/10: adiado 2 a 3 meses
  (por volta de janeiro de 2027), com o CADCraft como base, quando os projetos Craft estiverem
  mais maduros; nessa altura decidimos como juntar os dois.** Pedido de 13/10: rodar em 2D, medir e
  imprimir (sobretudo a Janela) como nos PDF, para substituir o DWG TrueView 2022 e o Design
  Review (usa mais DWF, por vezes DWFx).
  - Abordagem: ao abrir, o desenho é convertido em memória numa página PDF vetorial (com a escala
    do desenho para as medições), e o resto do PeDeeFe (rodar, medir, imprimir com
    Janela/Cartaz) funciona sem código novo. Cada leitor só corre ao abrir esse tipo de ficheiro
    (não pesa no arranque nem nos PDF); pode ficar como opção de compilação (Cargo feature).
  - **DWG e DXF**: biblioteca `acadrust` (Rust puro, lê DWG R13–R2018 e DXF; licença MPL-2.0,
    derivada do ACadSharp, MIT). É a que usa o CADCraft (storytold/cadcraft), projeto da mesma
    equipa do PdfCraft: ver o que dele se pode aproveitar para desenhar entidades (MIT/Apache, a
    confirmar). MPL-2.0 não está na lista de licenças permitidas (deny.toml): é preciso o
    utilizador aceitar juntá-la no fork (obriga só a publicar alterações aos ficheiros da
    própria biblioteca). Sem ela, alternativa: ODA File Converter (gratuito) por trás.
  - **DWFx**: baseado em XPS (norma aberta ECMA-388: ZIP com páginas XML vetoriais); viável.
  - **DWF** (o mais usado pelo utilizador): formato da Autodesk com especificação e toolkit
    publicados, mas sem bibliotecas Rust; leitor próprio, maior esforço. Investigar primeiro com
    ficheiros reais do utilizador (sem os pôr no repositório).
  - Limites: letras SHX trocadas por uma letra parecida; Modelo e Folhas (layouts); camadas como
    no ficheiro; versões DWG anteriores a R13 ou posteriores a 2018 podem não abrir.

## Pendentes de rondas anteriores

- **Impressão Rápida do Outlook:** à espera do teu teste com a test.14 e o PeDeeFe como app
  predefinida para `.pdf`. Hipótese: um botão nas Preferências "Tornar o PeDeeFe a aplicação
  predefinida para PDF", que abre essa página das Definições do Windows.
- Ctrl+Tab / Ctrl+Shift+Tab entre separadores e botão do meio para fechar um separador: enviado
  nesta ronda (Ctrl+Tab passou a ser o do PdfCraft original).
