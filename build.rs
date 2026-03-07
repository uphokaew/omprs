use std::fs;
use std::env;
use std::path::PathBuf;

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let target = "i686-unknown-linux-gnu";
    let profile = env::var("PROFILE").unwrap();
    
    // ไดเรกทอรีที่ไฟล์ Binary จะไปรวมกัน
    let out_dir = manifest_dir.join("target").join(target).join(profile);
    
    // 1. สร้างโครงสร้างโฟลเดอร์ใน target หากยังไม่มี
    let target_comp_dir = out_dir.join("components");
    fs::create_dir_all(&target_comp_dir).ok();

    // 2. ก๊อบปี้ไฟล์จาก bin/ ไปที่ root ของ target
    copy_files(manifest_dir.join("bin"), &out_dir);

    // 3. ก๊อบปี้ไฟล์จาก components/ ไปที่ target/components/
    copy_files(manifest_dir.join("components"), &target_comp_dir);

    // 4. (สำคัญ) ตั้งค่า RPATH ให้ Binary มองหา .so ในโฟลเดอร์ components/
    println!("cargo:rustc-link-arg=-Wl,-rpath,$ORIGIN/components");
    println!("cargo:rerun-if-changed=bin/");
    println!("cargo:rerun-if-changed=components/");
}

fn copy_files(src: PathBuf, dest: &PathBuf) {
    if let Ok(entries) = fs::read_dir(src) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() {
                let filename = path.file_name().unwrap().to_str().unwrap_or("");
                
                if !filename.ends_with(".json") && !filename.ends_with(".env") {
                    fs::copy(&path, dest.join(filename)).ok();
                }
            }
        }
    }
}