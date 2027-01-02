; SPDX-License-Identifier: AGPL-3.0-or-later
; Plugged's Windows installer (Inno Setup 6). Installs for all users in
; Program Files\Plugged. Setup asks for administrator rights once, to copy the
; files; Plugged itself always runs with normal rights (the launch at the end
; uses runasoriginaluser). plugged.exe carries its own C runtime
; (+crt-static), so nothing else is installed.
;
; Versions up to 0.3.1 installed to %LOCALAPPDATA%\Programs\Plugged. Setup
; doesn't remove those: it runs as administrator, and their uninstaller is in
; a folder any program can write to. It says they're there, and the user
; removes them in Settings. Settings in %APPDATA%\Plugged are never touched.
;
; Built by .github/workflows/release.yml:
;   iscc /DAppVersion=0.1.0 /DSourceDir=..\..\dist\Plugged packaging\windows\plugged.iss

#ifndef AppVersion
  #define AppVersion "0.0.0"
#endif
#ifndef SourceDir
  #define SourceDir "..\..\dist\Plugged"
#endif

[Setup]
AppId={{9E4C2B71-5A3D-4F86-B0E2-7C1D8A6F3B54}
AppName=Plugged
AppVersion={#AppVersion}
AppVerName=Plugged {#AppVersion}
AppPublisher=Plugged contributors
AppPublisherURL=https://github.com/TriptoAfsin/plugged
AppSupportURL=https://github.com/TriptoAfsin/plugged/issues
AppUpdatesURL=https://github.com/TriptoAfsin/plugged/releases
DefaultDirName={autopf}\Plugged
; Always Program Files, even when an older version lives in AppData.
UsePreviousAppDir=no
DefaultGroupName=Plugged
DisableProgramGroupPage=yes
PrivilegesRequired=admin
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.17763
OutputDir=..\..\dist
OutputBaseFilename=Plugged_{#AppVersion}_x64_setup
SetupIconFile=plugged.ico
UninstallDisplayIcon={app}\plugged.exe
UninstallDisplayName=Plugged
LicenseFile=..\..\LICENSE
Compression=lzma2/ultra64
SolidCompression=yes
WizardStyle=modern
CloseApplications=yes
; The plugged command task changes the PATH: tell Explorer, so new terminals
; see it (after uninstalling too).
ChangesEnvironment=yes
; The uninstaller looks in the user's Startup folder, and only looks.
UsedUserAreasWarning=no
RestartApplications=no

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked
Name: "addtopath"; Description: "Add the plugged command to the terminal"; Flags: unchecked

[Files]
Source: "{#SourceDir}\plugged.exe"; DestDir: "{app}"; Flags: ignoreversion
; The CPU temperature sensor (crate plugged-sensor). Only copied: Settings ›
; Live stats adds it when the user asks.
Source: "{#SourceDir}\plugged-sensor.exe"; DestDir: "{app}"; Flags: ignoreversion
; The plugged command (crate plugged-cli): a console program, since the
; windowed plugged.exe can't print to a terminal.
Source: "{#SourceDir}\bin\plugged.exe"; DestDir: "{app}\bin"; Flags: ignoreversion
Source: "{#SourceDir}\README.md"; DestDir: "{app}"; DestName: "README.txt"
Source: "..\..\LICENSE"; DestDir: "{app}"; DestName: "LICENSE.txt"
Source: "..\..\NOTICE"; DestDir: "{app}"; DestName: "NOTICE.txt"

[Icons]
Name: "{autoprograms}\Plugged"; Filename: "{app}\plugged.exe"; AppUserModelID: "io.github.TriptoAfsin.Plugged"
Name: "{autodesktop}\Plugged"; Filename: "{app}\plugged.exe"; Tasks: desktopicon

[Run]
; runasoriginaluser: Plugged never runs elevated (AGENTS.md section 1), even
; when started from the elevated installer.
Filename: "{app}\plugged.exe"; Description: "{cm:LaunchProgram,Plugged}"; Flags: nowait postinstall skipifsilent runasoriginaluser

[UninstallRun]
; Takes the sensor's service away if it was added; does nothing otherwise.
Filename: "{app}\plugged-sensor.exe"; Parameters: "uninstall"; RunOnceId: "Sensor"; Flags: runhidden waituntilterminated skipifdoesntexist

[Code]
{ The plugged command on the PATH: the system PATH for an all-users install
  (HKLM ... Session Manager\Environment), the user PATH (HKCU\Environment)
  otherwise. Added when the "addtopath" task is chosen, removed on
  uninstall. Only Plugged's own entry is ever touched: every other entry is
  kept as it is, a missing or empty PATH is handled, and entries are compared
  ignoring case, quotes and a trailing backslash. (Adapted from Kitab
  Reader's installer.) }

const
  UserEnvKey = 'Environment';
  SystemEnvKey = 'SYSTEM\CurrentControlSet\Control\Session Manager\Environment';
  UninstKey = 'Software\Microsoft\Windows\CurrentVersion\Uninstall\{9E4C2B71-5A3D-4F86-B0E2-7C1D8A6F3B54}_is1';

function EnvRoot: Integer;
begin
  if IsAdminInstallMode then
    Result := HKEY_LOCAL_MACHINE
  else
    Result := HKEY_CURRENT_USER;
end;

function EnvKey: String;
begin
  if IsAdminInstallMode then
    Result := SystemEnvKey
  else
    Result := UserEnvKey;
end;

{ One PATH entry as compared. }
function NormEntry(S: String): String;
begin
  Result := Trim(S);
  if (Length(Result) >= 2) and (Result[1] = '"') and (Result[Length(Result)] = '"') then
    Result := Trim(Copy(Result, 2, Length(Result) - 2));
  while (Length(Result) > 0) and
        ((Result[Length(Result)] = '\') or (Result[Length(Result)] = '/')) do
    Delete(Result, Length(Result), 1);
  Result := AnsiLowercase(Result);
end;

function SameEntry(Entry, Dir: String): Boolean;
var
  E: String;
begin
  E := NormEntry(Entry);
  Result := (E <> '') and (E = NormEntry(Dir));
end;

{ Path without every entry that is Dir; Found says whether there was one. }
function PathWithout(Path, Dir: String; var Found: Boolean): String;
var
  Rest, Entry: String;
  P: Integer;
begin
  Result := '';
  Found := False;
  Rest := Path;
  repeat
    P := Pos(';', Rest);
    if P = 0 then
    begin
      Entry := Rest;
      Rest := '';
    end
    else
    begin
      Entry := Copy(Rest, 1, P - 1);
      Delete(Rest, 1, P);
    end;
    if SameEntry(Entry, Dir) then
      Found := True
    else
    begin
      if Result <> '' then
        Result := Result + ';';
      Result := Result + Entry;
    end;
  until P = 0;
end;

{ The PATH as stored (unexpanded). False if it exists but can't be read:
  then nothing is written over it. }
function ReadPath(var Path: String): Boolean;
begin
  Path := '';
  if not RegValueExists(EnvRoot, EnvKey, 'Path') then
    Result := True
  else
    Result := RegQueryStringValue(EnvRoot, EnvKey, 'Path', Path);
end;

procedure AddToPath(Dir: String);
var
  Path, Rest: String;
  Found: Boolean;
begin
  if not ReadPath(Path) then
  begin
    Log('PATH could not be read; the plugged command was not added.');
    Exit;
  end;
  { Only Found matters here: already there, nothing to do. }
  Rest := PathWithout(Path, Dir, Found);
  if Found then
    Exit;
  Rest := Path;
  while (Length(Rest) > 0) and (Rest[Length(Rest)] = ';') do
    Delete(Rest, Length(Rest), 1);
  if Trim(Rest) = '' then
    Rest := Dir
  else
    Rest := Rest + ';' + Dir;
  if RegWriteExpandStringValue(EnvRoot, EnvKey, 'Path', Rest) then
    Log('Added to PATH: ' + Dir)
  else
    Log('Could not add to PATH: ' + Dir);
end;

procedure RemoveFromPath(Dir: String);
var
  Path, Kept: String;
  Found: Boolean;
begin
  if not ReadPath(Path) then
    Exit;
  Kept := PathWithout(Path, Dir, Found);
  if not Found then
    Exit;
  if Trim(Kept) = '' then
    Found := RegDeleteValue(EnvRoot, EnvKey, 'Path')
  else
    Found := RegWriteExpandStringValue(EnvRoot, EnvKey, 'Path', Kept);
  if Found then
    Log('Removed from PATH: ' + Dir)
  else
    Log('Could not remove from PATH: ' + Dir);
end;

{ ---- An older install in AppData ---------------------------------------- }

{ Setup runs as administrator, so it must never run, or act on, anything a
  program with ordinary rights can write: HKCU, and the old copy's folder in
  AppData with the uninstaller in it. It only looks whether there's an old
  entry, and leaves removing it to the user, whose Settings runs the old
  uninstaller without administrator rights. }
var
  OldAllUsersDir: String;

{ Where an earlier all-users install is, if not where this one goes. Read
  before this install takes over its entry; only ever shown. }
function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  Dir: String;
begin
  Result := '';
  if RegQueryStringValue(HKEY_LOCAL_MACHINE, UninstKey, 'InstallLocation', Dir) then
    if (NormEntry(Dir) <> '') and not SameEntry(Dir, ExpandConstant('{app}')) and DirExists(Dir) then
      OldAllUsersDir := Dir;
end;

procedure MentionOldCopy;
begin
  if OldAllUsersDir <> '' then
  begin
    Log('An earlier all-users install is in ' + OldAllUsersDir + '; left alone.');
    SuppressibleMsgBox('An earlier copy of Plugged is still in this folder:' + #13#10 +
      OldAllUsersDir + #13#10#13#10 + 'Plugged no longer uses it, so you can delete it. Your settings are kept.',
      mbInformation, MB_OK, IDOK);
  end;
  if RegKeyExists(HKEY_CURRENT_USER, UninstKey) then
  begin
    Log('An earlier per-user install is still registered; left alone.');
    SuppressibleMsgBox('An earlier copy of Plugged is still installed in your user folder. ' +
      'You can remove it in Settings > Apps > Installed apps: of the two Plugged entries, ' +
      'it is the one with the older version. Your settings are kept.',
      mbInformation, MB_OK, IDOK);
  end;
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if (CurStep = ssPostInstall) and WizardIsTaskSelected('addtopath') then
    AddToPath(ExpandConstant('{app}\bin'));
  if CurStep = ssPostInstall then
    MentionOldCopy;
end;

{ Settings > Startup > Start when I sign in puts a shortcut in the user's
  Startup folder. The uninstaller runs as administrator and any program can
  write to that folder, so deleting there could be redirected to another
  file: say it's there, and leave it to the user. }
procedure MentionStartup;
begin
  if FileExists(ExpandConstant('{userstartup}\Plugged.lnk')) then
  begin
    Log('A shortcut is still in the Startup folder; left alone.');
    SuppressibleMsgBox('Plugged is still set to start when you sign in. To stop that, press Windows+R, ' +
      'enter shell:startup, and delete the Plugged shortcut in the folder that opens.',
      mbInformation, MB_OK, IDOK);
  end;
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep = usPostUninstall then
  begin
    RemoveFromPath(ExpandConstant('{app}\bin'));
    MentionStartup;
  end;
end;
