; Per-user installer for Lanzar a la papelera / Throw to Trash (Inno Setup 6).
; Modern builds use the signed identity on Windows 11 and classic COM on Windows 10.
; Build after `cargo build --release --locked -p throw-trash -p throw-trash-shell`.

#define AppName "Lanzar a la papelera"
#define AppVersion "1.1.0"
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
Source: "..\..\target\release\throw_trash_shell.dll"; DestDir: "{app}"; DestName: "throw-trash-shell.dll"; Flags: ignoreversion
Source: "install.ps1"; DestDir: "{app}"; Flags: ignoreversion
Source: "Assets\*.png"; DestDir: "{app}\Assets"; Flags: ignoreversion
#ifdef Modern
Source: "..\out\ThrowToTrash.Identity.msix"; DestDir: "{app}"; Flags: ignoreversion
#endif

[UninstallRun]
Filename: "{sys}\WindowsPowerShell\v1.0\powershell.exe"; Parameters: "-NoLogo -NoProfile -NonInteractive -ExecutionPolicy Bypass -File ""{app}\install.ps1"" -InstallDir ""{app}"" -Uninstall -NoCopy"; RunOnceId: "UnregisterThrowToTrash"; Flags: runhidden waituntilterminated

[Code]
procedure CurStepChanged(CurStep: TSetupStep);
var
  Params, Mode: String;
  ResultCode: Integer;
  Version: TWindowsVersion;
begin
  if CurStep <> ssPostInstall then Exit;
  Mode := '-NoModern';
#ifdef Modern
  GetWindowsVersionEx(Version);
  if Version.Build >= 22000 then Mode := '-ModernOnly';
#endif
  Params := '-NoLogo -NoProfile -NonInteractive -ExecutionPolicy Bypass -File "' +
    ExpandConstant('{app}\install.ps1') + '" -InstallDir "' + ExpandConstant('{app}') +
    '" -NoCopy ' + Mode;
  if not Exec(ExpandConstant('{sys}\WindowsPowerShell\v1.0\powershell.exe'), Params,
              '', SW_HIDE, ewWaitUntilTerminated, ResultCode) or (ResultCode <> 0) then
    RaiseException('Explorer registration failed. Check MSIX certificate trust and run install.ps1 ' + Mode + ' in PowerShell for details.');
end;
