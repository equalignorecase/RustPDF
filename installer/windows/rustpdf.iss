#ifndef AppVersion
  #define AppVersion "1.0.0"
#endif

[Setup]
AppId={{8D6B2A1E-5C4F-4E9B-9A3D-1F2E3C4B5A6D}
AppName=RustPDF
AppVersion={#AppVersion}
AppPublisher=RustPDF
AppPublisherURL=https://github.com/equalignorecase/RustPDF
AppSupportURL=https://github.com/equalignorecase/RustPDF/issues
DefaultDirName={autopf}\RustPDF
DefaultGroupName=RustPDF
DisableProgramGroupPage=yes
OutputDir=..\..\dist
OutputBaseFilename=RustPDF-v{#AppVersion}-windows-x64-setup
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
PrivilegesRequiredOverridesAllowed=dialog

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "..\..\target\release\rustpdf.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\lib\pdfium.dll"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\RustPDF"; Filename: "{app}\rustpdf.exe"
Name: "{autodesktop}\RustPDF"; Filename: "{app}\rustpdf.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\rustpdf.exe"; Description: "{cm:LaunchProgram,RustPDF}"; Flags: nowait postinstall skipifsilent
