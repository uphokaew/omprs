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
    let exe_dir = current_exe
        .parent()
        .expect("Executable has no parent directory");

    let is_running_in_server = exe_dir.file_name().and_then(|s| s.to_str()) == Some(".server");

    let server_dir: PathBuf;
    let server_executable: PathBuf;

    if is_running_in_server {
        info!("Running in Standalone Mode from '.server' directory.");

        server_dir = exe_dir.to_path_buf();
        server_executable = server_dir.join("omp-server");

        if !server_executable.exists() {
            error!("'omp-server' not found! Ensure binaries are extracted first.");
            std::process::exit(1);
        }
    } else {

        let is_release = !cfg!(debug_assertions);
        let profile_name = if is_release { "release" } else { "debug" };
        info!("Targeting Profile: {}", profile_name);

        let crate_dir = if let Ok(dir) = env::var("CARGO_MANIFEST_DIR") {
            PathBuf::from(dir)
        } else {
            exe_dir.to_path_buf()
        };

        let workspace_dir = crate_dir
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .to_path_buf();
        server_dir = workspace_dir.join(".server");
        server_executable = server_dir.join("omp-server");

        // 1. สร้างโฟลเดอร์ .server พร้อมจำกัดสิทธิ์ความปลอดภัย (750)
        if !server_dir.exists() {
            fs::create_dir_all(&server_dir).expect("Failed to create .server directory");
            #[cfg(unix)]
            set_permission(&server_dir, 0o750);
        }

        // 2. ก็อปปี้ Orchestrator ไปไว้ใน .server/
        let orchestrator_dest = server_dir.join(current_exe.file_name().unwrap());
        if current_exe != orchestrator_dest {
            if let Err(e) = fs::copy(&current_exe, &orchestrator_dest) {
                warn!("Failed to copy orchestrator binary: {}", e);
            } else {
                #[cfg(unix)]
                set_permission(&orchestrator_dest, 0o750);
            }
        }

        // 3. Extract Core Binaries & Components อย่างมีประสิทธิภาพ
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
                let should_write =!dest_path.exists() || is_file_different(&dest_path, &content.data);

                if should_write {
                    let mut f = fs::File::create(&dest_path).expect("Failed to create core file");
                    f.write_all(&content.data)
                        .expect("Failed to write core data");

                    #[cfg(unix)]
                    {
                        if dest_path.file_name().and_then(|s| s.to_str()) == Some("omp-server") {
                            set_permission(&dest_path, 0o750); // สิทธิ์รันสำหรับ Server
                        } else if dest_path.extension().and_then(|s| s.to_str()) == Some("so") {
                            set_permission(&dest_path, 0o640); // สิทธิ์อ่านสำหรับ Shared Lib
                        }
                    }
                }
            }
        }

        // 4. Build gamemode (OMPRS Gamemode)
        let cargo_bin = env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
        info!("Building gamemode cdylib (i686)...");
        let mut build_cmd = Command::new(&cargo_bin);
        build_cmd.args(["build", "--lib", "-p", "gamemode"]);
        if is_release {
            build_cmd.arg("--release");
        }

        let build_status = build_cmd.current_dir(&workspace_dir).status();
        if !build_status.map(|s| s.success()).unwrap_or(false) {
            error!("Failed to build libgamemode.so. Ensure multilib is installed.");
            std::process::exit(1);
        }

        // 5. คัดลอก libgamemode.so ลง components/
        let so_file_name = "libgamemode.so";
        let target_dir = workspace_dir.join("target");
        let lib_source = target_dir
            .join("i686-unknown-linux-gnu")
            .join(profile_name)
            .join(so_file_name);

        let lib_dest_dir = server_dir.join("components");
        fs::create_dir_all(&lib_dest_dir).ok();
        let lib_dest = lib_dest_dir.join(so_file_name);

        if lib_source.exists() {
            fs::copy(&lib_source, &lib_dest).expect("Failed to copy libgamemode.so");
            #[cfg(unix)]
            set_permission(&lib_dest, 0o640);
            info!("Gamemode Library updated: {:?}", lib_dest);
        } else {
            error!("Compiled gamemode library not found at {:?}", lib_source);
            std::process::exit(1);
        }
    }

    info!("───────────────────────────────────────────── \n");
    info!("\tLaunching open.mp server...\n");
    info!("─────────────────────────────────────────────");

    // Security: เปลี่ยน LD_LIBRARY_PATH เป็น Absolute Path เสมอ ป้องกัน SO Hijacking
    let absolute_components_path = server_dir
        .join("components")
        .canonicalize()
        .unwrap_or_else(|_| server_dir.join("components"));

    let mut child = Command::new(&server_executable)
        .current_dir(&server_dir)
        .env("PWD", server_dir.to_str().unwrap_or("."))
        .env("LD_LIBRARY_PATH", absolute_components_path)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("Failed to start omp-server binary");

    let stdout = child.stdout.take().unwrap();
    let stdout_thread = std::thread::spawn(move || {
        use std::io::BufRead;
        let reader = std::io::BufReader::new(stdout);
        for line in reader.lines().map_while(Result::ok) {
            log::info!(target: "open.mp", "{}", line);
        }
    });

    let stderr = child.stderr.take().unwrap();
    let stderr_thread = std::thread::spawn(move || {
        use std::io::BufRead;
        let reader = std::io::BufReader::new(stderr);
        for line in reader.lines().map_while(Result::ok) {
            log::warn!(target: "open.mp", "{}", line);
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

    let _ = stdout_thread.join();
    let _ = stderr_thread.join();

    info!("─────────────────────────────────────────────");
    info!("Server exited with status: {}", exit_status);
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
