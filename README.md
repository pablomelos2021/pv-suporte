# PV Suporte — fork do RustDesk (PV Informática)

Cliente de suporte remoto Windows da PV Informática, baseado no RustDesk **1.5.5** (versão do fork: `1.5.5-pv3`). Licença AGPL-3.0 mantida (veja `LICENCE`); avisos de copyright do upstream preservados.

## Arquivos alterados em relação ao upstream

| Arquivo | Por quê |
|---|---|
| `src/pv_suporte.rs` (novo) | Ponto único da personalização: nome do app, host do servidor, chave pública, idioma padrão e ocultação dos campos de servidor |
| `src/lib.rs` | Declara o módulo `pv_suporte` (1 linha) |
| `src/common.rs` | `load_custom_client()` chama `pv_suporte::apply()` (1 linha) |
| `res/icon.ico`, `res/icon.png`, `res/32x32.png`, `res/64x64.png`, `res/128x128.png`, `res/128x128@2x.png` | Ícones gerados de `branding/logo-oficial-transparente.png` (recorte + padding transparente para quadrado, sem deformar) |
| `flutter/windows/runner/resources/app_icon.ico` | Ícone do executável/janela Flutter |
| `flutter/windows/runner/Runner.rc` | `FileDescription`/`ProductName` = PV Suporte |
| `README.md` | Esta documentação |

O título da janela vem de `APP_NAME` (via `get_rustdesk_app_name`), definido em `src/pv_suporte.rs`.

## Empacotamento: UAC, sufixo `-pv1` e release (issue #4)

### 1. Elevação (UAC) no manifesto
`res/manifest.xml` ganhou `trustInfo` com `requestedExecutionLevel level="requireAdministrator" uiAccess="false"`. Esse manifesto é embutido no empacotador portátil (`libs/portable/build.rs`), que é o `PV-Suporte.exe` que o técnico abre: cada abertura pede o UAC uma vez e o processo extraído herda o token administrador. Resolve o `Access is denied (os error 5)` na injeção de mouse/teclado observado sem elevação. Segue o modelo baixa-e-abre, sem instalar. O `runner.exe.manifest` do Flutter **não** foi tocado (o filho herda a elevação do pai). `uiAccess` continua `false`.

### 2. Sufixo de versão `-pv1` (somente exibição)
A versão exibida e gravada passa a ser `1.5.5-pv1`, mas o sufixo **não** entra em `Cargo.toml`/`pubspec.yaml`/`crate::VERSION`: essa string alimenta `get_version_number`, a checagem de atualização e a negociação de recursos entre pares (`lr.version`); um sufixo ali arrisca comparações erradas e perda de compatibilidade. O sufixo é aplicado só em:
- tela Sobre (`desktop_setting_page.dart`: `$version-pv1`);
- metadados do exe (`Runner.rc`: `FileVersion` e `ProductVersion`; os números binários `FILEVERSION`/`PRODUCTVERSION` continuam numéricos).

Ao subir a versão base, o sufixo acompanha automaticamente os metadados (usa `FLUTTER_VERSION`); incremente `-pv1` manualmente nos dois pontos.

### 3. Workflow de release (`docs/pv-release.yml`)
O app não pode escrever em `.github/workflows/`; mova o arquivo: `git mv docs/pv-release.yml .github/workflows/pv-release.yml`. Só `workflow_dispatch`, só Windows x86_64, mesmo build do `flutter-build.yml` (`build.py --portable --flutter --skip-portable-pack --hwcodec`; sem `--vram`, que o upstream adiciona no x64), **sem assinatura**, empacota com `libs/portable` a saída não assinada e publica o artefato `PV-Suporte` contendo o único arquivo `PV-Suporte.exe` (o GitHub o entrega dentro de um .zip). Reaproveita `bridge.yml` e `third-party-RustDeskTempTopMostWindow.yml`. O Windows/SmartScreen avisará de "editor desconhecido" por não haver assinatura.

### Superfície de regressão
| Arquivo existente | Mudança | Por quê |
|---|---|---|
| `res/manifest.xml` | +bloco `trustInfo` | Elevação; afeta também outros usos do manifesto (o `sed '/dpiAware/d'` do upstream não é afetado) |
| `flutter/windows/runner/Runner.rc` | `"-pv1"` em FileVersion/ProductVersion | Identificar o build nos metadados |
| `flutter/lib/desktop/pages/desktop_setting_page.dart` | `$version-pv1` na tela Sobre | Identificar o build na UI |
| `README.md` | documentação | — |

Caminhos em tempo de execução alterados: abertura do exe empacotado (agora com UAC) e texto da versão exibida. Rede, protocolo, `src/pv_suporte.rs` e comparação de versões não mudam. Novo: `docs/pv-release.yml` (inerte até ser movido).

Limites: nada foi compilado nem executado aqui (sem Windows; `libs/hbb_common` não inicializado); a primeira execução do workflow é o teste. Sem elevação o sistema também não abre sem UAC em contas padrão (exige credencial de administrador).

## Marca 3D, "Desenvolvido por" oculto e sufixo `-pv2` (issue #7)

- **Logo 3D**: `flutter/assets/pv_logo.png` agora é o conteúdo de `branding/logo-3d-transparente.png` (mesmo caminho de asset; pubspec e exceção do `.gitignore` inalterados e conferidos).
- **Chip removido**: em `PvBrandHeader` (`flutter/lib/pv_suporte.dart`) o contêiner branco arredondado foi eliminado; a logo transparente aparece direto sobre o degradê. Textos, cores e layout mantidos.
- **`hide-powered-by-me`**: `"hide-powered-by-me": "Y"` adicionado em `BUILTIN_SETTINGS` (`src/pv_suporte.rs`), a chave que `loadPowered()` consulta; widget e `common.dart` intocados.
- **Sufixo `-pv2`** (somente exibição): tela Sobre (`desktop_setting_page.dart`) e FileVersion/ProductVersion do `Runner.rc`. `FILEVERSION`/`PRODUCTVERSION` numéricos, `Cargo.toml`, pubspec e `crate::VERSION` não mudam.

Superfície de regressão: `flutter/assets/pv_logo.png` (arte; asset ~1,5 MB, maior que o anterior), `flutter/lib/pv_suporte.dart` (só o cabeçalho da marca), `src/pv_suporte.rs` (uma chave a mais nas configurações embutidas: oculta a linha "Desenvolvido por RustDesk"), `desktop_setting_page.dart` e `Runner.rc` (texto da versão). Rede, protocolo e comparação de versões não mudam. Nada foi compilado aqui.

## Instalação no Windows: nome de instalação × exibição/configuração e sufixo `-pv3` (issue #9)

**Causa.** "Instalar" falhava na largada: `installer_handoff.rs` chama `validate_install_app_name(&get_app_name())`, que só aceita `[A-Za-z0-9_-]` (o nome é interpolado em scripts privilegiados e caminhos), e "PV Suporte" tem espaço. O modo portátil não passa por essa validação.

**Mapa de papéis.**

| Papel | Valor | Onde |
|---|---|---|
| Exibição e pasta de configuração | `PV Suporte` (`get_app_name()` / `APP_NAME`) | UI, títulos, `%APPDATA%\PV Suporte\` (IDs e chaves dos portáteis) |
| Instalação (identificador) | `PVSuporte` (`pv_suporte::install_app_name()`) | pasta `Program Files\PVSuporte`, `PVSuporte.exe`, atalhos, serviço, registro (`Software\PVSuporte`, `.pvsuporte`), desinstalação, mutex do tray, update, impressora remota |

`validate_install_app_name` e seu teste não foram alterados. `get_app_name()` e `hbb_common` não mudam.

**Preservação do ID (conclusão do mapeamento, não testada em Windows).** Instalar a partir do portátil roda como o usuário atual; `get_import_config` cria um serviço temporário que executa `--import-config <Config::file()>`, onde `Config::file()` é o arquivo de configuração do usuário em `%APPDATA%\PV Suporte\`. Isso copia ID e par de chaves para a configuração do serviço (SYSTEM), então o esperado é que o ID existente seja preservado. A pasta do usuário não é tocada. A confirmação real é na estação de laboratório: compare o ID antes e depois de instalar. Se o ID mudar, o serviço nasceu com configuração própria.

**Superfície de regressão.** `src/pv_suporte.rs` (nova constante/função); `src/platform/windows.rs` (todos os usos de identificador, exceto a busca de produto MSI e a subchave de desinstalação MSI, que comparam o nome de exibição); `installer_handoff.rs` e `verified_update.rs` (uma linha cada); `core_main.rs` e `flutter_ffi.rs` (nome da impressora remota). Não alterados: `updater.rs` (não compila com `flutter`), `portable_service.rs`, `tray.rs`, links `pvsuporte://` e título da janela. Atalhos passam a se chamar `PVSuporte.lnk`. Efeito colateral: o nome da impressora remota passa a usar `PVSuporte`. Sufixo `-pv3` só na tela Sobre e no `Runner.rc`. Nada foi compilado aqui (sem Windows; submódulo `hbb_common` ausente): valide em runner `windows-2022`.

## Trocar host do servidor e chave pública

Edite **apenas** `src/pv_suporte.rs`:

- `RENDEZVOUS_HOST` — padrão `rd.pvinformatica.com.br`.
- `SERVER_PUBLIC_KEY` — conteúdo de `id_ed25519.pub` do hbbs; vazio enquanto o servidor não existe. É aplicada na opção nativa `key`.

Ambos entram em `OVERWRITE_SETTINGS`, o mecanismo nativo de "custom client", então a UI os trata como fixos. `hide-server-settings`, `hide-proxy-settings` e `hide-websocket-settings` ocultam os campos nas Configurações.

## Segurança

Nenhuma senha permanente ou credencial é embutida. A senha temporária de sessão e os diálogos de consentimento do RustDesk permanecem inalterados.

## Pendências (não concluídas neste PR)

- Logo, texto "PV Informática — Suporte Remoto", WhatsApp (61) 99993-3230 e gradiente azul-marinho → ciano na tela inicial e no "Sobre" (Flutter, `flutter/lib/`).
- `PV-Suporte.exe` e `-pv1`: ver a seção de empacotamento acima (o workflow precisa ser movido pelo mantenedor).
- Nada foi compilado ou executado aqui; `libs/hbb_common` (submódulo) não está inicializado no ambiente.
- Remoto `upstream` não existe neste checkout: `git remote add upstream https://github.com/rustdesk/rustdesk`.

---

<p align="center">
  <img src="res/logo-header.svg" alt="RustDesk - Your remote desktop"><br>
  <a href="#raw-steps-to-build">Build</a> •
  <a href="#how-to-build-with-docker">Docker</a> •
  <a href="#file-structure">Structure</a> •
  <a href="#screenshots">Screenshots</a><br>
  [<a href="docs/README-UA.md">Українська</a>] | [<a href="docs/README-CS.md">česky</a>] | [<a href="docs/README-ZH.md">中文</a>] | [<a href="docs/README-HU.md">Magyar</a>] | [<a href="docs/README-ES.md">Español</a>] | [<a href="docs/README-FA.md">فارسی</a>] | [<a href="docs/README-FR.md">Français</a>] | [<a href="docs/README-DE.md">Deutsch</a>] | [<a href="docs/README-PL.md">Polski</a>] | [<a href="docs/README-ID.md">Indonesian</a>] | [<a href="docs/README-FI.md">Suomi</a>] | [<a href="docs/README-ML.md">മലയാളം</a>] | [<a href="docs/README-BN.md">বাংলা</a>] | [<a href="docs/README-JP.md">日本語</a>] | [<a href="docs/README-NL.md">Nederlands</a>] | [<a href="docs/README-IT.md">Italiano</a>] | [<a href="docs/README-RU.md">Русский</a>] | [<a href="docs/README-PTPT.md">Português (Portugal)</a>] | [<a href="docs/README-PTBR.md">Português (Brasil)</a>] | [<a href="docs/README-EO.md">Esperanto</a>] | [<a href="docs/README-KR.md">한국어</a>] | [<a href="docs/README-AR.md">العربي</a>] | [<a href="docs/README-VN.md">Tiếng Việt</a>] | [<a href="docs/README-DA.md">Dansk</a>] | [<a href="docs/README-GR.md">Ελληνικά</a>] | [<a href="docs/README-TR.md">Türkçe</a>] | [<a href="docs/README-NO.md">Norsk</a>] | [<a href="docs/README-RO.md">Română</a>] | [<a href="docs/README-KA.md">ქართული</a>]<br>
  <b>We need your help to translate this README, <a href="https://github.com/rustdesk/rustdesk/tree/master/src/lang">RustDesk UI</a> and <a href="https://github.com/rustdesk/doc.rustdesk.com">RustDesk Doc</a> to your native language</b>
</p>

> [!Caution]
> **Misuse Disclaimer:** <br>
> The developers of RustDesk do not condone or support any unethical or illegal use of this software. Misuse, such as unauthorized access, control or invasion of privacy, is strictly against our guidelines. The authors are not responsible for any misuse of the application.


Chat with us: [Discord](https://discord.gg/nDceKgxnkV) | [Twitter](https://twitter.com/rustdesk) | [Reddit](https://www.reddit.com/r/rustdesk) | [YouTube](https://www.youtube.com/@rustdesk)

[![RustDesk Server Pro](https://img.shields.io/badge/RustDesk%20Server%20Pro-Advanced%20Features-blue)](https://rustdesk.com/pricing.html)

Yet another remote desktop solution, written in Rust. Works out of the box with no configuration required. You have full control of your data, with no concerns about security. You can use our rendezvous/relay server, [set up your own](https://rustdesk.com/server), or [write your own rendezvous/relay server](https://github.com/rustdesk/rustdesk-server-demo).

![image](https://user-images.githubusercontent.com/71636191/171661982-430285f0-2e12-4b1d-9957-4a58e375304d.png)

RustDesk welcomes contribution from everyone. See [CONTRIBUTING.md](docs/CONTRIBUTING.md) for help getting started.

[**FAQ**](https://github.com/rustdesk/rustdesk/wiki/FAQ)

[**BINARY DOWNLOAD**](https://github.com/rustdesk/rustdesk/releases)

[**NIGHTLY BUILD**](https://github.com/rustdesk/rustdesk/releases/tag/nightly)

[<img src="https://f-droid.org/badge/get-it-on.png"
    alt="Get it on F-Droid"
    height="80">](https://f-droid.org/en/packages/com.carriez.flutter_hbb)
[<img src="https://flathub.org/api/badge?svg&locale=en"
    alt="Get it on Flathub"
    height="80">](https://flathub.org/apps/com.rustdesk.RustDesk)

## Dependencies

Desktop versions use Flutter or Sciter (deprecated) for GUI. This tutorial is for Sciter only, since it is easier and more friendly to start. Check out our [CI](https://github.com/rustdesk/rustdesk/blob/master/.github/workflows/flutter-build.yml) for building the Flutter version.

Please download Sciter dynamic library yourself.

[Windows](https://raw.githubusercontent.com/c-smile/sciter-sdk/master/bin.win/x64/sciter.dll) |
[Linux](https://raw.githubusercontent.com/c-smile/sciter-sdk/master/bin.lnx/x64/libsciter-gtk.so) |
[macOS](https://raw.githubusercontent.com/c-smile/sciter-sdk/master/bin.osx/libsciter.dylib)

## Raw Steps to build

- Prepare your Rust development env and C++ build env

- Install [vcpkg](https://github.com/microsoft/vcpkg), and set `VCPKG_ROOT` env variable correctly

  - Windows: vcpkg install libvpx:x64-windows-static libyuv:x64-windows-static opus:x64-windows-static aom:x64-windows-static
  - Linux/macOS: vcpkg install libvpx libyuv opus aom

- run `cargo run`

## [Build](https://rustdesk.com/docs/en/dev/build/)

## How to Build on Linux

### Ubuntu 18 (Debian 10)

```sh
sudo apt install -y zip g++ gcc git curl wget nasm yasm libgtk-3-dev clang libxcb-randr0-dev libxdo-dev \
        libxfixes-dev libxcb-shape0-dev libxcb-xfixes0-dev libasound2-dev libpulse-dev cmake make \
        libclang-dev ninja-build libgstreamer1.0-dev libgstreamer-plugins-base1.0-dev
```

### openSUSE Tumbleweed

```sh
sudo zypper install gcc-c++ git curl wget nasm yasm gcc gtk3-devel clang libxcb-devel libXfixes-devel cmake alsa-lib-devel gstreamer-devel gstreamer-plugins-base-devel xdotool-devel
```

### Fedora 28 (CentOS 8)

```sh
sudo yum -y install gcc-c++ git curl wget nasm yasm gcc gtk3-devel clang libxcb-devel libxdo-devel libXfixes-devel pulseaudio-libs-devel cmake alsa-lib-devel gstreamer1-devel gstreamer1-plugins-base-devel
```

### Arch (Manjaro)

```sh
sudo pacman -Syu --needed unzip git cmake gcc curl wget yasm nasm zip make pkg-config clang gtk3 xdotool libxcb libxfixes alsa-lib pipewire
```

### Install vcpkg

```sh
git clone https://github.com/microsoft/vcpkg
cd vcpkg
git checkout 2023.04.15
cd ..
vcpkg/bootstrap-vcpkg.sh
export VCPKG_ROOT=$HOME/vcpkg
vcpkg/vcpkg install libvpx libyuv opus aom
```

### Fix libvpx (For Fedora)

```sh
cd vcpkg/buildtrees/libvpx/src
cd *
./configure
sed -i 's/CFLAGS+=-I/CFLAGS+=-fPIC -I/g' Makefile
sed -i 's/CXXFLAGS+=-I/CXXFLAGS+=-fPIC -I/g' Makefile
make
cp libvpx.a $HOME/vcpkg/installed/x64-linux/lib/
cd
```

### Build

```sh
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env
git clone --recurse-submodules https://github.com/rustdesk/rustdesk
cd rustdesk
mkdir -p target/debug
wget https://raw.githubusercontent.com/c-smile/sciter-sdk/master/bin.lnx/x64/libsciter-gtk.so
mv libsciter-gtk.so target/debug
VCPKG_ROOT=$HOME/vcpkg cargo run
```

## How to build with Docker

Begin by cloning the repository and building the Docker container:

```sh
git clone https://github.com/rustdesk/rustdesk
cd rustdesk
git submodule update --init --recursive
docker build -t "rustdesk-builder" .
```

Then, each time you need to build the application, run the following command:

```sh
docker run --rm -it -v $PWD:/home/user/rustdesk -v rustdesk-git-cache:/home/user/.cargo/git -v rustdesk-registry-cache:/home/user/.cargo/registry -e PUID="$(id -u)" -e PGID="$(id -g)" rustdesk-builder
```

Note that the first build may take longer before dependencies are cached, subsequent builds will be faster. Additionally, if you need to specify different arguments to the build command, you may do so at the end of the command in the `<OPTIONAL-ARGS>` position. For instance, if you wanted to build an optimized release version, you would run the command above followed by `--release`. The resulting executable will be available in the target folder on your system, and can be run with:

```sh
target/debug/rustdesk
```

Or, if you're running a release executable:

```sh
target/release/rustdesk
```

Please ensure that you run these commands from the root of the RustDesk repository, or the application may not find the required resources. Also note that other cargo subcommands such as `install` or `run` are not currently supported via this method as they would install or run the program inside the container instead of the host.

## File Structure

- **[libs/hbb_common](https://github.com/rustdesk/hbb_common)**: config, tcp/udp wrapper, and some other utility functions shared with the server
- **[libs/base](https://github.com/rustdesk/rustdesk/tree/master/libs/base)**: protobuf, fs functions for file transfer, keyboard and platform code used only by this app
- **[libs/scrap](https://github.com/rustdesk/rustdesk/tree/master/libs/scrap)**: screen capture and video codecs
- **[libs/enigo](https://github.com/rustdesk/rustdesk/tree/master/libs/enigo)**: platform specific keyboard/mouse control
- **[libs/clipboard](https://github.com/rustdesk/rustdesk/tree/master/libs/clipboard)**: file copy and paste implementation for Windows, Linux, macOS.
- **[src/ui](https://github.com/rustdesk/rustdesk/tree/master/src/ui)**: obsolete Sciter UI (deprecated)
- **[src/server](https://github.com/rustdesk/rustdesk/tree/master/src/server)**: audio/clipboard/input/video services, and network connections
- **[src/client.rs](https://github.com/rustdesk/rustdesk/tree/master/src/client.rs)**: start a peer connection
- **[src/rendezvous_mediator.rs](https://github.com/rustdesk/rustdesk/tree/master/src/rendezvous_mediator.rs)**: Communicate with [rustdesk-server](https://github.com/rustdesk/rustdesk-server), wait for remote direct (TCP hole punching) or relayed connection
- **[src/platform](https://github.com/rustdesk/rustdesk/tree/master/src/platform)**: platform specific code
- **[flutter](https://github.com/rustdesk/rustdesk/tree/master/flutter)**: Flutter code for desktop and mobile

## Screenshots

![Connection Manager](https://github.com/rustdesk/rustdesk/assets/28412477/db82d4e7-c4bc-4823-8e6f-6af7eadf7651)

![Connected to a Windows PC](https://github.com/rustdesk/rustdesk/assets/28412477/9baa91e9-3362-4d06-aa1a-7518edcbd7ea)

![File Transfer](https://github.com/rustdesk/rustdesk/assets/28412477/39511ad3-aa9a-4f8c-8947-1cce286a46ad)

![TCP Tunneling](https://github.com/rustdesk/rustdesk/assets/28412477/78e8708f-e87e-4570-8373-1360033ea6c5)


### PV Suporte — etapa 2 (UI Flutter)

| Arquivo | Por quê |
|---|---|
| `flutter/lib/pv_suporte.dart` (novo) | Widget `PvBrandHeader`: logo, "PV Informática — Suporte Remoto", WhatsApp (61) 99993-3230 e gradiente azul-marinho → ciano. Cores e textos ficam nas constantes `kPv*` no topo. |
| `flutter/assets/pv_logo.png` (novo) | Logo oficial (mesma arte dos ícones da etapa 1, sem deformar). |
| `flutter/lib/desktop/pages/desktop_home_page.dart` | Uma linha: `const PvBrandHeader()` na tela inicial; import. |
| `flutter/lib/desktop/pages/desktop_setting_page.dart` | Uma linha: `PvBrandHeader` no "Sobre"; import. O aviso de licença/copyright original foi mantido. |

## Idioma padrão (pt-BR) — causa da correção

`DEFAULT_LANG` estava como `pt_BR`. O RustDesk converte a opção `lang` para minúsculas e a compara com chaves como `pt-br` (hífen, igual à lista de idiomas das Configurações, `src/lang.rs`). `pt_br` não casava com nenhuma tabela e caía em inglês na primeira abertura. O valor correto é `pt-br`. Se o usuário escolher outro idioma nas Configurações, a escolha dele prevalece.

## Logo não aparecia no cabeçalho — causa e solução

**Causa:** o `.gitignore` do upstream contém `*png`, então `flutter/assets/pv_logo.png` nunca foi commitado (o `pubspec.yaml` já declara `assets/` inteiro e o widget já referenciava o arquivo). No build, o asset não existia e o `Image.asset` não renderizou; só os textos apareceram.

**Solução:** o arquivo foi adicionado ao repositório (cópia de `res/128x128@2x.png`, sem deformar) e o `.gitignore` ganhou a exceção `!flutter/assets/pv_logo.png`. Em `flutter/lib/pv_suporte.dart`, a logo agora fica dentro de um chip branco arredondado no cartão em gradiente, porque a logo azul some sobre o azul-marinho. Arquivos: `.gitignore`, `flutter/assets/pv_logo.png`, `flutter/lib/pv_suporte.dart`, `README.md`.
