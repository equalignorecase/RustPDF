#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use anyhow::Result;
use dioxus::prelude::*;
use flate2::read::GzDecoder;
use std::fs::File;
use std::io;
use std::path::{Path, PathBuf};

fn exit_setup() {
    std::process::exit(0);
}

const APP_VERSION: &str = env!("RUSTPDF_VERSION");
const EMBEDDED_EXE_GZ: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/rustpdf.exe.gz"));
const EMBEDDED_DLL_GZ: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/pdfium.dll.gz"));

#[derive(Clone, Copy, PartialEq, Eq)]
enum Lang {
    En,
    Th,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Theme {
    Light,
    Dark,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    Configure,
    Installing,
    Complete,
}

fn default_install_dir() -> String {
    #[cfg(target_os = "windows")]
    {
        if let Some(local_data) = dirs::data_local_dir() {
            return local_data.join("Programs").join("RustPDF").to_string_lossy().to_string();
        }
        return "C:\\Users\\Public\\RustPDF".to_string();
    }
    #[cfg(not(target_os = "windows"))]
    {
        if let Some(home) = dirs::home_dir() {
            return home.join("Applications").join("RustPDF").to_string_lossy().to_string();
        }
        "/Applications/RustPDF".to_string()
    }
}

fn extract_gz(bytes: &[u8], dest: &Path) -> Result<()> {
    let mut decoder = GzDecoder::new(bytes);
    let mut out = File::create(dest)?;
    io::copy(&mut decoder, &mut out)?;
    Ok(())
}

#[cfg(target_os = "windows")]
fn run_powershell(script: &str) -> Result<()> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x08000000;
    let status = std::process::Command::new("powershell")
        .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", script])
        .creation_flags(CREATE_NO_WINDOW)
        .status()?;
    if !status.success() {
        return Err(anyhow::anyhow!("PowerShell step failed"));
    }
    Ok(())
}

#[cfg(target_os = "windows")]
fn create_windows_shortcuts(install_dir: &Path, start_menu: bool, desktop: bool) -> Result<()> {
    let exe = install_dir.join("rustpdf.exe");
    let exe_str = exe.to_string_lossy().replace('\'', "''");
    let dir_str = install_dir.to_string_lossy().replace('\'', "''");

    let mut script = String::from("$ws = New-Object -ComObject WScript.Shell;\n");
    if start_menu {
        script.push_str(&format!(
            "$sm = [Environment]::GetFolderPath('Programs');\n\
             $lnk = $ws.CreateShortcut((Join-Path $sm 'RustPDF.lnk'));\n\
             $lnk.TargetPath = '{exe_str}';\n\
             $lnk.WorkingDirectory = '{dir_str}';\n\
             $lnk.Description = 'RustPDF - Offline Minimal PDF Viewer & Editor';\n\
             $lnk.Save();\n"
        ));
    }
    if desktop {
        script.push_str(&format!(
            "$dk = [Environment]::GetFolderPath('Desktop');\n\
             $lnk2 = $ws.CreateShortcut((Join-Path $dk 'RustPDF.lnk'));\n\
             $lnk2.TargetPath = '{exe_str}';\n\
             $lnk2.WorkingDirectory = '{dir_str}';\n\
             $lnk2.Description = 'RustPDF - Offline Minimal PDF Viewer & Editor';\n\
             $lnk2.Save();\n"
        ));
    }
    if start_menu || desktop {
        run_powershell(&script)?;
    }
    Ok(())
}

#[cfg(target_os = "windows")]
fn register_windows_uninstaller(install_dir: &Path) -> Result<()> {
    let uninstall_exe = install_dir.join("uninstall.exe");
    if let Ok(current_exe) = std::env::current_exe() {
        let _ = std::fs::copy(current_exe, &uninstall_exe);
    }
    let dir_str = install_dir.to_string_lossy().replace('\'', "''");
    let exe_str = install_dir.join("rustpdf.exe").to_string_lossy().replace('\'', "''");
    let uninst_cmd = format!("\"{}\" --uninstall", uninstall_exe.to_string_lossy()).replace('\'', "''");

    let script = format!(
        "$key = 'HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\RustPDF';\n\
         New-Item -Path $key -Force | Out-Null;\n\
         Set-ItemProperty -Path $key -Name 'DisplayName' -Value 'RustPDF';\n\
         Set-ItemProperty -Path $key -Name 'DisplayVersion' -Value '{APP_VERSION}';\n\
         Set-ItemProperty -Path $key -Name 'Publisher' -Value 'RustPDF';\n\
         Set-ItemProperty -Path $key -Name 'DisplayIcon' -Value '{exe_str}';\n\
         Set-ItemProperty -Path $key -Name 'InstallLocation' -Value '{dir_str}';\n\
         Set-ItemProperty -Path $key -Name 'UninstallString' -Value '{uninst_cmd}';\n\
         Set-ItemProperty -Path $key -Name 'NoModify' -Type DWord -Value 1;\n\
         Set-ItemProperty -Path $key -Name 'NoRepair' -Type DWord -Value 1;\n"
    );
    run_powershell(&script)?;
    Ok(())
}

#[cfg(target_os = "windows")]
fn perform_windows_uninstall() -> Result<()> {
    let script = "\
        $key = 'HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\RustPDF';\n\
        $loc = (Get-ItemProperty -Path $key -Name 'InstallLocation' -ErrorAction SilentlyContinue).InstallLocation;\n\
        Remove-Item -Path $key -Force -ErrorAction SilentlyContinue;\n\
        $sm = Join-Path ([Environment]::GetFolderPath('Programs')) 'RustPDF.lnk';\n\
        $dk = Join-Path ([Environment]::GetFolderPath('Desktop')) 'RustPDF.lnk';\n\
        Remove-Item -Path $sm -Force -ErrorAction SilentlyContinue;\n\
        Remove-Item -Path $dk -Force -ErrorAction SilentlyContinue;\n\
        if ($loc -and (Test-Path $loc)) {\n\
            Remove-Item -Path (Join-Path $loc 'rustpdf.exe') -Force -ErrorAction SilentlyContinue;\n\
            Remove-Item -Path (Join-Path $loc 'pdfium.dll') -Force -ErrorAction SilentlyContinue;\n\
        }\n";
    run_powershell(script)?;
    Ok(())
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--uninstall") {
        #[cfg(target_os = "windows")]
        {
            let _ = perform_windows_uninstall();
        }
        return Ok(());
    }

    let config = dioxus_desktop::Config::new().with_window(
        dioxus_desktop::tao::window::WindowBuilder::new()
            .with_title("RustPDF Setup")
            .with_resizable(false)
            .with_inner_size(dioxus_desktop::tao::dpi::LogicalSize::new(540.0, 480.0)),
    );
    dioxus_desktop::launch::launch(app, vec![], config);
    Ok(())
}

fn app() -> Element {
    let mut lang = use_signal(|| Lang::En);
    let mut theme = use_signal(|| Theme::Light);
    let mut step = use_signal(|| Step::Configure);

    let mut install_dir = use_signal(default_install_dir);
    let mut create_start_menu = use_signal(|| true);
    let mut create_desktop = use_signal(|| true);

    let mut progress = use_signal(|| 0u32);
    let mut status_text = use_signal(|| String::new());
    let mut error_msg = use_signal(|| String::new());

    let l = lang();
    let th = theme();
    let cur_step = step();

    let is_th = l == Lang::Th;
    let is_preview = !cfg!(embedded_payload);

    rsx! {
        head {
            style { {include_str!("../assets/installer.css")} }
        }
        div {
            class: "setup-shell",
            "data-theme": if th == Theme::Light { "light" } else { "dark" },

            header { class: "setup-topbar",
                div { class: "brand-row",
                    div { class: "brand-icon",
                        svg {
                            width: "16", height: "16", view_box: "0 0 24 24",
                            fill: "none", stroke: "currentColor", stroke_width: "1.6",
                            stroke_linecap: "round", stroke_linejoin: "round",
                            path { d: "M14.5 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7.5L14.5 2z" }
                            polyline { points: "14 2 14 8 20 8" }
                        }
                    }
                    span { class: "brand-name", "RustPDF Setup" }
                    span { class: "version-pill", "v{APP_VERSION}" }
                }

                div { class: "topbar-controls",
                    select {
                        class: "lang-select",
                        value: if is_th { "th" } else { "en" },
                        onchange: move |evt| {
                            lang.set(if evt.value() == "th" { Lang::Th } else { Lang::En });
                        },
                        option { value: "en", "EN" }
                        option { value: "th", "ไทย" }
                    }
                    button {
                        class: "btn btn-ghost btn-icon",
                        onclick: move |_| {
                            theme.set(if theme() == Theme::Light { Theme::Dark } else { Theme::Light });
                        },
                        if th == Theme::Light {
                            svg {
                                width: "15", height: "15", view_box: "0 0 24 24",
                                fill: "none", stroke: "currentColor", stroke_width: "1.6",
                                stroke_linecap: "round", stroke_linejoin: "round",
                                path { d: "M12 3a6 6 0 0 0 9 9 9 9 0 1 1-9-9Z" }
                            }
                        } else {
                            svg {
                                width: "15", height: "15", view_box: "0 0 24 24",
                                fill: "none", stroke: "currentColor", stroke_width: "1.6",
                                stroke_linecap: "round", stroke_linejoin: "round",
                                circle { cx: "12", cy: "12", r: "4" }
                                path { d: "M12 2v2M12 20v2m-7.07-17.07 1.41 1.41m11.32 11.32 1.41 1.41M2 12h2m16 0h2M6.34 17.66l-1.41 1.41M19.07 4.93l-1.41 1.41" }
                            }
                        }
                    }
                }
            }

            main { class: "setup-body",
                div { class: "step-dots",
                    div { class: if cur_step == Step::Configure { "step-dot is-active" } else { "step-dot is-done" } }
                    div { class: match cur_step { Step::Installing => "step-dot is-active", Step::Complete => "step-dot is-done", _ => "step-dot" } }
                    div { class: if cur_step == Step::Complete { "step-dot is-active" } else { "step-dot" } }
                }

                if !error_msg().is_empty() {
                    div { class: "error-box", "{error_msg()}" }
                }

                if cur_step == Step::Configure {
                    div { class: "hero-block",
                        h1 { if is_th { "ติดตั้ง RustPDF" } else { "Install RustPDF" } }
                        p {
                            if is_th {
                                "โปรแกรมอ่านและแก้ไข PDF แบบออฟไลน์ 100% รวดเร็ว เบา และไม่ต้องใช้สิทธิ์ผู้ดูแลระบบ"
                            } else {
                                "Fast, 100% offline minimal PDF viewer and editor. Installs cleanly without administrator privileges."
                            }
                        }
                    }

                    div { class: "card-section",
                        div {
                            label { class: "field-label",
                                if is_th { "โฟลเดอร์ติดตั้ง" } else { "Install Location" }
                            }
                            div { class: "path-row",
                                input {
                                    class: "path-input",
                                    r#type: "text",
                                    value: "{install_dir()}",
                                    oninput: move |evt| install_dir.set(evt.value()),
                                }
                                button {
                                    class: "btn btn-subtle",
                                    onclick: move |_| {
                                        let title = if lang() == Lang::Th { "เลือกโฟลเดอร์ติดตั้ง" } else { "Select Install Folder" };
                                        spawn(async move {
                                            if let Some(folder) = rfd::AsyncFileDialog::new()
                                                .set_title(title)
                                                .pick_folder()
                                                .await
                                            {
                                                install_dir.set(folder.path().join("RustPDF").to_string_lossy().to_string());
                                            }
                                        });
                                    },
                                    if is_th { "เลือก..." } else { "Browse" }
                                }
                            }
                        }

                        div { class: "check-list",
                            label { class: "check-row",
                                input {
                                    r#type: "checkbox",
                                    checked: create_start_menu(),
                                    onchange: move |evt| create_start_menu.set(evt.checked()),
                                }
                                if is_th { "สร้างทางลัดใน Start Menu" } else { "Create Start Menu shortcut" }
                            }
                            label { class: "check-row",
                                input {
                                    r#type: "checkbox",
                                    checked: create_desktop(),
                                    onchange: move |evt| create_desktop.set(evt.checked()),
                                }
                                if is_th { "สร้างทางลัดบนหน้าจอ Desktop" } else { "Create Desktop shortcut" }
                            }
                        }
                    }
                } else if cur_step == Step::Installing {
                    div { class: "hero-block",
                        h1 { if is_th { "กำลังติดตั้ง RustPDF..." } else { "Installing RustPDF..." } }
                        p { if is_th { "กรุณารอสักครู่ กำลังคัดลอกไฟล์และตั้งค่าทางลัด" } else { "Please wait while files and shortcuts are being set up." } }
                    }

                    div { class: "card-section progress-card",
                        div { class: "progress-header",
                            span { class: "progress-status", "{status_text()}" }
                            span { class: "progress-pct", "{progress()}%" }
                        }
                        div { class: "progress-track",
                            div { class: "progress-fill", style: "width: {progress()}%;" }
                        }
                    }
                } else {
                    div { class: "complete-card",
                        div { class: "success-badge",
                            svg {
                                width: "24", height: "24", view_box: "0 0 24 24",
                                fill: "none", stroke: "currentColor", stroke_width: "2",
                                stroke_linecap: "round", stroke_linejoin: "round",
                                polyline { points: "20 6 9 17 4 12" }
                            }
                        }
                        h2 { if is_th { "ติดตั้ง RustPDF สำเร็จแล้ว" } else { "RustPDF is Ready" } }
                        p { style: "font-size: 13px; color: var(--text-muted);",
                            if is_th { "สามารถเปิดใช้งานได้ทันที หรือถอนการติดตั้งภายหลังได้จาก Windows Settings" }
                            else { "You can launch RustPDF now or uninstall anytime from Windows Settings." }
                        }
                        div { class: "complete-path", "{install_dir()}" }
                    }
                }
            }

            footer { class: "setup-footer",
                span { class: "footer-note",
                    if is_preview {
                        if is_th { "โหมดพรีวิว UI (ไม่เขียนไฟล์จริง)" } else { "UI Preview Mode (dry-run)" }
                    } else {
                        if is_th { "ออฟไลน์ 100% · ไม่ต้องใช้สิทธิ์ Admin" } else { "100% Offline · Per-User Install" }
                    }
                }

                div { class: "footer-actions",
                    if cur_step == Step::Configure {
                        button {
                            class: "btn btn-ghost",
                            onclick: move |_| exit_setup(),
                            if is_th { "ยกเลิก" } else { "Cancel" }
                        }
                        button {
                            class: "btn btn-primary",
                            onclick: move |_| {
                                let target_dir = PathBuf::from(install_dir());
                                let sm = create_start_menu();
                                let dk = create_desktop();
                                let thai = lang() == Lang::Th;
                                error_msg.set(String::new());
                                step.set(Step::Installing);
                                progress.set(10);

                                spawn(async move {
                                    status_text.set(if thai { "กำลังสร้างโฟลเดอร์..." } else { "Creating install directory..." }.to_string());
                                    tokio::time::sleep(std::time::Duration::from_millis(180)).await;

                                    #[cfg(all(target_os = "windows", embedded_payload))]
                                    {
                                        if let Err(e) = std::fs::create_dir_all(&target_dir) {
                                            error_msg.set(format!("Failed to create directory: {}", e));
                                            step.set(Step::Configure);
                                            return;
                                        }
                                        progress.set(35);
                                        status_text.set(if thai { "กำลังแตกไฟล์ RustPDF..." } else { "Extracting RustPDF..." }.to_string());
                                        if let Err(e) = extract_gz(EMBEDDED_EXE_GZ, &target_dir.join("rustpdf.exe")) {
                                            error_msg.set(format!("Failed to extract rustpdf.exe: {}", e));
                                            step.set(Step::Configure);
                                            return;
                                        }
                                        progress.set(70);
                                        status_text.set(if thai { "กำลังแตกไฟล์ PDFium..." } else { "Extracting PDFium..." }.to_string());
                                        if let Err(e) = extract_gz(EMBEDDED_DLL_GZ, &target_dir.join("pdfium.dll")) {
                                            error_msg.set(format!("Failed to extract pdfium.dll: {}", e));
                                            step.set(Step::Configure);
                                            return;
                                        }
                                        progress.set(88);
                                        status_text.set(if thai { "กำลังสร้างทางลัดและลงทะเบียน..." } else { "Creating shortcuts & registering..." }.to_string());
                                        let _ = create_windows_shortcuts(&target_dir, sm, dk);
                                        let _ = register_windows_uninstaller(&target_dir);
                                    }

                                    #[cfg(not(all(target_os = "windows", embedded_payload)))]
                                    {
                                        let _ = (&target_dir, sm, dk, EMBEDDED_EXE_GZ, EMBEDDED_DLL_GZ, extract_gz as fn(&[u8], &Path) -> Result<()>);
                                        progress.set(40);
                                        status_text.set(if thai { "กำลังแตกไฟล์ RustPDF..." } else { "Extracting RustPDF..." }.to_string());
                                        tokio::time::sleep(std::time::Duration::from_millis(280)).await;
                                        progress.set(75);
                                        status_text.set(if thai { "กำลังสร้างทางลัด..." } else { "Creating shortcuts..." }.to_string());
                                        tokio::time::sleep(std::time::Duration::from_millis(260)).await;
                                    }

                                    progress.set(100);
                                    status_text.set(if thai { "เสร็จสิ้น" } else { "Done" }.to_string());
                                    tokio::time::sleep(std::time::Duration::from_millis(180)).await;
                                    step.set(Step::Complete);
                                });
                            },
                            if is_th { "ติดตั้ง RustPDF" } else { "Install RustPDF" }
                        }
                    } else if cur_step == Step::Complete {
                        button {
                            class: "btn btn-ghost",
                            onclick: move |_| exit_setup(),
                            if is_th { "ปิด" } else { "Close" }
                        }
                        button {
                            class: "btn btn-primary",
                            onclick: move |_| {
                                #[cfg(target_os = "windows")]
                                {
                                    let exe = PathBuf::from(install_dir()).join("rustpdf.exe");
                                    let _ = std::process::Command::new(exe).spawn();
                                }
                                exit_setup();
                            },
                            if is_th { "เปิด RustPDF ทันที" } else { "Launch RustPDF" }
                        }
                    }
                }
            }
        }
    }
}
