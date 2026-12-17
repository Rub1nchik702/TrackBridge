#ifndef MyAppVersion
  #define MyAppVersion "1.15.4"
#endif
#ifndef MyStageDir
  #define MyStageDir "..\dist\TrackBridge"
#endif

[Setup]
AppId={{9A7B2E4C-4D3F-4E91-9E5A-8B6C7D1E2F3A}
AppName=TrackBridge
AppVersion={#MyAppVersion}
AppVerName=TrackBridge {#MyAppVersion}
AppPublisher=Rub1nchik
AppPublisherURL=https://github.com/Rub1nchik702/TrackBridge
AppSupportURL=https://github.com/Rub1nchik702/TrackBridge/issues
DefaultDirName={localappdata}\TrackBridge
DefaultGroupName=TrackBridge
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
SetupIconFile=..\assets\TrackBridge.ico
UninstallDisplayIcon={app}\TrackBridge.exe
LicenseFile=..\LICENSE.txt
CloseApplications=yes
RestartApplications=no
OutputDir=..\dist
OutputBaseFilename=TrackBridge-{#MyAppVersion}-setup

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "russian"; MessagesFile: "compiler:Languages\Russian.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"

[Files]
Source: "{#MyStageDir}\TrackBridge.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#MyStageDir}\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#MyStageDir}\README.html"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#MyStageDir}\LICENSE.txt"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#MyStageDir}\THIRD-PARTY-NOTICES.txt"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#MyStageDir}\CHANGELOG.md"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\TrackBridge"; Filename: "{app}\TrackBridge.exe"
Name: "{autodesktop}\TrackBridge"; Filename: "{app}\TrackBridge.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\TrackBridge.exe"; Description: "{cm:LaunchProgram,TrackBridge}"; Flags: nowait postinstall skipifsilent

[Code]
procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  DataDir: String;
  Prompt: String;
begin
  if CurUninstallStep = usPostUninstall then
  begin
    DataDir := ExpandConstant('{userappdata}\TrackBridge');
    if DirExists(DataDir) then
    begin
      if ActiveLanguage = 'russian' then
        Prompt := 'Удалить сохранённые настройки, авторизации Twitch/Spotify, правила модерации и историю (' + DataDir + ')?'
      else
        Prompt := 'Remove saved settings, Twitch/Spotify sign-ins, moderation rules, and history (' + DataDir + ')?';
      if MsgBox(Prompt, mbConfirmation, MB_YESNO or MB_DEFBUTTON2) = IDYES then
        DelTree(DataDir, True, True, True);
    end;
  end;
end;
