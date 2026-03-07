use log::{error, info, warn};
use rust_embed::RustEmbed;
use std::env;
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

#[derive(RustEmbed)]
#[folder = "../"]
#[include = "bin/omp-server"]
#[include = "components/*.so"]
#[exclude = "components/libgamemode.so"]
struct ServerResources;

pub fn run() {
    info!("OMPRS SDK: Orchestrating Runtime Environment");

    let current_exe = env::current_exe().expect("Cannot determine current executable path");
    let exe_dir = current_exe.parent().expect("Executable has no parent directory");

    let is_running_in_server = exe_dir.file_name().and_then(|s| s.to_str()) == Some(".server");

    let server_dir: PathBuf;
    let server_executable: PathBuf;

    if is_running_in_server {
        // 🚀 STANDALONE MODE
        info!("Running in Standalone Mode from '.server' directory.");
        server_dir = exe_dir.to_path_buf();
        server_executable = server_dir.join("omp-server");
    } else {
        // 🛠️ DEV MODE
        let is_release = !cfg!(debug_assertions);
        let profile_name = if is_release { "release" } else { "debug" };
        info!("Targeting Profile: {}", profile_name);

        // --- จุดที่แก้ไข: ปรับปรุงการหา Project Root ---
        let crate_dir = if let Ok(dir) = env::var("CARGO_MANIFEST_DIR") {
            PathBuf::from(dir)
        } else {
            exe_dir.to_path_buf()
        };

        // ถ้าในโฟลเดอร์ปัจจุบันมี Cargo.toml ให้ใช้ที่นี่เลย (Standalone Project)
        // ถ้าไม่มี ให้ลองถอยหลังไป 1 ก้าว (Workspace Project)
        let project_root = if crate_dir.join("Cargo.toml").exists() {
            crate_dir
        } else {
            crate_dir.parent().unwrap_or(&crate_dir).to_path_buf()
        };

        server_dir = project_root.join(".server");
        server_executable = server_dir.join("omp-server");

        // 1. เตรียมโฟลเดอร์ .server
        if !server_dir.exists() {
            fs::create_dir_all(&server_dir).ok();
            #[cfg(unix)]
            set_permission(&server_dir, 0o750);
        }

        // 2. คัดลอก Orchestrator
        let orchestrator_dest = server_dir.join(current_exe.file_name().unwrap());
        if current_exe != orchestrator_dest {
            fs::copy(&current_exe, &orchestrator_dest).ok();
            #[cfg(unix)]
            set_permission(&orchestrator_dest, 0o750);
        }

        // 3. Extract Binaries & Components
        for file in ServerResources::iter() {
            let rel_path = file.as_ref();
            let dest_path = if rel_path.starts_with("bin/") {
                server_dir.join(rel_path.strip_prefix("bin/").unwrap())
            } else {
                server_dir.join(rel_path)
            };

            if let Some(parent) = dest_path.parent() {
                fs::create_dir_all(parent).ok();
            }

            if let Some(content) = ServerResources::get(rel_path) {
                if !dest_path.exists() || is_file_different(&dest_path, &content.data) {
                    let mut f = fs::File::create(&dest_path).expect("Failed to create file");
                    f.write_all(&content.data).ok();
                    #[cfg(unix)]
                    {
                        if dest_path.file_name().and_then(|s| s.to_str()) == Some("omp-server") {
                            set_permission(&dest_path, 0o750);
                        } else {
                            set_permission(&dest_path, 0o640);
                        }
                    }
                }
            }
        }

        // 4. Build Gamemode
        let cargo_bin = env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
        info!("Building gamemode cdylib (i686)...");
        
        let mut build_cmd = Command::new(&cargo_bin);
        // ใช้ --lib เพื่อบิวด์ cdylib ของโปรเจกต์ปัจจุบัน
        build_cmd.args(["build", "--lib"]); 
        if is_release {
            build_cmd.arg("--release");
        }

        // รันคำสั่งบิวด์ใน project_root ที่เราหามาได้
        let build_status = build_cmd.current_dir(&project_root).status();
        
        if !build_status.map(|s| s.success()).unwrap_or(false) {
            error!("Failed to build gamemode. Check Cargo.toml and multilib.");
            std::process::exit(1);
        }

        // 5. ค้นหาและคัดลอก .so ที่บิวด์เสร็จแล้ว
        copy_compiled_lib(&project_root, &server_dir, profile_name);
    }

    // Launch Phase... (ส่วนที่เหลือเหมือนเดิม)
    launch_server(server_executable, server_dir);
}

/// ฟังก์ชันช่วยค้นหาชื่อไฟล์ .so จาก Cargo.toml และคัดลอกไปยัง components/
fn copy_compiled_lib(project_root: &Path, server_dir: &Path, profile: &str) {
    let cargo_toml_path = project_root.join("Cargo.toml");
    let mut lib_name = "gamemode".to_string(); // default

    if let Ok(content) = fs::read_to_string(&cargo_toml_path) {
        let mut in_lib = false;
        for line in content.lines() {
            let t = line.trim();
            if t == "[lib]" { in_lib = true; continue; }
            if in_lib && t.starts_with("name") {
                if let Some(n) = t.split('=').nth(1) {
                    lib_name = n.trim().trim_matches('"').replace('-', "_");
                    break;
                }
            }
            if t.starts_with('[') { in_lib = false; }
        }
    }

    let source = project_root.join("target").join("i686-unknown-linux-gnu").join(profile).join(format!("lib{}.so", lib_name));
    let dest = server_dir.join("components").join(format!("{}.so", lib_name));

    if source.exists() {
        fs::create_dir_all(dest.parent().unwrap()).ok();
        fs::copy(&source, &dest).ok();
        #[cfg(unix)]
        set_permission(&dest, 0o640);
        info!("Library updated: {:?}", dest.file_name().unwrap());
    } else {
        error!("Could not find compiled lib at {:?}", source);
        std::process::exit(1);
    }
}

// ==========================================
// Helper Functions สำหรับ Performance & Security
// ==========================================

/// ตรวจสอบว่าไฟล์ในดิสก์ต่างจากข้อมูลในหน่วยความจำหรือไม่ (ลด Disk I/O)
fn is_file_different(path: &Path, embedded_data: &[u8]) -> bool {
    if let Ok(mut file) = fs::File::open(path) {
        let mut buffer = Vec::new();

        if let Ok(meta) = file.metadata()
            && meta.len() as usize != embedded_data.len() {
                return true;
            }

        if file.read_to_end(&mut buffer).is_ok() {
            return buffer != embedded_data;
        }
    }
    true
}

/// Helper กำหนดสิทธิ์บนระบบ Unix (ป้องกันไฟล์สำคัญโดนอ่าน/เขียนโดย User อื่น)
#[cfg(unix)]
fn set_permission(path: &Path, mode: u32) {
    use std::os::unix::fs::PermissionsExt;
    if let Ok(metadata) = fs::metadata(path) {
        let mut perms = metadata.permissions();
        perms.set_mode(mode);
        let _ = fs::set_permissions(path, perms);
    }
}
