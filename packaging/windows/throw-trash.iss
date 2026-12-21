; Per-user installer for Lanzar a la papelera / Throw to Trash (Inno Setup 6).
; Classic Explorer integration needs no certificate. If a signed sparse package
; exists in ..\out\ThrowToTrash.Identity.msix at compile time, Inno includes it
; and install.ps1 registers it for the Windows 11 modern context menu.
; Build after `cargo build --release --locked -p throw-trash -p throw-trash-shell`.

#define AppName "Lanzar a la papelera"
#define AppVersion "0.1.0"
#define AppPublisher "Throw to Trash"
#define AppExeName "throw-trash.exe"

[Setup]
AppId={{B7D8E4A2-6C3F-4B9D-8A5E-2F1C7D9E4A63}
AppName={#AppName}
AppVersion={#AppVersion}
AppVerName={#AppName} {#AppVersion}
AppPublisher={#AppPublisher}
DefaultDirName={localappdata}\Programs\lanzar-a-la-papelera
DisableDirPage=yes
DefaultGroupName={#AppName}
DisableProgramGroupPage=yes
AllowNoIcons=yes
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
CloseApplications=no
RestartApplications=no
UsePreviousAppDir=yes
ChangesAssociations=no
ChangesEnvironment=no
OutputDir=..\out
OutputBaseFilename=ThrowToTrash-{#AppVersion}-x64-setup
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
ShowLanguageDialog=yes
LanguageDetectionMethod=none
UsePreviousLanguage=no
UninstallDisplayName={#AppName} {#AppVersion} (x64)
SetupIconFile=throw-trash.ico
UninstallDisplayIcon={app}\{#AppExeName}
VersionInfoVersion={#AppVersion}.0
VersionInfoProductVersion={#AppVersion}.0
VersionInfoCompany={#AppPublisher}
VersionInfoDescription={#AppName} Setup
VersionInfoProductName={#AppName}

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "spanish"; MessagesFile: "compiler:Languages\Spanish.isl"

[Files]
Source: "..\..\target\release\throw-trash.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\target\release\throw-trash-shell.dll"; DestDir: "{app}"; Flags: ignoreversion
Source: "install.ps1"; DestDir: "{app}"; Flags: ignoreversion
Source: "Assets\*"; DestDir: "{app}\Assets"; Flags: ignoreversion
Source: "..\out\ThrowToTrash.Identity.msix"; DestDir: "{app}"; Flags: ignoreversion skipifsourcedoesntexist

[Run]
Filename: "powershell.exe"; Parameters: "-NoLogo -NoProfile -NonInteractive -WindowStyle Hidden -ExecutionPolicy Bypass -File ""{app}\install.ps1"" -SourceDir ""{app}"" -InstallDir ""{app}"" -NoCopy"; StatusMsg: "Registering the Explorer context menu..."; Flags: runhidden waituntilterminated

[UninstallRun]
Filename: "powershell.exe"; Parameters: "-NoLogo -NoProfile -NonInteractive -WindowStyle Hidden -ExecutionPolicy Bypass -File ""{app}\install.ps1"" -InstallDir ""{app}"" -Uninstall -NoCopy"; RunOnceId: "UnregisterThrowToTrash"; Flags: runhidden waituntilterminated

[UninstallDelete]
Type: filesandordirs; Name: "{app}\Assets"