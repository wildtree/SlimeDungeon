; スライムダンジョンのWindows用インストーラー(Inno Setup 7)
; packaging\windows\build.ps1 から使う。手で動かすなら:
;   ISCC.exe /DAppVersion=2.0.1 packaging\windows\slimedungeon.iss
; 記録は %APPDATA%\WildTreeJP\SlimeDungeon2 にあり、アンインストールしても消さない。

#ifndef AppVersion
  #error 版を渡してください: ISCC /DAppVersion=x.y.z slimedungeon.iss
#endif
#ifndef SourceExe
  #define SourceExe "..\..\target\release\slime_dungeon.exe"
#endif
#define AppExe "SlimeDungeon.exe"

[Setup]
AppId={{153CCDC4-31F2-40A8-BE4F-0465EC23373E}
AppName={cm:GameName}
AppVersion={#AppVersion}
AppVerName={cm:GameName} {#AppVersion}
AppPublisher=WildTreeJP
VersionInfoVersion={#AppVersion}
DefaultDirName={autopf}\SlimeDungeon
DisableProgramGroupPage=yes
SetupArchitecture=x64
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
; ふつうは自分だけに(管理者の許可なしで)入れる。全員用も選べる
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
SetupIconFile=..\icons\slimedungeon.ico
UninstallDisplayIcon={app}\{#AppExe}
OutputDir=..\..\dist
OutputBaseFilename=SlimeDungeon-{#AppVersion}-windows-x64-setup
Compression=lzma2
SolidCompression=yes
WizardStyle=modern dynamic

[Languages]
Name: "ja"; MessagesFile: "compiler:Languages\Japanese.isl"
Name: "en"; MessagesFile: "compiler:Default.isl"

[CustomMessages]
ja.GameName=スライムダンジョン
en.GameName=Slime Dungeon

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"

[Files]
Source: "{#SourceExe}"; DestDir: "{app}"; DestName: "{#AppExe}"; Flags: ignoreversion
Source: "..\licenses\windows.txt"; DestDir: "{app}"; DestName: "LICENSES.txt"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\{cm:GameName}"; Filename: "{app}\{#AppExe}"
Name: "{autodesktop}\{cm:GameName}"; Filename: "{app}\{#AppExe}"; Tasks: desktopicon

[Run]
Filename: "{app}\{#AppExe}"; Description: "{cm:LaunchProgram,{cm:GameName}}"; Flags: nowait postinstall skipifsilent
