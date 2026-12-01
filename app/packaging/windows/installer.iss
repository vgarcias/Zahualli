; Inno Setup script for Zahualli Web Studio (built by packaging\build-windows.ps1)
#ifndef AppVersion
  #define AppVersion "0.1.0"
#endif
#ifndef SourceExe
  #define SourceExe "..\..\target\release\zahualli.exe"
#endif
#ifndef OutDir
  #define OutDir "..\..\dist\windows"
#endif

[Setup]
AppId={{6E0C2B1D-6F5E-4B9A-9C1E-5A3D2F7B8C40}
AppName=Zahualli Web Studio
AppVersion={#AppVersion}
AppPublisher=Zahualli
DefaultDirName={autopf}\Zahualli Web Studio
DefaultGroupName=Zahualli Web Studio
OutputDir={#OutDir}
OutputBaseFilename=ZahualliWebStudio-{#AppVersion}-setup
Compression=lzma2
SolidCompression=yes
ArchitecturesInstallIn64BitMode=x64compatible
PrivilegesRequiredOverridesAllowed=dialog
UninstallDisplayIcon={app}\ZahualliWebStudio.exe
WizardStyle=modern

[Files]
Source: "{#SourceExe}"; DestDir: "{app}"; DestName: "ZahualliWebStudio.exe"; Flags: ignoreversion

[Icons]
Name: "{group}\Zahualli Web Studio"; Filename: "{app}\ZahualliWebStudio.exe"
Name: "{autodesktop}\Zahualli Web Studio"; Filename: "{app}\ZahualliWebStudio.exe"; Tasks: desktopicon

[Tasks]
Name: "desktopicon"; Description: "Create a desktop shortcut"; Flags: unchecked

[Registry]
; "Open with" entries for web files
Root: HKA; Subkey: "Software\Classes\Applications\ZahualliWebStudio.exe\shell\open\command"; ValueType: string; ValueData: """{app}\ZahualliWebStudio.exe"" ""%1"""; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\.html\OpenWithList\ZahualliWebStudio.exe"; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\.css\OpenWithList\ZahualliWebStudio.exe"; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\.js\OpenWithList\ZahualliWebStudio.exe"; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\.php\OpenWithList\ZahualliWebStudio.exe"; Flags: uninsdeletekey

[Run]
Filename: "{app}\ZahualliWebStudio.exe"; Description: "Start Zahualli Web Studio"; Flags: nowait postinstall skipifsilent
