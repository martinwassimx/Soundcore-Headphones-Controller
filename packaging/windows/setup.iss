#define AppName "Ma Soundcore Headphones Controller"
#define ShortcutName "Ma Controller"
#define AppExeName "openscq30-gui.exe"
#define AppVersion "2.13.0"

[Setup]
AppName={#AppName}
AppVersion={#AppVersion}
VersionInfoVersion={#AppVersion}
AppCopyright=(C) Kyle Scheuing; Maintained by Martin
AppPublisher=Martin
AppPublisherURL=https://github.com/martinwassimx/Soundcore-Headphones-Controller
LicenseFile=..\..\LICENSE.txt
OutputBaseFilename=Ma-Soundcore-Headphones-Controller-Setup-{#AppVersion}
WizardStyle=modern
DefaultDirName={autopf}\{#AppName}
DefaultGroupName={#ShortcutName}
DisableProgramGroupPage=auto
SetupIconFile=..\..\gui\resources\com.oppzippy.OpenSCQ30.ico
UninstallDisplayIcon={app}\{#AppExeName}
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
PrivilegesRequiredOverridesAllowed=dialog commandline

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "arabic"; MessagesFile: "compiler:Languages\Arabic.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "root\*"; DestDir: "{app}"; Flags: recursesubdirs ignoreversion

[Icons]
Name: "{group}\{#ShortcutName}"; Filename: "{app}\{#AppExeName}"
Name: "{autodesktop}\{#ShortcutName}"; Filename: "{app}\{#AppExeName}"; Tasks: desktopicon

[Run]
Filename: "{app}\{#AppExeName}"; Description: "Launch program"; Flags: nowait postinstall skipifsilent
