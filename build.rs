use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=assets/ssa.rc");
    println!("cargo:rerun-if-changed=assets/ssa.ico");
    println!("cargo:rerun-if-changed=assets/ssa.manifest");

    let root = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").expect("manifest dir"));
    let out = PathBuf::from(std::env::var("OUT_DIR").expect("out dir"));
    let video = root.join("background.mp4");
    println!("cargo:rerun-if-changed={}", video.display());

    let dir = out.join("wallpaper");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create wallpaper dir");

    let still = dir.join("still.jpg").to_string_lossy().into_owned();
    let blur = dir.join("blur.jpg").to_string_lossy().into_owned();
    if video.exists() {
        let status = Command::new("ffmpeg")
            .args(["-y", "-loglevel", "error", "-ss", "5", "-i"])
            .arg(&video)
            .args(["-vf", "scale=3840:2160", "-frames:v", "1", "-q:v", "8", &still])
            .status()
            .expect("ffmpeg is required to decode the wallpaper video");
        assert!(status.success(), "ffmpeg failed to decode the wallpaper still");

        let status = Command::new("ffmpeg")
            .args(["-y", "-loglevel", "error", "-ss", "5", "-i"])
            .arg(&video)
            .args(["-vf", "scale=960:-2,gblur=sigma=20", "-frames:v", "1", "-q:v", "10", &blur])
            .status()
            .expect("ffmpeg is required to decode the wallpaper blur");
        assert!(status.success(), "ffmpeg failed to decode the wallpaper blur");
    } else {
        fs::copy(root.join("assets/bg.jpg"), &still).expect("fallback wallpaper still");
        fs::copy(root.join("assets/bg_blur.jpg"), &blur).expect("fallback wallpaper blur");
    }

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        embed_resource::compile("assets/ssa.rc", embed_resource::NONE);
        println!("cargo:warning=embedded ssa.rc (icon + requireAdministrator manifest)");
    }
}
