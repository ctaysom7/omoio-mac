//! Putting an emulator's AppImage into Omoio's folder.
//!
//! An AppImage mounts itself with FUSE, which many systems don't have, and then
//! the process's program lies at a new path each time. So it is unpacked once,
//! with its own `--appimage-extract`, into `app` in the emulator's folder, and
//! started from there: `AppRun`, which hands over to the program inside, or the
//! program itself. Settings and saves are kept beside `app`, never in it.
//!
//! The new program is made ready beside the old one and swapped in whole, so an
//! install that stops part way, on a full disk or a power cut, leaves the old
//! one or the new one, never half of each.
//!
//! On a Mac the download is an archive with an app bundle in it, which is put
//! into `app` the same way.

use std::io;
#[cfg(target_os = "linux")]
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Stdio;

/// The folder in an emulator's own where its program is unpacked.
pub const APP: &str = "app";
const UNPACKING: &str = "app.part";
const NEW: &str = "app.new";
const OLD: &str = "app.old";

/// Puts back what an install that stopped part way left, and clears away what
/// it was making. Cheap, and asked for before every install.
pub fn tidy(folder: &Path) -> io::Result<()> {
    if !folder.join(APP).exists() && folder.join(OLD).is_dir() {
        std::fs::rename(folder.join(OLD), folder.join(APP))?;
    }
    for left in [UNPACKING, NEW, OLD] {
        remove(&folder.join(left))?;
    }
    Ok(())
}

fn remove(path: &Path) -> io::Result<()> {
    match std::fs::remove_dir_all(path) {
        Err(why) if why.kind() == io::ErrorKind::NotFound => Ok(()),
        done => done,
    }
}

/// Unpacks `appimage` into `app` of `folder`, made whole before it takes the
/// old one's place. `finish` adds what the unpacked folder needs before then,
/// such as the version installed.
pub fn install(appimage: &Path, folder: &Path, finish: impl FnOnce(&Path) -> io::Result<()>) -> io::Result<()> {
    tidy(folder)?;
    let unpacked = extract(appimage, folder)?;
    finish(&unpacked)?;
    swap_in(folder, &unpacked)
}

/// The bundle in the archive at `archive`, in a folder of its own under
/// `folder`, not yet in use. The Mac's own `tar` reads zip and 7z, and keeps
/// the links and the marks for programs that a bundle doesn't start without.
/// It refuses names that climb out of the folder.
#[cfg(target_os = "macos")]
fn extract(archive: &Path, folder: &Path) -> io::Result<PathBuf> {
    let part = folder.join(UNPACKING);
    std::fs::create_dir_all(&part)?;
    if archive.extension().is_some_and(|end| end == "dmg") {
        from_disk_image(archive, &part)?;
    } else {
        run(std::process::Command::new("/usr/bin/tar").arg("-xf").arg(std::path::absolute(archive)?).arg("-C").arg(&part))
            .map_err(|why| if short_of_room(folder) { io::ErrorKind::StorageFull.into() } else { why })?;
    }
    let bundle = bundle_in(&part)?.ok_or_else(|| io::Error::other("the archive held no app"))?;
    let new = folder.join(NEW);
    std::fs::create_dir_all(&new)?;
    let name = bundle.file_name().ok_or_else(|| io::Error::other("the app has no name"))?;
    std::fs::rename(&bundle, new.join(name))?;
    remove(&part)?;
    Ok(new)
}

/// Copies the app out of a disk image, which is there only meanwhile.
#[cfg(target_os = "macos")]
fn from_disk_image(image: &Path, into: &Path) -> io::Result<()> {
    let disk = std::env::temp_dir().join(format!("omoio-disk-{}", std::process::id()));
    std::fs::create_dir_all(&disk)?;
    let hdiutil = || std::process::Command::new("/usr/bin/hdiutil");
    run(hdiutil().args(["attach", "-nobrowse", "-readonly", "-noautoopen", "-mountpoint"]).arg(&disk).arg(image))?;
    let copied = bundle_in(&disk).and_then(|bundle| {
        let bundle = bundle.ok_or_else(|| io::Error::other("the disk image held no app"))?;
        let name = bundle.file_name().ok_or_else(|| io::Error::other("the app has no name"))?;
        run(std::process::Command::new("/usr/bin/ditto").arg(&bundle).arg(into.join(name)))
            .map_err(|why| if short_of_room(into) { io::ErrorKind::StorageFull.into() } else { why })
    });
    if run(hdiutil().arg("detach").arg(&disk)).is_err() {
        let _ = run(hdiutil().args(["detach", "-force"]).arg(&disk));
    }
    let _ = std::fs::remove_dir(&disk);
    copied
}

/// Runs one of the Mac's own tools to its end, and logs what it said if it
/// didn't do it.
#[cfg(target_os = "macos")]
fn run(tool: &mut std::process::Command) -> io::Result<()> {
    let said = tool.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::piped()).output()?;
    if said.status.success() {
        return Ok(());
    }
    let why: String = String::from_utf8_lossy(&said.stderr).chars().take(300).collect();
    let name = tool.get_program().to_string_lossy().into_owned();
    crate::omoio_log::line(&format!("{name} failed ({}): {why}", said.status));
    Err(io::Error::other(format!("{name} failed")))
}

/// A full drive is told apart from a damaged download.
#[cfg(target_os = "macos")]
fn short_of_room(folder: &Path) -> bool {
    crate::core::files::free_space(folder).is_some_and(|free| free < 64 * 1024 * 1024)
}

/// The app bundle in `folder`, or in the one folder an archive keeps it in.
#[cfg(target_os = "macos")]
fn bundle_in(folder: &Path) -> io::Result<Option<PathBuf>> {
    let folders = |of: &Path| -> io::Result<Vec<PathBuf>> {
        let mut found = Vec::new();
        for entry in std::fs::read_dir(of)? {
            let entry = entry?;
            if entry.file_type()?.is_dir() {
                found.push(entry.path());
            }
        }
        Ok(found)
    };
    let is_bundle = |path: &PathBuf| path.extension().is_some_and(|end| end == "app");
    let here = folders(folder)?;
    if let Some(bundle) = here.iter().find(|path| is_bundle(path)) {
        return Ok(Some(bundle.clone()));
    }
    for inner in here {
        if let Some(bundle) = folders(&inner)?.into_iter().find(is_bundle) {
            return Ok(Some(bundle));
        }
    }
    Ok(None)
}

/// Where the program of the bundle `name` is, in an emulator's own folder.
#[cfg(target_os = "macos")]
pub fn in_bundle(folder: &Path, name: &str, program: &str) -> PathBuf {
    folder.join(APP).join(name).join("Contents").join("MacOS").join(program)
}

/// `appimage` unpacked into a folder of its own under `folder`, not yet in use.
#[cfg(target_os = "linux")]
fn extract(appimage: &Path, folder: &Path) -> io::Result<PathBuf> {
    let part = folder.join(UNPACKING);
    std::fs::create_dir_all(&part)?;
    std::fs::set_permissions(appimage, std::fs::Permissions::from_mode(0o755))?;
    let appimage = std::path::absolute(appimage)?;
    let said = run_extract(&appimage, &part)?;
    if !said.status.success() {
        let why = String::from_utf8_lossy(&said.stderr);
        let why: String = why.chars().rev().take(300).collect::<Vec<_>>().into_iter().rev().collect();
        crate::omoio_log::line(&format!("{} wouldn't unpack ({}): {why}", appimage.display(), said.status));
        // A full drive is told apart from a damaged download.
        if crate::core::files::free_space(folder).is_some_and(|free| free < 64 * 1024 * 1024) {
            return Err(io::ErrorKind::StorageFull.into());
        }
        return Err(io::Error::other("the AppImage wouldn't unpack"));
    }
    // Most leave `squashfs-root`. RPCS3's leaves `AppDir`, with a link of
    // that name to it.
    let root = std::fs::canonicalize(part.join("squashfs-root"))?;
    if !root.starts_with(std::fs::canonicalize(&part)?) || !root.join("AppRun").exists() {
        return Err(io::Error::other("the AppImage held no program"));
    }
    let new = folder.join(NEW);
    std::fs::rename(&root, &new)?;
    remove(&part)?;
    Ok(new)
}

/// A program just written can be "busy" for a moment, while a process another
/// thread started meanwhile still holds it open.
#[cfg(target_os = "linux")]
fn run_extract(appimage: &Path, into: &Path) -> io::Result<std::process::Output> {
    let mut tries = 0;
    loop {
        let ran = crate::spawn::command(appimage)
            .arg("--appimage-extract")
            .current_dir(into)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .output();
        match ran {
            Err(why) if why.kind() == io::ErrorKind::ExecutableFileBusy && tries < 100 => {
                tries += 1;
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
            ran => return ran,
        }
    }
}

/// Puts `new` where `app` is, in one step where the file system can exchange
/// two folders, and in two renames where it can't, which `tidy` mends.
pub fn swap_in(folder: &Path, new: &Path) -> io::Result<()> {
    let app = folder.join(APP);
    if !app.exists() {
        return std::fs::rename(new, &app);
    }
    if exchange(new, &app).is_ok() {
        return remove(new);
    }
    let old = folder.join(OLD);
    remove(&old)?;
    std::fs::rename(&app, &old)?;
    std::fs::rename(new, &app)?;
    remove(&old)
}

fn exchange(one: &Path, other: &Path) -> io::Result<()> {
    use std::os::unix::ffi::OsStrExt;
    let name = |path: &Path| std::ffi::CString::new(path.as_os_str().as_bytes()).map_err(io::Error::other);
    let (one, other) = (name(one)?, name(other)?);
    // SAFETY: two paths ending in a zero, and no memory of ours is written.
    #[cfg(target_os = "macos")]
    let done = unsafe { libc::renamex_np(one.as_ptr(), other.as_ptr(), libc::RENAME_SWAP) };
    // SAFETY: the same.
    #[cfg(target_os = "linux")]
    let done = unsafe {
        libc::syscall(libc::SYS_renameat2, libc::AT_FDCWD, one.as_ptr(), libc::AT_FDCWD, other.as_ptr(), libc::RENAME_EXCHANGE)
    };
    if done == 0 {
        Ok(())
    } else {
        Err(io::Error::last_os_error())
    }
}

/// What to start to run the program at `exe`: the `AppRun` above it when that
/// script hands over to this very program, so the process is the program's
/// own and finds its libraries, and else `exe` itself.
#[cfg(target_os = "linux")]
pub fn launcher(exe: &Path) -> PathBuf {
    let run = exe
        .ancestors()
        .skip(1)
        .find(|dir| dir.join("AppRun.wrapped").symlink_metadata().is_ok())
        .filter(|dir| {
            std::fs::canonicalize(dir.join("AppRun.wrapped"))
                .ok()
                .zip(std::fs::canonicalize(exe).ok())
                .is_some_and(|(wrapped, target)| wrapped == target)
                && dir.join("AppRun").is_file()
        });
    run.map_or_else(|| exe.to_path_buf(), |dir| dir.join("AppRun"))
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("omoio-appimage-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// A script that stands in for an AppImage: it "unpacks" the way RPCS3's
    /// does, into `AppDir` with a link to it.
    fn fake(dir: &Path, says: &str) -> PathBuf {
        let file = dir.join("fake.AppImage");
        let script = format!(
            "#!/bin/sh\nmkdir -p AppDir/usr/bin\nprintf '{says}' > AppDir/usr/bin/prog\n\
             printf '#!/bin/sh\\n' > AppDir/AppRun\nln -s usr/bin/prog AppDir/AppRun.wrapped\n\
             ln -s ./AppDir squashfs-root\n"
        );
        std::fs::write(&file, script).unwrap();
        file
    }

    #[test]
    fn a_new_program_takes_the_old_ones_place_and_what_is_beside_it_stays() {
        let dir = scratch("swap");
        std::fs::create_dir_all(dir.join("portable")).unwrap();
        std::fs::write(dir.join("portable").join("save"), "mine").unwrap();
        for version in ["one", "two"] {
            install(&fake(&dir, version), &dir, |new| std::fs::write(new.join("version"), version)).unwrap();
            assert_eq!(std::fs::read_to_string(dir.join("app/usr/bin/prog")).unwrap(), version);
            assert_eq!(std::fs::read_to_string(dir.join("app/version")).unwrap(), version);
        }
        assert_eq!(std::fs::read_to_string(dir.join("portable/save")).unwrap(), "mine");
        for left in [UNPACKING, NEW, OLD] {
            assert!(!dir.join(left).exists(), "{left}");
        }
        let exe = dir.join("app/usr/bin/prog");
        assert_eq!(launcher(&exe), dir.join("app/AppRun"));
        assert_eq!(launcher(&dir.join("app/usr/bin/tool")), dir.join("app/usr/bin/tool"), "AppRun starts another");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_download_that_wont_unpack_leaves_the_old_program_as_it_was() {
        let dir = scratch("bad");
        install(&fake(&dir, "old"), &dir, |_| Ok(())).unwrap();
        let bad = dir.join("bad.AppImage");
        std::fs::write(&bad, "#!/bin/sh\nexit 1\n").unwrap();
        assert!(install(&bad, &dir, |_| Ok(())).is_err());
        let stopped = |_: &Path| Err(io::Error::other("stopped"));
        assert!(install(&fake(&dir, "new"), &dir, stopped).is_err());
        assert_eq!(std::fs::read_to_string(dir.join("app/usr/bin/prog")).unwrap(), "old");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_install_cut_short_between_the_two_renames_is_mended() {
        let dir = scratch("cut");
        std::fs::create_dir_all(dir.join(OLD)).unwrap();
        std::fs::write(dir.join(OLD).join("prog"), "old").unwrap();
        std::fs::create_dir_all(dir.join(NEW)).unwrap();
        tidy(&dir).unwrap();
        assert_eq!(std::fs::read_to_string(dir.join(APP).join("prog")).unwrap(), "old");
        assert!(!dir.join(NEW).exists() && !dir.join(OLD).exists());
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[cfg(all(test, target_os = "macos"))]
mod mac_tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    fn folder(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("omoio-bundle-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// `Fake.app`, with a program that says `says` and a link to it.
    fn bundle(at: &Path, says: &str) {
        let programs = at.join("Fake.app").join("Contents").join("MacOS");
        std::fs::create_dir_all(&programs).unwrap();
        let program = programs.join("fake");
        std::fs::write(&program, format!("#!/bin/sh\necho {says}\n")).unwrap();
        std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).unwrap();
        std::os::unix::fs::symlink("fake", programs.join("link")).unwrap();
    }

    fn said(folder: &Path) -> String {
        let out = std::process::Command::new(in_bundle(folder, "Fake.app", "link")).output().unwrap();
        String::from_utf8(out.stdout).unwrap().trim().to_string()
    }

    #[test]
    fn an_app_is_put_in_from_a_zip_and_replaced_from_a_disk_image() {
        let dir = folder("both");
        let inside = dir.join("made").join("fake-1.0");
        bundle(&inside, "one");
        let zip = dir.join("fake.zip");
        run(std::process::Command::new("/usr/bin/ditto").args(["-c", "-k", "--keepParent"]).arg(&inside).arg(&zip)).unwrap();
        install(&zip, &dir, |new| std::fs::write(new.join("version"), "1")).unwrap();
        assert_eq!(said(&dir), "one");
        std::fs::create_dir_all(dir.join("saves")).unwrap();

        let next = dir.join("next");
        bundle(&next, "two");
        let image = dir.join("fake.dmg");
        run(std::process::Command::new("/usr/bin/hdiutil").args(["create", "-srcfolder"]).arg(&next).arg(&image)).unwrap();
        install(&image, &dir, |_| Ok(())).unwrap();
        assert_eq!(said(&dir), "two");
        assert!(!dir.join(APP).join("version").exists(), "nothing of the old one is left");
        assert!(dir.join("saves").is_dir());
        assert!([UNPACKING, NEW, OLD].iter().all(|left| !dir.join(left).exists()));

        std::fs::write(dir.join("bad.zip"), "not a zip").unwrap();
        assert!(install(&dir.join("bad.zip"), &dir, |_| Ok(())).is_err());
        assert_eq!(said(&dir), "two", "the old one stays");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The downloads themselves, which packaging/mac/emulators.sh leaves in
    /// the folder named in OMOIO_MAC_DOWNLOADS.
    #[test]
    #[ignore = "needs the emulators' downloads"]
    fn the_real_downloads_are_put_in() {
        let downloads = PathBuf::from(std::env::var_os("OMOIO_MAC_DOWNLOADS").unwrap());
        let file = |end: &str| {
            let all = std::fs::read_dir(&downloads).unwrap().flatten().map(|entry| entry.path());
            all.into_iter().find(|path| path.to_string_lossy().ends_with(end)).unwrap_or_else(|| panic!("no {end}"))
        };
        for (end, name, program) in [
            ("_macos_aarch64.7z", "RPCS3.app", "rpcs3"),
            (crate::backends::azahar::release::FILE, "Azahar.app", "azahar"),
            (crate::backends::cemu::release::OFFICIAL.file, "Cemu.app", "Cemu"),
            (crate::backends::dolphin::release::FILE, "Dolphin.app", "Dolphin"),
        ] {
            let dir = folder(name);
            install(&file(end), &dir, |_| Ok(())).unwrap_or_else(|why| panic!("{name}: {why}"));
            let program = in_bundle(&dir, name, program);
            assert!(program.metadata().unwrap().permissions().mode() & 0o111 != 0, "{name} can be started");
            let _ = std::fs::remove_dir_all(&dir);
        }
    }
}
