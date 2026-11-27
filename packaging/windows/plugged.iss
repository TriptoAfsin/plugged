; SPDX-License-Identifier: AGPL-3.0-or-later
; Plugged's Windows installer (Inno Setup 6). Per-user: no administrator
; prompt, installed to %LOCALAPPDATA%\Programs\Plugged. plugged.exe carries
; its own C runtime (+crt-static), so nothing else is installed.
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
DefaultDirName={localappdata}\Programs\Plugged
DefaultGroupName=Plugged
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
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
; The plugged command task changes the user PATH: tell Explorer, so new
; terminals see it (after uninstalling too).
ChangesEnvironment=yes
RestartApplications=no

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked
Name: "addtopath"; Description: "Add the plugged command to the terminal"; Flags: unchecked

[Files]
Source: "{#SourceDir}\plugged.exe"; DestDir: "{app}"; Flags: ignoreversion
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
Filename: "{app}\plugged.exe"; Description: "{cm:LaunchProgram,Plugged}"; Flags: nowait postinstall skipifsilent

[Code]
{ The plugged command on the user PATH (HKCU\Environment Path): added when
  the "addtopath" task is chosen, removed on uninstall. Only Plugged's own
  entry is ever touched: every other entry is kept as it is, a missing or
  empty PATH is handled, and entries are compared ignoring case, quotes and
  a trailing backslash. (Adapted from Kitab Reader's installer.) }

const
  EnvKey = 'Environment';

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

{ The user's PATH as stored (unexpanded). False if it exists but can't be
  read: then nothing is written over it. }
function ReadUserPath(var Path: String): Boolean;
begin
  Path := '';
  if not RegValueExists(HKEY_CURRENT_USER, EnvKey, 'Path') then
    Result := True
  else
    Result := RegQueryStringValue(HKEY_CURRENT_USER, EnvKey, 'Path', Path);
end;

procedure AddToPath(Dir: String);
var
  Path, Rest: String;
  Found: Boolean;
begin
  if not ReadUserPath(Path) then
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
  if RegWriteExpandStringValue(HKEY_CURRENT_USER, EnvKey, 'Path', Rest) then
    Log('Added to PATH: ' + Dir)
  else
    Log('Could not add to PATH: ' + Dir);
end;

procedure RemoveFromPath(Dir: String);
var
  Path, Kept: String;
  Found: Boolean;
begin
  if not ReadUserPath(Path) then
    Exit;
  Kept := PathWithout(Path, Dir, Found);
  if not Found then
    Exit;
  if Trim(Kept) = '' then
    Found := RegDeleteValue(HKEY_CURRENT_USER, EnvKey, 'Path')
  else
    Found := RegWriteExpandStringValue(HKEY_CURRENT_USER, EnvKey, 'Path', Kept);
  if Found then
    Log('Removed from PATH: ' + Dir)
  else
    Log('Could not remove from PATH: ' + Dir);
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if (CurStep = ssPostInstall) and WizardIsTaskSelected('addtopath') then
    AddToPath(ExpandConstant('{app}\bin'));
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep = usPostUninstall then
    RemoveFromPath(ExpandConstant('{app}\bin'));
end;
