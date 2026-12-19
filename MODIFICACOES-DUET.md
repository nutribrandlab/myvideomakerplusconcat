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
