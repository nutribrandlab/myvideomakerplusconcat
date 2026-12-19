# MyVideomaker: mudanças sobre o Concat (versão Duet)

MyVideomaker é um fork do [Concat](https://github.com/jub0t/Concat), de
Jareer Abdullah e colaboradores, distribuído sob a mesma licença
AGPL-3.0-or-later (veja `LICENSE`, `LICENSING.md` e `THIRD_PARTY_NOTICES.md`,
mantidos sem mudança). Este arquivo registra o que foi mudado, como pede a
seção 5(a) da AGPL.

## 19/12/2026: nome e ícone próprios

O `TRADEMARK.md` do Concat pede que uma versão modificada tenha nome e ícone
próprios. Por isso:

- O nome que aparece no app, no instalador do Windows, no menu Iniciar e nas
  mensagens passou de "Concat" para "MyVideomaker" (`ui/app.slint`,
  `build.rs`, `platform.rs`, `sysinfo.rs` e os textos em
  `src/crates/concat/locales/`). "Concat Hub", o serviço on-line do Concat,
  continua com o nome dele.
- Ícone novo em `assets/myvideomaker/`, o mesmo do videomaker. Os arquivos
  de logo e do gatinho do Concat continuam no repositório, mas não são usados
  pelo app do Windows.
- O instalador do Windows (`assets/windows/concat.iss` e `concat.wxs`) tem
  identificadores novos, para não se misturar com o Concat oficial instalado
  no mesmo computador. O programa dentro dele ainda se chama `concat.exe`.
- A pasta padrão de projetos novos é `Desktop/MyVideomaker`.
- Os links de código, problemas e atualizações apontam para
  github.com/nutribrandlab/myvideomakerplusconcat, então o app não oferece
  instalar o Concat oficial por cima.
- `.github/workflows/myvideomaker-windows.yml`: cópia do `build-app.yml` que
  monta só o instalador do Windows.

Os avisos de copyright no código continuam como estavam.

## 19/12/2026: formas, overlays, efeitos sonoros e músicas

- **Stickers**: abaixo das formas do Concat, "Minhas formas", com os
  botões **Adicionar forma** (PNG, JPG, WebP ou GIF) e **Abrir pasta**. As
  formas ficam em `biblioteca/formas` dentro da pasta de dados do app, e as
  que vêm prontas em `biblioteca/formas` ao lado do programa.
- Aba nova **Overlays**: imagens e vídeos (com som) por cima do vídeo, com
  **Adicionar overlay** e **Abrir pasta**; os prontos em
  `biblioteca/overlays`.
- **Áudio**: prateleiras **Efeitos sonoros** e **Músicas**, lidas da pasta
  `biblioteca/audio` deste repositório (a prateleira que o Concat guardava
  para os sons dele, que estava escondida). Qualquer licença escrita na lista
  é mostrada, não só CC0; um som sem licença na lista fica de fora.
- Código novo: `src/crates/concat/src/panes/stash.rs` e
  `src/crates/concat/ui/workspace/stash.slint`; mudanças em
  `media-pane.slint`, `panes/sounds.rs`, `studio.rs`, `lib.rs`,
  `concat-host/src/sounds.rs` e `concat-host/src/models.rs`.
- `biblioteca/`: material inicial, em domínio público (veja
  `biblioteca/CREDITOS.md`); `scripts/biblioteca_manifest.py` e
  `.github/workflows/biblioteca.yml` escrevem a lista de sons.
- O instalador do Windows leva `biblioteca/formas` e `biblioteca/overlays`.

## 19/12/2026: kits de marca

- Aba nova **Marca**: kits com as cores e fontes de uma marca. Cada kit tem
  três botões: **Projeto todo**, **Este vídeo** (a linha do tempo aberta) e
  **Itens escolhidos**. O kit muda a fonte, as cores, o contorno, a placa e
  as maiúsculas dos títulos e legendas, a cor das formas e o fundo do vídeo,
  sem mudar palavras, tamanhos nem lugares. Tudo vira uma edição só, que o
  Desfazer volta.
- Vêm dois kits prontos, TDAH Nutri e NB Lab, com as cores e fontes dos
  kits do videomaker. **Novo kit do título escolhido** cria um kit a partir
  de um título arrumado à mão (o texto do título vira o nome do kit); os
  kits da usuária ficam em `kits/` na pasta de configuração do app, um JSON
  cada, e **Abrir pasta** mostra essa pasta.
- Fontes novas embutidas: Nunito (400, 700, 900) e Poppins (400, 600, 700,
  900), licença SIL OFL, em `src/crates/concat-text/fonts/`.
- Código novo: `src/crates/concat/src/panes/kits.rs` e
  `src/crates/concat/ui/workspace/kits.slint`.
