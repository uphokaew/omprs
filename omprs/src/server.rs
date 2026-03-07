use log::{error, info, warn};
use rust_embed::RustEmbed;
use std::env;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

#[derive(RustEmbed)]
#[folder = "../"]
// อ้างอิงจาก root workspace เพื่อดึง bin/ และ components/
#[include = "bin/omp-server"]
#[include = "bin/config.json"]
#[include = "bin/bans.json"]
#[include = ".env"]
#[include = "components/*.so"]
#[exclude = "components/libgamemode.so"]
struct ServerResources;

/// ก๊อบปี้โฟลเดอร์แบบ Recursive
fn copy_dir_all(src: impl AsRef<Path>, dst: impl AsRef<Path>) -> std::io::Result<()> {
    fs::create_dir_all(&dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let file_type = entry.file_type()?;
        if file_type.is_dir() {
            copy_dir_all(entry.path(), dst.as_ref().join(entry.file_name()))?;
        } else {
            fs::copy(entry.path(), dst.as_ref().join(entry.file_name()))?;
        }
    }
    Ok(())
}

pub fn run() {
    info!("OMPRS SDK: Orchestrating Runtime Environment");

    // 1. เตรียม Path
    // CARGO_MANIFEST_DIR ชี้ไปที่ crate ที่รัน (omprs-server หรือ omprs)
    // workspace root = parent ของ crate นั้น
    // ในกรณีที่รัน binary โดยตรง (ไม่มี env var) ใช้ parent ของ executable แทน
    let crate_dir = if let Ok(dir) = env::var("CARGO_MANIFEST_DIR") {
        PathBuf::from(dir)
    } else {
        std::env::current_exe()
            .expect("Cannot determine current executable path")
            .parent()
            .expect("Executable has no parent directory")
            .to_path_buf()
    };

    // workspace root คือ parent ของ crate dir
    let workspace_dir = crate_dir
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .to_path_buf();

    // .server/ directory อยู่ที่ workspace root
    let server_dir = workspace_dir.join(".server");

    let is_release = !cfg!(debug_assertions);
    let profile_name = if is_release { "release" } else { "debug" };

    info!("Targeting Profile: {}", profile_name);

    // 2. ล้างข้อมูลเก่าหรือสร้างโฟลเดอร์รันไทม์
    if !server_dir.exists() {
        fs::create_dir_all(&server_dir).expect("Failed to create .server directory");
    }

    // 3. คลี่ไฟล์จาก Embedded Resources
    for file in ServerResources::iter() {
        let rel_path = file.as_ref();

        // Flatten Path: ถ้ามาจาก bin/ ให้เอาออกมาไว้ข้างนอกสุดของ .server
        let dest_path = if rel_path.starts_with("bin/") {
            server_dir.join(rel_path.strip_prefix("bin/").unwrap())
        } else {
            server_dir.join(rel_path)
        };

        if let Some(parent) = dest_path.parent() {
            fs::create_dir_all(parent).ok();
        }

        if let Some(content) = ServerResources::get(rel_path) {
            let mut f = fs::File::create(&dest_path).expect("Failed to create resource file");
            f.write_all(&content.data)
                .expect("Failed to write resource data");

            #[cfg(unix)]
            if dest_path.file_name().and_then(|s| s.to_str()) == Some("omp-server") {
                use std::os::unix::fs::PermissionsExt;
                let mut perms = fs::metadata(&dest_path).unwrap().permissions();
                perms.set_mode(0o755);
                fs::set_permissions(&dest_path, perms).unwrap();
            }
        }
    }

    // 4. ก๊อบปี้ Assets ของผู้ใช้
    let extras = [("contents", "contents"), ("scriptfiles", "scriptfiles")];
    for (src_rel, dest_rel) in extras {
        let src = workspace_dir.join(src_rel);
        let dest = server_dir.join(dest_rel);
        if src.exists() && src.is_dir() {
            info!("Copying user assets: {}...", src_rel);
            if let Err(e) = copy_dir_all(&src, &dest) {
                warn!("Failed to copy user assets '{}': {}", src_rel, e);
            }
        }
    }

    // 5. Build gamemode cdylib (i686) — native build ไม่ต้องใช้ Docker
    // `cargo run --bin server` build แค่ binary target เท่านั้น
    // cdylib เป็น separate target ที่ต้อง trigger แยก
    // ใช้ CARGO env var เพื่อเรียก cargo binary เดียวกันกับที่รัน server นี้
    let cargo_bin = env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());

    info!("Building gamemode cdylib (i686)...");
    let mut build_cmd = Command::new(&cargo_bin);
    build_cmd.args(["build", "--lib", "-p", "gamemode"]);
    if is_release {
        build_cmd.arg("--release");
    }

    let build_status = build_cmd.current_dir(&workspace_dir).status();
    if !build_status.map(|s| s.success()).unwrap_or(false) {
        error!(
            "Failed to build libgamemode.so. \
             Ensure CC_i686_unknown_linux_gnu='gcc' and CFLAGS_i686_unknown_linux_gnu='-m32' are set, \
             and that gcc multilib (gcc-multilib) is installed."
        );
        std::process::exit(1);
    }

    // 6. คัดลอก libgamemode.so → .server/components/
    let so_file_name = "libgamemode.so";

    let target_dir = env::var("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| workspace_dir.join("target"));

    let lib_source = target_dir
        .join("i686-unknown-linux-gnu")
        .join(profile_name)
        .join(so_file_name);

    let lib_dest_dir = server_dir.join("components");
    fs::create_dir_all(&lib_dest_dir).ok();
    let lib_dest = lib_dest_dir.join(so_file_name);

    if lib_source.exists() {
        fs::copy(&lib_source, &lib_dest).expect("Failed to copy libgamemode.so");
        info!("Library updated: {:?}", lib_dest);
    } else {
        error!(
            "Compiled library not found at {:?}\nHint: run `cargo build` before `cargo run-server`, or check CARGO_TARGET_DIR.",
            lib_source
        );
        std::process::exit(1);
    }

    info!("\n\nLaunching open.mp server...");
    info!("─────────────────────────────────────────────");

    let server_executable = server_dir.join("omp-server");
    let mut child = Command::new(&server_executable)
        .current_dir(&server_dir)
        .env("LD_LIBRARY_PATH", "components")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("Failed to start omp-server binary");

    // ── stdout: ส่งผ่าน log::info! target="omp" ───────────────────────
    let stdout = child.stdout.take().unwrap();
    let stdout_thread = std::thread::spawn(move || {
        use std::io::BufRead;
        let reader = std::io::BufReader::new(stdout);
        for line in reader.lines().map_while(Result::ok) {
            log::info!(target: "omp", "{}", line);
        }
    });

    // ── stderr: ส่งผ่าน log::warn! target="omp" ────────────────────────
    let stderr = child.stderr.take().unwrap();
    let stderr_thread = std::thread::spawn(move || {
        use std::io::BufRead;
        let reader = std::io::BufReader::new(stderr);
        for line in reader.lines().map_while(Result::ok) {
            log::warn!(target: "omp", "{}", line);
        }
    });

    // ── stdin: ส่ง input จากผู้ใช้ไปยัง child process (console commands) ──
    let mut child_stdin = child.stdin.take().unwrap();
    std::thread::spawn(move || {
        use std::io::BufRead;
        let stdin = std::io::BufReader::new(std::io::stdin());
        for line in stdin.lines().map_while(Result::ok) {
            use std::io::Write;
            if writeln!(child_stdin, "{line}").is_err() {
                break;
            }
        }
    });

    let exit_status = child.wait().expect("Failed to wait on child process");

    // รอให้ threads อ่าน output ที่ค้างอยู่จนหมดก่อน
    let _ = stdout_thread.join();
    let _ = stderr_thread.join();

    info!("─────────────────────────────────────────────");
    info!("Server exited with status: {}", exit_status);
}
