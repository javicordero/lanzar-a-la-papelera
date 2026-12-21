# Lanzar a la papelera · Throw to Trash

Utilidad independiente para escritorio que añade una acción al menú contextual del
explorador de archivos: al elegirla aparece una superposición a pantalla completa
con una bola de papel arrugada y una papelera de malla. El archivo o carpeta
seleccionados solo se envían a la Papelera cuando la bola cae dentro de la papelera
y llega hasta el fondo. La papelera ya contiene bolas de papel arrugadas de distintos
colores y tamaños para que no parezca vacía.

No depende de Cajonera y puede instalarse por separado.

- En **Windows 11** aparece en el menú moderno si se instala el paquete firmado
  (sparse MSIX); sin certificado se instala la extensión COM clásica y aparece en
  **Mostrar más opciones**.
- El texto del menú y de la superposición está disponible en **español** e **inglés**.
- Al encestar la bola sigue cayendo tras la malla hasta el fondo de la papelera y
  solo entonces se manda la selección a la **Papelera de reciclaje** de Windows.
  Si se cancela o se falla, no se toca ningún archivo.
- Efectos de sonido incluidos: arrugado al formarse la bola, silbido al lanzarla,
  rebotes en el suelo, bordes y paredes de la papelera, entrada por la boca y golpe
  en el fondo de la papelera. El volumen de los rebotes sigue la fuerza del impacto.
- La superposición solo muestra el botón **X**, el texto **Pulsa Esc para salir**
  / **Press Esc to exit**, la bola y la papelera. La papelera arranca con cinco bolas
  de papel arrugadas de colores y tamaños distintos apiladas en el fondo, detrás de
  la malla.

## Estado

Implementado en este repositorio:

- Motor de física y UI Rune de la bola y la papelera, sin ventana principal y con
  superposición transparente a pantalla completa (`App::windowless` + `OverlaySpec`).
- Protocolo binario `TT01` por tubería de entrada estándar para transmitir la
  selección y la posición inicial.
- Puente COM de Windows:
  - `IContextMenu` + `IShellExtInit` clásico, registrable por usuario sin certificado.
  - `IExplorerCommand` para el menú moderno de Windows 11 mediante sparse package.
- Instalador Inno Setup por usuario, scripts de empaquetado y firma, y manifiesto
  de identidad MSIX de ejemplo.
- Extracción del icono o miniatura real con `IShellItemImageFactory` y reciclaje
  mediante `IFileOperation` (crate `trash`).

Pendiente de validar en una máquina Windows 11 física: registro COM en Explorer,
extracción visual del icono, superposición transparente con DirectComposition,
teclado `Esc` en la superposición y registro del sparse package. El código Windows
se ha comprobado con `cargo check` para `x86_64-pc-windows-gnu` y las pruebas del
motor pasan en Linux; este entorno de desarrollo es Linux.

## Uso

Una vez instalada la utilidad:

1. Haz clic derecho sobre uno o varios archivos o carpetas en el Explorador.
2. Elige **Lanzar a la papelera** / **Throw to Trash**.
3. Arrastra hacia arriba y suelta para lanzar la bola. Si falla, la bola queda en
   pantalla y puedes volver a arrastrarla; la papelera mantiene su posición.
4. Si encesta, la bola cae dentro de la papelera hasta el fondo y la selección se
   mueve a la Papelera de reciclaje. `Esc`, clic derecho o la **X** cierran sin
   tocar nada; una vez que la bola entra por la boca ya no se puede cancelar.

No se abre la ventana principal de ninguna aplicación: solo la superposición.

## Compilar

Requisitos: Rust **1.100.1** (fijado en `rust-toolchain.toml`). En Windows se usa
MSVC y el Windows SDK para el icono, el manifiesto y el empaquetado.

```powershell
cargo test --workspace
cargo build --release --locked -p throw-trash -p throw-trash-shell
```

En Linux, para pruebas de la superposición o del motor:

```bash
cargo test --workspace
cargo build -p throw-trash
./target/debug/throw-trash --demo
```

`--demo` abre la superposición con una selección ficticia sin modificar archivos.
Para generar una captura headless con Rune:

```bash
./target/debug/throw-trash --window throw-trash --snap overlay.png --size 1200x800 --scale 1
```

## Instalar en Windows

### Opción rápida: extensión clásica (sin certificado)

En PowerShell, desde la raíz del repositorio, después de compilar:

```powershell
powershell -ExecutionPolicy Bypass -File packaging\windows\install.ps1
```

El script copia `throw-trash.exe` y `throw-trash-shell.dll` a
`%LOCALAPPDATA%\Programs\lanzar-a-la-papelera`, registra la DLL bajo
`HKCU\Software\Classes` y avisa al Explorador. En Windows 11 la opción aparece en
**Mostrar más opciones**.

Desinstalar:

```powershell
powershell -ExecutionPolicy Bypass -File packaging\windows\install.ps1 -Uninstall
```

### Menú moderno de Windows 11 (sparse package firmado)

El menú principal de Windows 11 exige que el comando COM tenga identidad de paquete
y que el paquete esté firmado con un certificado de confianza en el equipo.

Para desarrollo local se puede crear un certificado autofirmado y confiarlo en
`CurrentUser\TrustedPeople`:

```powershell
powershell -ExecutionPolicy Bypass -File packaging\windows\make-dev-cert.ps1
```

Esto crea `packaging\out\ThrowToTrash.Dev.pfx` (contraseña `throwtrash-dev`) y su
`.cer` público, e importa el certificado público como de confianza.

Construir el paquete de identidad y el instalador con ese certificado:

```powershell
powershell -ExecutionPolicy Bypass -File packaging\windows\build-installer.ps1 `
  -CertPfx packaging\out\ThrowToTrash.Dev.pfx -CertPassword throwtrash-dev
```

El instalador resultante queda en `packaging\out\ThrowToTrash-0.1.0-x64-setup.exe`.
Al instalarse copia el paquete `ThrowToTrash.Identity.msix`, lo registra con
`Add-AppxPackage -ExternalLocation` y la opción aparece también en el menú moderno.

Para producción hace falta un certificado de firma de código de confianza pública
(por ejemplo, Azure Trusted Signing o uno de una CA). El `publisher` de
`packaging\windows\app.manifest` (embebido en `throw-trash.exe`) debe coincidir con
el `Identity Publisher` del paquete; por defecto ambos usan `CN=ThrowToTrash Dev`.
Si se usa otro editor, hay que actualizar `app.manifest`, reconstruir el ejecutable
y generar el paquete con el mismo valor; `build-package.ps1` comprueba que coincidan.

Después de instalar o actualizar, si el Explorador no muestra el comando, reinícialo
o cierra sesión y vuelve a entrar para que recargue la extensión.

### Instalador Inno Setup

`packaging\windows\build-installer.ps1` compila el instalador por usuario con Inno
Setup 6. Si se pasa `-CertPfx`, firma el sparse package y lo incluye; si no, genera
un instalador con la extensión clásica. El instalador registra el comando al
instalar y lo quita al desinstalar.

## Cómo funciona

```text
Explorer (clic derecho)
  └─ throw-trash-shell.dll (COM: IContextMenu clásico o IExplorerCommand empaquetado)
       ├─ enumera IShellItemArray y obtiene las rutas seleccionadas
       ├─ guarda la posición del cursor normalizada en el monitor
       └─ CreateProcessW("throw-trash.exe --throw-overlay")
            └─ tubería anónima heredada con payload TT01
                 └─ throw-trash.exe (Rune, sin ventana principal)
                      ├─ superposición transparente a pantalla completa
                      ├─ icono real del primer elemento + animación a bola
                      └─ si encesta: IFileOperation -> Papelera de reciclaje
```

- La DLL no hace trabajo pesado en el hilo de interfaz de Explorer: enumera la
  selección, lanza el proceso y escribe el payload en un hilo corto.
- El payload incluye las rutas como unidades UTF-16 y la posición inicial
  normalizada respecto al monitor bajo el cursor. El formato está en
  `crates/throw-trash-core/src/payload.rs`.
- Explorer no expone el rectángulo exacto de la fila o icono seleccionado a una
  extensión del menú contextual. Por eso la superposición muestra una copia del
  icono o miniatura reales (obtenida del shell con `IShellItemImageFactory`) desde
  la zona del clic; dentro de Cajonera se pliega el icono real de la fila.

## Estructura

```text
crates/throw-trash-core   Física, protocolo de selección e i18n (sin Rune)
crates/throw-trash        Binario Rune, superposición, icono de Windows y reciclaje
crates/throw-trash-shell  DLL COM para Explorer (solo Windows)
packaging/windows          Instalador Inno, sparse MSIX, scripts de firma e iconos
assets/throw               Bola de papel y papelera
```

## Límites conocidos

- La integración con Explorer solo está implementada para Windows.
- Windows 11 moderno requiere el paquete firmado; la extensión clásica funciona
  sin certificado pero queda en «Mostrar más opciones».
- La selección debe contener rutas del sistema de archivos; los elementos virtuales
  sin ruta (por ejemplo, accesos de la Papelera o «Este equipo») se omiten.
- No se admite arrastrar y soltar desde el escritorio ni extensiones de Finder
  todavía; la arquitectura de superposición está separada para poder añadirlas.