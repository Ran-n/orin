#ifndef AppVersion
  #error AppVersion is required
#endif
#ifndef AppBinary
  #error AppBinary is required
#endif
#ifndef AppIcon
  #error AppIcon is required
#endif
#ifndef DistDir
  #error DistDir is required
#endif
; The installer test passes its own AppId and AppName, so it can run beside a real installation.
#ifndef AppId
  #define AppId "{{A79D4647-CB82-4B48-90B2-18D32F8A43C5}"
#endif
#ifndef AppName
  #define AppName "Orin"
#endif

[Setup]
AppId={#AppId}
AppName={#AppName}
AppVersion={#AppVersion}
AppPublisher=Breren
AppPublisherURL=https://github.com/Ran-n/orin
DefaultDirName={localappdata}\Programs\Orin
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.17763
DisableProgramGroupPage=yes
OutputDir={#DistDir}
OutputBaseFilename=orin-{#AppVersion}-windows-x86_64-setup
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
SetupIconFile={#AppIcon}
UninstallDisplayName={#AppName}
UninstallDisplayIcon={app}\orin.exe
CloseApplications=yes
RestartApplications=no

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "{#AppBinary}"; DestDir: "{app}"; DestName: "orin.exe"; Flags: ignoreversion

[Icons]
Name: "{userprograms}\{#AppName}"; Filename: "{app}\orin.exe"
Name: "{userdesktop}\{#AppName}"; Filename: "{app}\orin.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\orin.exe"; Description: "{cm:LaunchProgram,{#AppName}}"; Flags: nowait postinstall skipifsilent

; What an update that was stopped half-way, or one another window kept a file of, leaves beside the program.
[UninstallDelete]
Type: files; Name: "{app}\orin.orin-update-backup-*.exe"
Type: files; Name: "{app}\.orin.*.__relocated__.exe"
Type: files; Name: "{app}\.orin.*.__temp__.exe"
Type: files; Name: "{app}\.orin.*.__selfdelete__.exe"
