use log::{error, info};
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
    eprintln!("[ORCHESTRATOR] run() called");
    info!("OMPRS SDK: Orchestrating Runtime Environment");

    // 1. ตรวจสอบตำแหน่งที่กำลังรัน
    let current_exe = env::current_exe().expect("Cannot determine current executable path");
    let exe_dir = current_exe
        .parent()
        .expect("Executable has no parent directory");
    let working_dir = env::current_dir().expect("Failed to get current directory");

    // ตรวจสอบว่าอยู่ใน .server หรือ server หรือไม่ (หรือมี omp-server ในโฟลเดอร์เดียวกัน)
    let exe_name = exe_dir.file_name().and_then(|s| s.to_str());
    let has_omp_server = exe_dir.join("omp-server").exists();
    let is_running_in_server =
        exe_name == Some(".server") || exe_name == Some("server") || has_omp_server;
    eprintln!(
        "[ORCHESTRATOR] exe_dir: {:?}, has_omp_server: {}, is_running_in_server: {}",
        exe_dir, has_omp_server, is_running_in_server
    );

    let server_dir: PathBuf;
    let project_root: PathBuf;

    if is_running_in_server {
        // STANDALONE MODE: รันจากใน .server
        info!("Running in Standalone Mode from '.server' directory.");
        server_dir = exe_dir.to_path_buf();
        let _ = server_dir.parent().unwrap_or(&server_dir).to_path_buf();
    } else {
        // DEV MODE: รันผ่าน cargo run ในโปรเจกต์ผู้ใช้
        let is_running_in_standalone = is_running_in_server;
        let is_release = !cfg!(debug_assertions) || is_running_in_standalone;
        let profile_name = if is_release { "release" } else { "debug" };
        info!("Targeting Profile: {}", profile_name);

        // แก้ไขที่นี่: ใช้ working_dir (ตำแหน่งที่ผู้ใช้พิมพ์คำสั่ง) เป็นหลัก
        project_root = working_dir.clone();
        server_dir = project_root.join(".server");

        // 2. เตรียมโฟลเดอร์ .server
        if !server_dir.exists() {
            fs::create_dir_all(&server_dir).ok();
            #[cfg(unix)]
            set_permission(&server_dir, 0o750);
        }

        // 3. ก๊อบปี้ตัวเองเข้าไปใน .server
        let orchestrator_dest = server_dir.join(current_exe.file_name().unwrap());
        if current_exe != orchestrator_dest {
            fs::copy(&current_exe, &orchestrator_dest).ok();
            #[cfg(unix)]
            set_permission(&orchestrator_dest, 0o750);
        }

        // 4. Extract Core Binaries จาก SDK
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

            if let Some(content) = ServerResources::get(rel_path)
                && (!dest_path.exists() || is_file_different(&dest_path, &content.data))
            {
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

        // 5. Build Gamemode ของผู้ใช้
        let cargo_bin = env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
        info!("Building gamemode cdylib (i686)...");

        let mut build_cmd = Command::new(&cargo_bin);
        build_cmd.args(["build", "--lib"]); // บิวด์ตัวเองในฐานะไลบรารี
        if is_release {
            build_cmd.arg("--release");
        }

        // บังคับให้รันที่ Root ของโปรเจกต์ผู้ใช้
        let build_status = build_cmd.current_dir(&project_root).status();

        if !build_status.map(|s| s.success()).unwrap_or(false) {
            error!("Failed to build gamemode. Make sure you are in a Rust project directory.");
            std::process::exit(1);
        }

        // 6. ค้นหาไฟล์ .so และย้ายไปที่ components/
        copy_compiled_lib(&project_root, &server_dir, profile_name);
    }

    eprintln!("[ORCHESTRATOR] Entering launch phase...");
    let server_executable: PathBuf = server_dir.join("omp-server");
    eprintln!(
        "[ORCHESTRATOR] Server executable: {:?}, exists: {}",
        server_executable,
        server_executable.exists()
    );

    // ==========================================
    // LAUNCH PHASE
    // ==========================================
    info!("───────────────────────────────────────────── \n\n");
    info!("\tLaunching open.mp server...\n\n");
    info!("─────────────────────────────────────────────");

    eprintln!("[ORCHESTRATOR] Spawning process...");
    let mut child = Command::new(&server_executable)
        .current_dir(&server_dir)
        .env("PWD", server_dir.to_str().unwrap_or("."))
        .env(
            "LD_LIBRARY_PATH",
            server_dir
                .join("components")
                .canonicalize()
                .unwrap_or(server_dir.join("components")),
        )
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("Failed to start omp-server binary");
    eprintln!("[ORCHESTRATOR] Process spawned with PID: {:?}", child.id());

    // ระบบ Pipe Logs จาก omp-server
    // stdout: open.mp C++ logger format "[2026-03-08T..][Info] message"
    // ใช้ parse_omp_level เพื่อ map level ให้ถูกต้อง
    fn parse_omp_level(line: &str) -> log::Level {
        // เพิ่มเงื่อนไขดักจับ [ERROR, [WARN, [DEBUG จาก OmpLogger ของ gamemode ที่ซ่อนอยู่ข้างใน
        if line.contains("][Error]") || line.contains("] [Error]") || line.contains("[ERROR") {
            log::Level::Error
        } else if line.contains("][Warning]")
            || line.contains("] [Warning]")
            || line.contains("[WARN")
        {
            log::Level::Warn
        } else if line.contains("][Debug]") || line.contains("] [Debug]") || line.contains("[DEBUG")
        {
            log::Level::Debug
        } else if line.contains("][Trace]") || line.contains("] [Trace]") || line.contains("[TRACE")
        {
            log::Level::Trace
        } else {
            log::Level::Info
        }
    }

    let stdout = child.stdout.take().unwrap();
    std::thread::spawn(move || {
        use std::io::BufRead;
        let mut reader = std::io::BufReader::new(stdout);
        let mut buf = Vec::new();
        while let Ok(n) = reader.read_until(b'\n', &mut buf) {
            if n == 0 {
                break;
            }
            let line = String::from_utf8_lossy(&buf);
            let line = line.trim_end();
            let level = parse_omp_level(line);
            log::log!(target: "open.mp", level, "{}", line);
            buf.clear();
        }
    });

    // stderr: env_logger จาก gamemode .so (Rust log crate)
    // format: "[INFO  gamemode] message" — parse level จาก keyword
    fn parse_rust_level(line: &str) -> log::Level {
        if line.contains(" ERROR ") || line.contains("[ERROR") {
            log::Level::Error
        } else if line.contains(" WARN ") || line.contains("[WARN") {
            log::Level::Warn
        } else if line.contains(" DEBUG ") || line.contains("[DEBUG") {
            log::Level::Debug
        } else if line.contains(" TRACE ") || line.contains("[TRACE") {
            log::Level::Trace
        } else {
            log::Level::Info
        }
    }

    let stderr = child.stderr.take().unwrap();
    std::thread::spawn(move || {
        use std::io::BufRead;
        let mut reader = std::io::BufReader::new(stderr);
        let mut buf = Vec::new();
        while let Ok(n) = reader.read_until(b'\n', &mut buf) {
            if n == 0 {
                break;
            }
            let line = String::from_utf8_lossy(&buf);
            let line = line.trim_end();
            let level = parse_rust_level(line);
            log::log!(target: "gamemode", level, "{}", line);
            buf.clear();
        }
    });

    let mut child_stdin = child.stdin.take().unwrap();
    std::thread::spawn(move || {
        use std::io::BufRead;
        let stdin = std::io::BufReader::new(std::io::stdin());
        for line in stdin.lines().map_while(Result::ok) {
            if writeln!(child_stdin, "{line}").is_err() {
                break;
            }
        }
    });

    let exit_status = child.wait().expect("Failed to wait on child process");
    info!("─────────────────────────────────────────────");
    info!("Server exited with status: {}", exit_status);
}

// --- Helper Functions ---

fn copy_compiled_lib(root: &Path, server_dir: &Path, profile: &str) {
    let cargo_toml = root.join("Cargo.toml");
    let mut lib_name = "gamemode".to_string();

    if let Ok(content) = fs::read_to_string(&cargo_toml) {
        let mut in_lib = false;
        for line in content.lines() {
            let t = line.trim();
            if t == "[lib]" {
                in_lib = true;
                continue;
            }
            if in_lib
                && t.starts_with("name")
                && let Some(n) = t.split('=').nth(1)
            {
                lib_name = n.trim().trim_matches('"').replace('-', "_");
                break;
            }
            if t.starts_with('[') {
                in_lib = false;
            }
        }
    }

    let source = root
        .join("target")
        .join("i686-unknown-linux-gnu")
        .join(profile)
        .join(format!("lib{}.so", lib_name));
    let dest = server_dir
        .join("components")
        .join(format!("lib{}.so", lib_name));

    if source.exists() {
        fs::create_dir_all(dest.parent().unwrap()).ok();
        fs::copy(&source, &dest).ok();
        #[cfg(unix)]
        set_permission(&dest, 0o640);
        info!("Gamemode Library updated: {:?}", dest.file_name().unwrap());
    } else {
        error!("Could not find compiled lib at {:?}", source);
        std::process::exit(1);
    }
}

fn is_file_different(path: &Path, data: &[u8]) -> bool {
    if let Ok(mut f) = fs::File::open(path) {
        let mut buf = Vec::new();
        if f.read_to_end(&mut buf).is_ok() {
            return buf != data;
        }
    }
    true
}

#[cfg(unix)]
fn set_permission(path: &Path, mode: u32) {
    use std::os::unix::fs::PermissionsExt;
    let _ = fs::set_permissions(path, fs::Permissions::from_mode(mode));
}
