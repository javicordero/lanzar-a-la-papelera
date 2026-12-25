<p align="center"><img src="packaging/windows/icon-256.png" width="92" alt=""></p>
<h1 align="center">Lanzar a la papelera</h1>
<p align="center"><a href="README.md">English</a> · <strong>Español</strong></p>

Haz clic derecho en un archivo, elige **Lanzar a la papelera** y lánzalo como una bola de papel. El propio icono se arruga, y el papel toma un color y un tono de sonido según el tipo de archivo. Si encestas, el archivo va a la papelera del sistema. Si fallas, vuelves a tirar.

[![Un archivo se arruga en una bola de papel, da en el aro y entra al segundo tiro](docs/demo-es.webp)](https://raw.githubusercontent.com/javicordero/throw-to-trash/main/docs/demo-es.mp4)

[Ver el vídeo con sonido](https://raw.githubusercontent.com/javicordero/throw-to-trash/main/docs/demo-es.mp4) · 0:18 · MP4

**[Descargar e instalar](#descargar-e-instalar) · [Cómo se juega](#cómo-se-juega) · [Desinstalar](#desinstalar)**

## Cómo se juega

1. Selecciona uno o varios archivos o carpetas locales. Haz clic derecho y elige **Lanzar a la papelera**. La opción habitual de mover a la papelera sigue disponible.
2. Mantén pulsado el botón izquierdo sobre la bola y arrastra hacia arriba. Los puntos indican la trayectoria. Cuanto más arrastres, más fuerte saldrá la bola. Suelta para lanzar.
3. Si fallas, vuelve a arrastrar la bola. Para salir sin cambiar nada, pulsa **Esc**, haz clic derecho o pulsa **×** antes de que entre en la papelera.

**Una bola representa toda la selección.** En cuanto cruza el aro hacia abajo, ya no puedes cancelar. Cuando toca el fondo, la aplicación mueve la selección a la papelera del sistema. Puedes restaurarla desde allí. Si falla el traslado de algún elemento, es posible que otros ya estén en la papelera.

## Descargar e instalar

**[Instalador de Windows](https://github.com/javicordero/throw-to-trash/releases/download/v1.1.0/ThrowToTrash-1.1.0-x64-setup.exe) · [Paquete de Linux](https://github.com/javicordero/throw-to-trash/releases/download/v1.1.0/ThrowToTrash-1.1.0-x86_64.tar.gz) · [Debian / Ubuntu](https://github.com/javicordero/throw-to-trash/releases/download/v1.1.0/throw-trash_1.1.0-1_amd64.deb) · [AppImage](https://github.com/javicordero/throw-to-trash/releases/download/v1.1.0/ThrowToTrash-1.1.0-x86_64.AppImage) · [macOS (Apple Silicon)](https://github.com/javicordero/throw-to-trash/releases/download/v1.1.0/ThrowToTrash-1.1.0-macos-arm64.tar.gz) · [macOS (Intel)](https://github.com/javicordero/throw-to-trash/releases/download/v1.1.0/ThrowToTrash-1.1.0-macos-x86_64.tar.gz)**

Versión 1.1.0 · [Sumas de verificación](https://github.com/javicordero/throw-to-trash/releases/download/v1.1.0/SHA256SUMS) · [Compilar desde el código fuente](#compilar-desde-el-código-fuente)

### Windows 10 y 11

1. Descarga el **instalador de Windows** y ejecútalo con tu usuario habitual. El instalador no está firmado y Windows puede mostrar un aviso de SmartScreen. Comprueba el origen de la descarga y su suma de verificación antes de ejecutarlo.
2. Deja marcada la casilla de la demo para practicar con un archivo ficticio. Puedes volver a abrir **Throw to Trash (Demo)** desde Inicio.
3. Haz clic derecho en un archivo del Explorador. En Windows 10, elige **Lanzar a la papelera**. En Windows 11, elige **Mostrar más opciones → Lanzar a la papelera**.

El instalador descargable usa el menú clásico. Para que la opción aparezca en el primer menú de Windows 11, consulta las instrucciones del paquete firmado en [Compilar desde el código fuente](#compilar-desde-el-código-fuente).

### Linux

**La opción más sencilla:** descomprime el **paquete de Linux**, abre una terminal dentro de la carpeta `throw-trash` y ejecuta:

```sh
./throw-trash --demo
python3 install.py
```

El primer comando te permite practicar sin tocar tus archivos. El segundo añade la opción al menú contextual. Ejecútalo con tu usuario habitual. Los paquetes requieren glibc 2.35 o posterior y una sesión gráfica. Para instalar el menú necesitas Python 3.9 o posterior.

<details>
<summary>¿Prefieres el .deb o la AppImage?</summary>

**Debian / Ubuntu:** abre una terminal en tu carpeta de descargas. Instala el paquete y activa el menú para tu usuario:

```sh
sudo apt install ./throw-trash_1.1.0-1_amd64.deb
throw-trash --install
```

Puedes practicar con `throw-trash --demo`.

**AppImage:** dale permiso de ejecución. Al abrirla se inicia la demo. Usa `--install` para copiar la aplicación y añadir el menú para tu usuario.

```sh
chmod +x ThrowToTrash-1.1.0-x86_64.AppImage
./ThrowToTrash-1.1.0-x86_64.AppImage --install
```

</details>

Haz clic derecho en un archivo local del **escritorio de KDE Plasma** o del gestor de archivos. Si la opción no aparece, vuelve a abrir el gestor y revisa los mensajes del instalador.

| Escritorio o gestor | Qué necesitas |
| --- | --- |
| KDE Plasma / Dolphin | Incluido. Funciona en los iconos del escritorio aunque no tengas Dolphin. |
| Archivos de GNOME (Nautilus) | `nautilus-python` o `python3-nautilus` |
| Cinnamon (Nemo) | Incluido |
| Xfce (Thunar) | `thunar-uca`. Cierra el editor de acciones personalizadas antes de instalar. |
| MATE (Caja) | `caja-python` o `python3-caja` |
| LXQt (PCManFM-Qt) | Acciones de archivo de `libfm-qt` |
| Cajonera | Conserva su propia acción integrada. |

Si añades otro gestor, vuelve a ejecutar el instalador. Puedes seleccionar uno añadiendo, por ejemplo, `--manager dolphin` o `--manager nemo`.

### macOS

macOS ya está soportado (probado en macOS Tahoe). Descarga el paquete de **macOS (Apple Silicon)** o **macOS (Intel)** de arriba, descomprímelo, abre una terminal dentro de la carpeta `throw-trash` y ejecuta:

```sh
./throw-trash --demo
sh finder-extension/build_finder.sh ./throw-trash
```

El primer comando inicia un lanzamiento de práctica seguro. El segundo compila e instala la extensión de Finder Sync (requiere las herramientas de línea de comandos de Xcode: `xcode-select --install`), añadiendo **Throw to Trash** directamente junto a *Move to Trash* y empezando a arrugar la bola en el punto exacto del archivo o carpeta. Si no aparece al instante en Finder, actívala una vez en **Ajustes del Sistema → General → Ítems de inicio y extensiones → Extensiones de Finder → Throw to Trash**.

**Acción rápida (alternativa opcional):** se instala dentro de **Acciones rápidas → Throw to Trash** con Python 3.9+ (sin compilar Swift):

```sh
python3 install.py
```

En macOS Tahoe las acciones rápidas nuevas no se fijan por defecto: entra en **Acciones rápidas → Personalizar** (*Customize*) y activa **Throw to Trash**, o reinicia Finder (clic derecho con Option en su icono del Dock → Reiniciar).

### Instalar con IA

Pega este prompt en tu asistente de código (Codex, Claude Code, Antigravity, etc.):

```text
Instala Throw to Trash desde https://github.com/javicordero/throw-to-trash en este equipo.
Detecta mi sistema operativo e instala la integración adecuada para mi usuario habitual:
- Windows: descarga o compila la release y ejecuta .\packaging\windows\install.ps1 -NoModern (o explícame la opción del MSIX firmado para el primer menú de Windows 11).
- Linux: instala las dependencias si faltan, compila con cargo build --release --locked -p throw-trash y ejecuta python3 packaging/linux/install.py.
- macOS: compila con cargo build --release --locked -p throw-trash y ejecuta sh packaging/macos/finder-extension/build_finder.sh para que "Throw to Trash" salga en el menú principal de Finder (o python3 packaging/macos/install.py como alternativa en Acciones rápidas). Recuérdame activar la extensión en Ajustes del Sistema -> General -> Ítems de inicio y extensiones -> Extensiones de Finder si hace falta.
Comprueba que funciona con throw-trash --demo y dime cómo desinstalarlo.
```

## Desinstalar

- **Linux:** ejecuta `python3 packaging/linux/install.py --uninstall` desde el repositorio o `python3 install.py --uninstall` desde el paquete descomprimido.
- **macOS:** ejecuta `sh packaging/macos/finder-extension/build_finder.sh --uninstall` (extensión de Finder Sync) y/o `python3 packaging/macos/install.py --uninstall` (acción rápida).
- **Windows:** si usaste el instalador, ve a **Configuración → Aplicaciones → Aplicaciones instaladas**. Si usaste el script, ejecuta `.\packaging\windows\install.ps1 -Uninstall`.
- **AppImage:** ejecuta `./ThrowToTrash-1.1.0-x86_64.AppImage --uninstall`. Para **.deb**, ejecuta `throw-trash --uninstall` antes de `sudo apt remove throw-trash`.

## Compilar desde el código fuente

Instala [Git](https://git-scm.com/downloads) y [Rust con rustup](https://rustup.rs/). El proyecto selecciona Rust 1.100.1 automáticamente. Abre una terminal y ejecuta:

```sh
git clone https://github.com/javicordero/throw-to-trash.git
cd throw-to-trash
```

Sigue los pasos de tu sistema. La primera compilación descarga las dependencias y puede tardar varios minutos.

### Linux

Necesitas Python 3.9 o posterior, herramientas de compilación de C/C++, `pkg-config` y las cabeceras de desarrollo de ALSA. En Ubuntu o Debian, empieza con `sudo apt install build-essential pkg-config libasound2-dev libfontconfig1-dev python3`.

```sh
cargo build --release --locked -p throw-trash
./target/release/throw-trash --demo
```

Cuando se cierre la demo, añade la opción al menú contextual **para tu usuario**:

```sh
python3 packaging/linux/install.py
```

### macOS

En un Mac con las herramientas de línea de comandos de Xcode (`xcode-select --install`), compila y prueba la demo:

```sh
cargo build --release --locked -p throw-trash
./target/release/throw-trash --demo
```

Cuando se cierre la demo, añade la acción rápida de Finder **para tu usuario**:

```sh
python3 packaging/macos/install.py
./packaging/macos/package.sh --skip-build   # opcional: paquete como el de Linux
```

Si quieres que aparezca **directamente en el primer nivel** del menú contextual de Finder (junto a *Move to Trash*, en lugar de dentro de *Acciones rápidas*), compila e instala la extensión de Finder Sync (requiere Swift / herramientas de línea de comandos de Xcode):

```sh
sh packaging/macos/finder-extension/build_finder.sh
```

Consulta [packaging/macos/finder-extension/README.md](packaging/macos/finder-extension/README.md) para firma, activación en **Extensiones de Finder** y desinstalación.

### Windows

Abre **PowerShell de 64 bits** en Windows 10 u 11 x64. Para compilar, instala [Visual Studio Build Tools](https://visualstudio.microsoft.com/es/downloads/) con **Desarrollo para el escritorio con C++** y el **SDK de Windows**. Usa la versión MSVC de Rust.

```powershell
cargo build --release --locked -p throw-trash -p throw-trash-shell
.\target\release\throw-trash.exe --demo
```

Para la instalación más sencilla, ejecuta:

```powershell
.\packaging\windows\install.ps1 -NoModern
```

Haz clic derecho en un archivo del Explorador. En Windows 10, elige **Lanzar a la papelera**. En Windows 11, elige **Mostrar más opciones → Lanzar a la papelera**. Si prefieres que aparezca directamente en el primer menú de Windows 11, usa el paquete firmado.

<details>
<summary><strong>Windows 11: mostrar la opción en el primer menú</strong></summary>

Si ya tienes un paquete de identidad firmado con un certificado de confianza y compatible con tu compilación, ejecuta desde la raíz del repositorio después de compilar:

```powershell
.\packaging\windows\install.ps1 -ModernOnly -PackagePath .\packaging\out\ThrowToTrash.Identity.msix
Get-AppxPackage -Name ThrowToTrash | Format-List PackageFullName, Status
```

Para una **prueba de desarrollo local** con la identidad predeterminada `CN=ThrowToTrash Dev`, genera y firma el paquete en una sesión normal de PowerShell:

```powershell
$password = [guid]::NewGuid().ToString("N")
.\packaging\windows\make-dev-cert.ps1 -Password $password
.\packaging\windows\build-package.ps1 -CertPfx .\packaging\out\ThrowToTrash.Dev.pfx -CertPassword $password
Get-PfxCertificate .\packaging\out\ThrowToTrash.Dev.cer | Format-List Subject, Thumbprint
```

Guarda el PFX privado en un lugar seguro. Confiar en un certificado afecta a todo el equipo. Solo si decides confiar en el que acabas de generar, abre PowerShell como administrador en la misma carpeta, comprueba la huella e importa el CER público:

```powershell
Import-Certificate -FilePath .\packaging\out\ThrowToTrash.Dev.cer -CertStoreLocation Cert:\LocalMachine\TrustedPeople
```

Vuelve a PowerShell normal y ejecuta el comando con `-ModernOnly` de arriba. Si el Explorador conserva el menú anterior, cierra sesión y vuelve a entrar. La desinstalación conserva los certificados. Al terminar la prueba, elimina únicamente el certificado con esa huella de `LocalMachine\TrustedPeople` y `CurrentUser\My`, y protege o elimina el PFX.

</details>

<details>
<summary>Generar paquetes y ejecutar pruebas</summary>

Ejecuta `cargo test --workspace --locked`. En Linux, ejecuta también `python3 packaging/linux/test_install.py`. En macOS, ejecuta también `python3 packaging/macos/test_install.py`. Genera el paquete Linux con `./packaging/linux/package.sh`; genera el de macOS en un Mac con `./packaging/macos/package.sh`.

En Windows, instala Inno Setup 6 y ejecuta `.\packaging\windows\build-installer.ps1 -ClassicOnly` o pasa `-CertPfx`, `-CertPassword` y `-Publisher` para el instalador moderno. El sujeto del certificado debe coincidir con `-Publisher` y con la identidad de `packaging/windows/app.manifest`. La firma cubre el MSIX. Los paquetes se generan en `packaging/out`.

El [motor de física](crates/throw-trash-core/src/engine.rs) y la [interfaz Rune](crates/throw-trash/src/overlay.rs) se ejecutan durante el lanzamiento. Linux y macOS pasan las rutas locales mediante `--files`; la [extensión del Explorador](crates/throw-trash-shell) envía la selección por una tubería. No hace falta un servicio en segundo plano.

Para empaquetar la versión multiplataforma, compila primero el destino y genera los avisos con `python3 packaging/notices.py`. Usa por defecto el destino del toolchain en ejecución; pasa destinos explícitos (por ejemplo `python3 packaging/notices.py x86_64-unknown-linux-gnu`) al empaquetar para otra plataforma. `packaging/linux/distribute.sh` usa `dpkg-deb` y `appimagetool` para empaquetar el ejecutable Linux ya compilado.

El instalador clásico de la descarga también se puede generar en Linux con MinGW-w64 y NSIS (`packaging/windows/classic.nsi`).

</details>

[MIT](LICENSE) · [Javier Cordero](https://github.com/javicordero)
