; Instalador do LuminaTeX (Inno Setup 6)
; Compilar: ISCC.exe installer\luminatex.iss  ->  installer\Output\LuminaTeX-Setup.exe

#define AppName "LuminaTeX"
#define AppVersion "0.1.0"
#define Root ".."
#define TectonicExe GetEnv("LOCALAPPDATA") + "\Programs\tectonic\tectonic.exe"

[Setup]
AppId={{6C1E2B7A-4F3D-4B8E-9A51-7D2C0E9F4A11}
AppName={#AppName}
AppVersion={#AppVersion}
AppPublisher=LuminaTeX
AppPublisherURL=https://pedrohmelo027.github.io/luminatex-site/
DefaultDirName={localappdata}\Programs\{#AppName}
DefaultGroupName={#AppName}
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
OutputBaseFilename=LuminaTeX-Setup
SetupIconFile={#Root}\assets\icon.ico
UninstallDisplayIcon={app}\luminatex.exe
Compression=lzma2/ultra64
SolidCompression=yes
WizardStyle=modern
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible

[Languages]
Name: "pt"; MessagesFile: "compiler:Languages\BrazilianPortuguese.isl"

[Tasks]
Name: "desktopicon"; Description: "Criar atalho na Área de Trabalho"; GroupDescription: "Atalhos:"

[Files]
Source: "{#Root}\target\release\luminatex.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#TectonicExe}"; DestDir: "{app}"; Flags: ignoreversion
Source: "TERCEIROS.txt"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Root}\assets\fonts\*-LICENSE.txt"; DestDir: "{app}\fonts"; Flags: ignoreversion

[Icons]
Name: "{group}\{#AppName}"; Filename: "{app}\luminatex.exe"
Name: "{group}\Desinstalar {#AppName}"; Filename: "{uninstallexe}"
Name: "{userdesktop}\{#AppName}"; Filename: "{app}\luminatex.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\luminatex.exe"; Description: "Abrir o LuminaTeX"; Flags: nowait postinstall skipifsilent
