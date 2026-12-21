<h1 align="center">Lanzar a la papelera</h1>

<p align="center"><img src="packaging/windows/icon-256.png" alt="Lanzar a la papelera" width="72"></p>

<p align="center"><strong>Convierte archivos en bolas de papel y tíralos a la papelera.</strong></p>

<p align="center">Acción del menú contextual para Linux y Windows con superposición a pantalla completa · Utilidad independiente · Experimental</p>

<p align="center">
  <a href="Cargo.toml"><img alt="Rust + Rune" src="https://img.shields.io/badge/Rust-Rune-5542BA?style=flat-square&amp;labelColor=141724&amp;logo=rust&amp;logoColor=B9A5FF"></a>
  <a href="#estado"><img alt="Experimental" src="https://img.shields.io/badge/Experimental-5542BA?style=flat-square&amp;labelColor=141724"></a><br>
  <a href="https://x.com/javicordero_dev"><img alt="X: @javicordero_dev" src="https://img.shields.io/badge/-@javicordero__dev-5542BA?style=flat-square&amp;labelColor=141724&amp;logo=x&amp;logoColor=B9A5FF"></a>
</p>

<p align="center">
  <a href="#qué-es">Qué es</a> · <a href="#estado">Estado</a> · <a href="#instalar-con-ia">Instalar con IA</a> · <a href="#instalación-manual">Instalación manual</a> · <a href="#uso">Uso</a> · <a href="#cómo-funciona">Cómo funciona</a> · <a href="#compilar-y-probar">Compilar y probar</a> · <a href="#límites-conocidos">Límites conocidos</a>
</p>

## Qué es

Es una **utilidad independiente para Linux y Windows** con dos piezas:

- Una **acción del gestor de archivos** en Linux o una extensión del Explorador de Windows (COM clásico `IContextMenu` + `IShellExtInit`, o `IExplorerCommand` para el menú moderno de Windows 11 con un paquete sparse MSIX firmado).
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
- Textos en **español** e **inglés** (según el idioma del sistema; se puede forzar con `THROW_TRASH_LANG=es` o `THROW_TRASH_LANG=en`).

En Linux se han probado KIO y el lanzamiento en X11 virtual. Faltan pruebas visuales nativas en los demás gestores y compositores.

**Pendiente de validar en una máquina Windows 11 física:** registro COM en el Explorador, extracción visual del icono o miniatura, superposición transparente con DirectComposition, teclado `Esc` en la superposición y registro del sparse package. El código Windows se ha comprobado con `cargo check` para `x86_64-pc-windows-gnu` y las pruebas del motor pasan en Linux; este entorno de desarrollo es Linux. No hay releases publicadas todavía.

## Instalar con IA

```text
Instala Lanzar a la papelera para mi usuario desde el repositorio. Usa Rust
1.100.1 y cargo test --workspace --locked. En Linux compila throw-trash en
release y ejecuta python3 packaging/linux/install.py. Comprueba los gestores
detectados y avisa si faltan los módulos de Python. En Windows 11 usa la
integración moderna con el MSIX firmado y comprueba el paquete registrado.
Si falta el certificado o el paquete, detente y avísame. No instales
certificados, no cambies asociaciones ni cierres el gestor sin permiso.
Prueba solo con --demo o archivos temporales.
```

## Instalación manual

### Linux

**Desde el paquete Linux:** descomprime el `.tar.gz`, entra en `throw-trash` y ejecuta `python3 install.py`. Para quitarlo usa `python3 install.py --uninstall`. Se necesita Python 3.9 o posterior y una sesión gráfica. El binario requiere bibliotecas del sistema compatibles con el equipo de compilación.

**Desde el repositorio:**

```bash
cargo build --release --locked -p throw-trash
python3 packaging/linux/install.py
```

El instalador escribe en `$XDG_DATA_HOME` (por defecto `~/.local/share`) y, para Thunar, en `$XDG_CONFIG_HOME/Thunar/uca.xml` (por defecto `~/.config/Thunar/uca.xml`). Detecta ejecutables en el `PATH`. Cierra y vuelve a abrir el gestor, incluidos sus procesos en segundo plano, si no aparece el cambio.

| Gestor | Integración y requisitos |
|---|---|
| Dolphin y vistas de carpetas de Plasma | Menú de servicio KIO de primer nivel. También se instala si se detecta `plasmashell`. |
| Nautilus | Proveedor de menú. Requiere `nautilus-python` o `python3-nautilus` según la distribución. |
| Nemo | Acción de Nemo. |
| Thunar | Acción personalizada de `thunar-uca`. Cierra su editor de acciones antes de instalar. |
| Caja | Proveedor de menú. Requiere `caja-python` o `python3-caja`. |
| PCManFM-Qt | Acción de `libfm-qt` en `file-manager/actions`. |
| Cajonera | Ya incorpora una acción propia. El instalador conserva esa integración. |

Para gestores instalados más tarde, repite el instalador. Puedes seleccionar uno o varios con `--manager dolphin --manager nemo`, o registrar los seis mediante `--all`. Las versiones aisladas en contenedores pueden carecer de acceso al ejecutable o a las extensiones del usuario. La colocación final de la acción depende de cada gestor. El fondo del escritorio solo la ofrece si usa uno de estos mecanismos para los iconos de archivos.

```bash
# Probar sin tocar archivos
./target/release/throw-trash --demo
# Forzar la ventana alternativa
THROW_TRASH_FULLSCREEN=1 ./target/release/throw-trash --demo
# Desinstalar todas las integraciones y el binario
python3 packaging/linux/install.py --uninstall
# Generar el paquete en packaging/out
./packaging/linux/package.sh
```

Para integrar otro gestor que permita comandos personalizados, llama a `"$HOME/.local/share/throw-trash/throw-trash" --files` seguido de una o varias **rutas locales absolutas**, cada ruta como argumento independiente. Adapta la ruta si usas `XDG_DATA_HOME` y la sintaxis de selección al gestor. No uses `sh -c` con nombres interpolados.

La superposición usa X11 o `zwlr_layer_shell_v1` en Wayland. Cuando el compositor no publica ese protocolo, se solicita una ventana transparente a pantalla completa. El compositor decide si concede transparencia, foco y pantalla completa. Linux usa un icono genérico, una posición inicial fija y la papelera de FreeDesktop. Al encestar se comprueba que las rutas sigan identificando los mismos elementos. Si hay un error de reciclaje, se informa por stderr y, si está disponible, `notify-send`. Una selección puede reciclarse parcialmente si falla un elemento.

### Windows 11 x64: menú principal

La compilación normal del instalador requiere un PFX de firma de código. Usa PowerShell x64, Rust MSVC 1.100.1, Visual Studio Build Tools con C++, Windows SDK e Inno Setup 6. El `publisher` de `packaging\windows\app.manifest` debe coincidir exactamente con el sujeto del certificado y con `-Publisher`. Compila de nuevo si lo cambias. Desde la raíz:

```powershell
.\packaging\windows\build-installer.ps1 -CertPfx $pfx -CertPassword $password -Publisher $publisher
```

Sustituye las variables por la ruta, contraseña y sujeto de tu certificado. El instalador de `packaging\out` incluye el MSIX firmado. En Windows 11 registra `IExplorerCommand` mediante `Add-AppxPackage -ExternalLocation`, comprueba el manifiesto registrado y retira el registro clásico anterior. Un fallo de registro se muestra como error. En Windows 10 usa el menú clásico. La firma de este paso cubre el paquete de identidad; para distribución se recomienda también firmar los binarios y el instalador.

**Desarrollo local en Windows 11** con la identidad predeterminada `CN=ThrowToTrash Dev`:

```powershell
$password = [guid]::NewGuid().ToString("N")
.\packaging\windows\make-dev-cert.ps1 -Password $password
.\packaging\windows\build-installer.ps1 -CertPfx .\packaging\out\ThrowToTrash.Dev.pfx -CertPassword $password
```

El script genera el certificado de desarrollo y exporta el PFX privado y el CER público. No los distribuyas. Para probar ese MSIX en un equipo propio, Windows debe confiar en el certificado. Solo si decides confiar en el CER que acabas de generar, revisa su huella y ejecuta en PowerShell como administrador:

```powershell
$cert = Get-PfxCertificate .\packaging\out\ThrowToTrash.Dev.cer
$cert | Format-List Subject, Thumbprint
Import-Certificate -FilePath .\packaging\out\ThrowToTrash.Dev.cer -CertStoreLocation Cert:\LocalMachine\TrustedPeople
```

Ejecuta el instalador como usuario normal. Para instalar directamente desde la compilación, usa en su lugar:

```powershell
.\packaging\windows\install.ps1 -ModernOnly -PackagePath .\packaging\out\ThrowToTrash.Identity.msix
```

Comprueba `Get-AppxPackage -Name ThrowToTrash | Format-List PackageFullName, Status` y haz clic derecho en un archivo y una carpeta locales. Si el Explorador mantiene el menú anterior, cierra sesión y vuelve a entrar. Desinstala desde Aplicaciones instaladas o, si usaste el script, con `.\packaging\windows\install.ps1 -Uninstall`. La desinstalación no retira certificados; para terminar la prueba, elimina únicamente el certificado de desarrollo por su huella en `LocalMachine\TrustedPeople` y `CurrentUser\My`, y protege o elimina el PFX.

### Windows: alternativa clásica sin certificado

```powershell
cargo build --release --locked -p throw-trash -p throw-trash-shell
.\packaging\windows\install.ps1 -NoModern
# O construir un instalador exclusivamente clásico:
.\packaging\windows\build-installer.ps1 -ClassicOnly
```

En Windows 11 este modo aparece dentro de **Mostrar más opciones**. El ejecutable de prueba es `.\target\release\throw-trash.exe --demo`.

## Uso

Con la extensión instalada:

1. Haz clic derecho sobre uno o varios archivos o carpetas en el gestor de archivos.
2. Elige **Lanzar a la papelera** / **Throw to Trash** (en el primer menú de Windows 11 con el paquete registrado).
3. Arrastra hacia arriba y suelta para lanzar la bola. Si falla, la bola queda en pantalla y puedes volver a arrastrarla; la papelera mantiene su posición.
4. Si encesta, la bola cae dentro de la papelera hasta el fondo y entonces la selección se mueve a la Papelera de reciclaje. `Esc`, clic derecho o la **X** cierran sin tocar nada; una vez que la bola entra por la boca ya no se puede cancelar.

La utilidad solo se ejecuta durante el lanzamiento y el reciclaje.

## Cómo funciona

En Linux el gestor pasa las rutas directamente a `throw-trash --files`. En Windows el puente usa una tubería. En ambos sistemas se solicita `rune::orderly_exit()` para que `app.run()` devuelva el control y se pueda comprobar el resultado antes del reciclaje.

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
python3 packaging/linux/test_install.py
cargo build -p throw-trash
./target/debug/throw-trash --demo
```

## Estructura

```text
crates/throw-trash-core   Física, protocolo de selección e i18n (sin Rune)
crates/throw-trash        Binario Rune, superposición, icono de Windows y reciclaje
crates/throw-trash-shell  DLL COM para el Explorador (solo Windows)
packaging/linux           Instalador por usuario, pruebas y empaquetado
packaging/windows         Instalador Inno, sparse MSIX, scripts de firma e iconos
assets/throw              Bola de papel, papelera y efectos de sonido WAV
locales                   Textos en español e inglés
```

## Límites conocidos

- Linux necesita una integración por gestor. La posición del menú y la compatibilidad con accesos remotos dependen del gestor.
- Windows 11 moderno requiere el paquete firmado; la extensión clásica funciona sin certificado pero queda en **Mostrar más opciones**.
- La selección debe contener rutas del sistema de archivos; los elementos virtuales sin ruta (por ejemplo, accesos de la Papelera o «Este equipo») se omiten.
- No se admite arrastrar y soltar desde el escritorio ni extensiones de Finder todavía; la arquitectura de superposición está separada para poder añadirlas.
- Pendiente de validar en una máquina Windows 11 física: registro COM en el Explorador, extracción visual del icono, superposición transparente con DirectComposition, teclado `Esc` y registro del sparse package.

---

<p align="center"><a href="https://github.com/javicordero"><strong>Javier Cordero</strong></a></p>
