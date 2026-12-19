# Biblioteca do MyVideomaker

Esta pasta guarda o que já vem pronto no MyVideomaker. Tudo aqui é
**público** (o repositório é aberto), então coloque só o que pode ser
compartilhado.

## `audio/`: efeitos sonoros e músicas

O app lê esta pasta direto do GitHub, nas prateleiras **Áudio > Efeitos
sonoros** e **Áudio > Músicas**. Um som novo aparece da próxima vez que você
abrir essas prateleiras, sem precisar montar o app de novo.

Para colocar um som novo:

1. Abra a pasta `biblioteca/audio` no GitHub e use **Add file > Upload files**.
2. Dê ao arquivo um nome que comece com o tipo dele:
   - `musica-...` vai para **Músicas**;
   - `whoosh-...`, `impacto-...`, `subida-...` ou `ambiente-...` vão para
     **Efeitos sonoros**, com esse tipo;
   - qualquer outro nome também vai para **Efeitos sonoros**.
3. Se quiser, escreva uma linha em `licencas.txt` dizendo a licença e de
   onde veio o som. Sem linha, ele aparece como "uso próprio".

Formatos: `.ogg`, `.mp3`, `.m4a`, `.wav`, `.flac`, `.opus`, `.aac`, `.aif`.
A lista `manifest.json` se escreve sozinha (o GitHub faz isso em um ou dois
minutos depois do envio); não precisa mexer nela.

## `formas/` e `overlays/`

As formas (**Stickers**) e os overlays (**Overlays**) que já vêm instalados
com o app. Estas duas pastas vão dentro do instalador, então uma forma ou um
overlay novo daqui só aparece na próxima versão montada. Para usar uma forma
ou um overlay na hora, use o botão **Adicionar forma** ou **Adicionar
overlay** dentro do app.

- Formas: imagens PNG, de preferência com fundo transparente.
- Overlays: imagens (PNG com transparência fica melhor) ou vídeos (`.mp4`,
  `.mov`, `.webm`), que levam o som junto.

## De onde veio o que está aqui

Veja `CREDITOS.md`.
