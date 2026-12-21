<h1 align="center">Lanzar a la papelera</h1>

<p align="center"><img src="packaging/windows/icon-256.png" alt="Lanzar a la papelera" width="72"></p>

<p align="center"><strong>Convierte archivos en bolas de papel y tíralos a la papelera.</strong></p>

<p align="center">Extensión del menú contextual del Explorador de Windows con superposición a pantalla completa · Utilidad independiente · Experimental</p>

<p align="center">
  <a href="Cargo.toml"><img alt="Rust + Rune" src="https://img.shields.io/badge/Rust-Rune-5542BA?style=flat-square&amp;labelColor=141724&amp;logo=rust&amp;logoColor=B9A5FF"></a>
  <a href="#estado"><img alt="Experimental" src="https://img.shields.io/badge/Experimental-5542BA?style=flat-square&amp;labelColor=141724"></a><br>
  <a href="https://x.com/javicordero_dev"><img alt="X: @javicordero_dev" src="https://img.shields.io/badge/-@javicordero__dev-5542BA?style=flat-square&amp;labelColor=141724&amp;logo=x&amp;logoColor=B9A5FF"></a>
</p>

<p align="center">
  <a href="#qué-es">Qué es</a> · <a href="#estado">Estado</a> · <a href="#instalar-con-ia">Instalar con IA</a> · <a href="#instalación-manual">Instalación manual</a> · <a href="#uso">Uso</a> · <a href="#cómo-funciona">Cómo funciona</a> · <a href="#compilar-y-probar">Compilar y probar</a> · <a href="#límites-conocidos">Límites conocidos</a>
</p>

## Qué es

No es una aplicación con ventana principal ni un plugin de otro programa: es una **utilidad independiente para Windows** formada por dos piezas:

- Una **extensión del menú contextual del Explorador de archivos** (COM clásico `IContextMenu` + `IShellExtInit`, o `IExplorerCommand` para el menú moderno de Windows 11 con un paquete sparse MSIX firmado).
- Una **superposición Rune** a pantalla completa y sin ventana principal. Al elegir **Lanzar a la papelera** / **Throw to Trash**, el archivo o la selección se convierte en una bola de papel arrugada; se arrastra hacia arriba, vuela, rebota y, si cae dentro de la papelera hasta el fondo, la selección se manda a la Papelera de reciclaje. Si falla, la bola se queda en pantalla para volver a lanzarla; `Esc`, clic derecho o la **X** cancelan sin tocar nada.

No depende de Cajonera y puede instalarse por separado. En Windows 11 la extensión clásica aparece en **Mostrar más opciones** (menú secundario) sin necesidad de certificado; el menú principal moderno requiere el paquete firmado.

La superposición no muestra barra de título, botones de ventana ni barra de tareas: solo el botón **X**, el texto **Pulsa Esc para salir** / **Press Esc to exit**, la bola y la papelera. La papelera arranca con cinco bolas de papel arrugadas de distintos colores y tamaños apiladas en el fondo, detrás de la malla.

## Estado

Implementado en este repositorio:

- Motor de física y UI Rune de la bola y la papelera, sin ventana principal y con superposición transparente a pantalla completa (`App::windowless` + `OverlaySpec`).
- Caída de la bola tras la malla hasta el fondo de la papelera antes de marcar el acierto y reciclar; una vez que entra por la boca ya no se puede cancelar.
- Efectos de sonido incluidos: arrugado al formarse la bola, silbido al lanzarla, rebotes en el suelo, los bordes y las paredes de la papelera, entrada por la boca y golpe en el fondo. El volumen de los rebotes sigue la fuerza del impacto.
- Cinco bolas de papel decorativas, de colores y tamaños distintos, apiladas en el fondo de la papelera y dibujadas detrás de la malla.
- Protocolo binario `TT01` por tubería de entrada estándar para transmitir la selección y la posición inicial.
- Puente COM de Windows:
  - `IContextMenu` + `IShellExtInit` clásico, registrable por usuario sin certificado.
  - `IExplorerCommand` para el menú moderno de Windows 11 mediante sparse package.
- Instalador Inno Setup por usuario, scripts de empaquetado y firma, y manifiesto de identidad MSIX de ejemplo.
- Extracción del icono o miniatura real con `IShellItemImageFactory` y reciclaje mediante la crate `trash`.
- Textos en **español** e **inglés** (según el idioma de Windows; se puede forzar con `THROW_TRASH_LANG=es` o `THROW_TRASH_LANG=en`).

**Pendiente de validar en una máquina Windows 11 física:** registro COM en el Explorador, extracción visual del icono o miniatura, superposición transparente con DirectComposition, teclado `Esc` en la superposición y registro del sparse package. El código Windows se ha comprobado con `cargo check` para `x86_64-pc-windows-gnu` y las pruebas del motor pasan en Linux; este entorno de desarrollo es Linux. No hay releases publicadas todavía.

## Instalar con IA

**Windows 11 x64.** Copia este bloque en un agente con acceso a PowerShell y al repositorio privado. La integración con el Explorador aún no se ha validado en un Windows físico; si falta una dependencia o un paso falla, el agente debe decírtelo y detenerse.

```text
Instala Lanzar a la papelera para mi usuario de Windows 11 x64 desde el
repositorio privado https://github.com/javicordero/lanzar-a-la-papelera
(rama main). Necesitas acceso al repositorio.
Comprueba que están Git, rustup con Rust 1.100.1 (rust-toolchain.toml lo fija),
Visual Studio Build Tools 2022 con "Desarrollo para escritorio con C++" y el
Windows SDK. Usa una copia limpia sin sobrescribir mi trabajo. No uses sudo,
no cambies asociaciones ni instales certificados.
Desde la raíz del repositorio en PowerShell ejecuta:
cargo test --workspace
cargo build --release --locked -p throw-trash -p throw-trash-shell
powershell -ExecutionPolicy Bypass -File packaging\windows\install.ps1
Comprueba que existen:
target\release\throw-trash.exe
target\release\throw-trash-shell.dll
%LOCALAPPDATA%\Programs\lanzar-a-la-papelera\throw-trash-shell.dll
y que responde:
reg query "HKCU\Software\Classes\*\shellex\ContextMenuHandlers\ThrowToTrash"
Si el Explorador no muestra la opción, reinícialo:
Stop-Process -Name explorer -Force
Puedes comprobar la superposición sin tocar archivos con:
.\target\release\throw-trash.exe --demo
Pide al usuario que haga clic derecho en un archivo y elija "Lanzar a la papelera"
en "Mostrar más opciones". Dime cómo probarlo o qué falta.
```

## Instalación manual

### Windows 11 x64

Requisitos:

- Git para Windows y acceso al repositorio privado (con `gh auth login` o tus credenciales de Git).
- rustup con el toolchain de Rust **1.100.1** que fija `rust-toolchain.toml`. En Windows se usa el objetivo MSVC.
- **Visual Studio Build Tools 2022** con la carga de trabajo **Desarrollo para escritorio con C++** y el **Windows SDK**.
- Opcional: GitHub CLI para clonar el repositorio privado con `gh repo clone`.

```powershell
gh auth login
gh repo clone javicordero/lanzar-a-la-papelera
cd lanzar-a-la-papelera
```

Si no usas GitHub CLI, clona la URL privada con tus credenciales:

```powershell
git clone https://github.com/javicordero/lanzar-a-la-papelera.git
cd lanzar-a-la-papelera
```

Compila y pasa las pruebas:

```powershell
cargo test --workspace
cargo build --release --locked -p throw-trash -p throw-trash-shell
```

Instala la extensión clásica del Explorador para tu usuario:

```powershell
powershell -ExecutionPolicy Bypass -File packaging\windows\install.ps1
```

El script no pide administrador: copia `throw-trash.exe` y `throw-trash-shell.dll` a `%LOCALAPPDATA%\Programs\lanzar-a-la-papelera`, registra la DLL bajo `HKCU\Software\Classes` y avisa al Explorador. En Windows 11 la opción aparece en **Mostrar más opciones**.

Antes de probar con archivos puedes abrir la superposición de demostración:

```powershell
.\target\release\throw-trash.exe --demo
```

`--demo` usa una selección ficticia y no modifica archivos. Después, en el Explorador, haz clic derecho sobre un archivo o carpeta, entra en **Mostrar más opciones** y elige **Lanzar a la papelera** / **Throw to Trash**.

Si el Explorador no muestra la opción, reinícialo o cierra sesión y vuelve a entrar:

```powershell
Stop-Process -Name explorer -Force
```

Desinstalar:

```powershell
powershell -ExecutionPolicy Bypass -File packaging\windows\install.ps1 -Uninstall
```

### Menú moderno de Windows 11 (experimental)

El menú principal de Windows 11 exige que el comando COM tenga identidad de paquete y que el paquete sparse MSIX esté firmado con un certificado de confianza en el equipo.

Para desarrollo local se puede crear un certificado autofirmado y confiarlo en `CurrentUser\TrustedPeople`:

```powershell
powershell -ExecutionPolicy Bypass -File packaging\windows\make-dev-cert.ps1
```

Esto crea `packaging\out\ThrowToTrash.Dev.pfx` (contraseña `throwtrash-dev`) y su `.cer` público, e importa el certificado público como de confianza.

Construir el paquete de identidad y el instalador con ese certificado:

```powershell
powershell -ExecutionPolicy Bypass -File packaging\windows\build-installer.ps1 `
  -CertPfx packaging\out\ThrowToTrash.Dev.pfx -CertPassword throwtrash-dev
```

El instalador resultante queda en `packaging\out\ThrowToTrash-0.1.0-x64-setup.exe`. Al instalarse copia el paquete `ThrowToTrash.Identity.msix`, lo registra con `Add-AppxPackage -ExternalLocation` y la opción aparece también en el menú moderno.

Para producción hace falta un certificado de firma de código de confianza pública (por ejemplo, Azure Trusted Signing o uno de una CA). El `publisher` de `packaging\windows\app.manifest` (embebido en `throw-trash.exe`) debe coincidir con el `Identity Publisher` del paquete; por defecto ambos usan `CN=ThrowToTrash Dev`. Si se usa otro editor, hay que actualizar `app.manifest`, reconstruir el ejecutable y generar el paquete con el mismo valor; `build-package.ps1` comprueba que coincidan.

### Instalador Inno Setup

`packaging\windows\build-installer.ps1` compila el instalador por usuario con Inno Setup 6. Si se pasa `-CertPfx`, firma el sparse package y lo incluye; si no, genera un instalador con la extensión clásica. El instalador registra el comando al instalar y lo quita al desinstalar.

```powershell
powershell -ExecutionPolicy Bypass -File packaging\windows\build-installer.ps1
```

La salida queda en `packaging\out\ThrowToTrash-0.1.0-x64-setup.exe`.

### Linux (solo desarrollo y pruebas del motor)

La integración con el Explorador es solo de Windows, pero el motor y la superposición se pueden compilar y probar en Linux:

```bash
cargo test --workspace
cargo build -p throw-trash
./target/debug/throw-trash --demo
```

Para generar una captura headless con Rune:

```bash
./target/debug/throw-trash --window throw-trash --snap overlay.png --size 1200x800 --scale 1
```

## Uso

Con la extensión instalada:

1. Haz clic derecho sobre uno o varios archivos o carpetas en el Explorador.
2. Elige **Lanzar a la papelera** / **Throw to Trash** (en Windows 11, dentro de **Mostrar más opciones**).
3. Arrastra hacia arriba y suelta para lanzar la bola. Si falla, la bola queda en pantalla y puedes volver a arrastrarla; la papelera mantiene su posición.
4. Si encesta, la bola cae dentro de la papelera hasta el fondo y entonces la selección se mueve a la Papelera de reciclaje. `Esc`, clic derecho o la **X** cierran sin tocar nada; una vez que la bola entra por la boca ya no se puede cancelar.

No se abre la ventana principal de ninguna aplicación: solo la superposición.

## Cómo funciona

```text
Explorador (clic derecho)
  └─ throw-trash-shell.dll (COM: IContextMenu clásico o IExplorerCommand empaquetado)
       ├─ enumera IShellItemArray y obtiene las rutas seleccionadas
       ├─ guarda la posición del cursor normalizada en el monitor
       └─ CreateProcessW("throw-trash.exe --throw-overlay")
            └─ tubería anónima heredada con payload TT01
                 └─ throw-trash.exe (Rune, sin ventana principal)
                      ├─ superposición transparente a pantalla completa
                      ├─ icono real del primer elemento + animación a bola
                      ├─ sonidos y caída tras la malla hasta el fondo de la papelera
                      └─ si encesta: Papelera de reciclaje
```

- La DLL no hace trabajo pesado en el hilo de interfaz del Explorador: enumera la selección, lanza el proceso y escribe el payload en un hilo corto.
- El payload incluye las rutas como unidades UTF-16 y la posición inicial normalizada respecto al monitor bajo el cursor. El formato está en `crates/throw-trash-core/src/payload.rs`.
- El Explorador no expone el rectángulo exacto de la fila o icono seleccionado a una extensión del menú contextual. Por eso la superposición muestra una copia del icono o miniatura reales (obtenida del shell con `IShellItemImageFactory`) desde la zona del clic; dentro de Cajonera se pliega el icono real de la fila.
- La bola sigue una trayectoria 2D con gravedad, resistencia del aire, rebotes amortiguados contra los bordes de la pantalla y colisiones sólidas con los bordes, paredes y fondo de la papelera. Al cruzar la boca entra en la papelera; sigue cayendo tras la malla y el acierto definitivo se produce al tocar el fondo.
- Los sonidos van embebidos en el ejecutable como WAV y se reproducen con el audio de Rune; no hay archivos de sonido externos que copiar.

## Compilar y probar

Requisitos: Rust **1.100.1** (fijado en `rust-toolchain.toml`), Git para descargar Rune en su revisión fijada y, en Windows, MSVC y el Windows SDK para el icono, el manifiesto y el empaquetado.

```powershell
cargo test --workspace
cargo build --release --locked -p throw-trash -p throw-trash-shell
```

En Linux:

```bash
cargo test --workspace
cargo build -p throw-trash
./target/debug/throw-trash --demo
```

## Estructura

```text
crates/throw-trash-core   Física, protocolo de selección e i18n (sin Rune)
crates/throw-trash        Binario Rune, superposición, icono de Windows y reciclaje
crates/throw-trash-shell  DLL COM para el Explorador (solo Windows)
packaging/windows         Instalador Inno, sparse MSIX, scripts de firma e iconos
assets/throw              Bola de papel, papelera y efectos de sonido WAV
locales                   Textos en español e inglés
```

## Límites conocidos

- La integración con el Explorador solo está implementada para Windows.
- Windows 11 moderno requiere el paquete firmado; la extensión clásica funciona sin certificado pero queda en **Mostrar más opciones**.
- La selección debe contener rutas del sistema de archivos; los elementos virtuales sin ruta (por ejemplo, accesos de la Papelera o «Este equipo») se omiten.
- No se admite arrastrar y soltar desde el escritorio ni extensiones de Finder todavía; la arquitectura de superposición está separada para poder añadirlas.
- Pendiente de validar en una máquina Windows 11 física: registro COM en el Explorador, extracción visual del icono, superposición transparente con DirectComposition, teclado `Esc` y registro del sparse package.

---

<p align="center"><a href="https://github.com/javicordero"><strong>Javier Cordero</strong></a></p>
