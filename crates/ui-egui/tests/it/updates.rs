//! Updates (issue #28): Help ▸ Check for updates, Preferences ▸ Updates, the automatic check and
//! downloading and installing, with stand-in release sources and installers (no network, no
//! processes).

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use pdfcraft_ui_egui::PdfCraftApp;
use pdfcraft_ui_egui::settings::PdfCraftSettings;
use pdfcraft_ui_egui::updates::{Asset, Release, UpdateError, UpdateInstaller, UpdateSource, is_newer};

use crate::support::AppHarness;

/// The saved settings with these update preferences (as `{"auto": …}` JSON).
fn with_updates(json: &str, auto: Option<bool>) -> PdfCraftSettings {
    let mut s = PdfCraftSettings::default();
    s.print.pedeefe_updates = Some(json.to_string());
    s.layout.update_check_at_start = auto;
    s
}

/// The update preferences in saved settings.
fn updates_of(s: &PdfCraftSettings) -> serde_json::Value {
    s.print.pedeefe_updates.as_deref().and_then(|t| serde_json::from_str(t).ok()).unwrap_or_default()
}

const PAGE: &str = "https://github.com/Phreezi/printcraft/releases";

fn release(v: &str, installer: bool) -> Release {
    Release {
        url: format!("{PAGE}/tag/{v}"),
        version: v.to_string(),
        installer: installer.then(|| Asset {
            name: "pedeefe-99.0.0-windows-x64.msi".into(),
            url: format!("{PAGE}/download/{v}/pedeefe-99.0.0-windows-x64.msi"),
            size: 1000,
        }),
        checksums: installer.then(|| Asset { name: "SHA256SUMS".into(), url: format!("{PAGE}/download/{v}/SHA256SUMS"), size: 100 }),
    }
}

fn source(answer: Result<&str, &str>) -> UpdateSource {
    let answer = answer.map(str::to_string).map_err(str::to_string);
    Arc::new(move || answer.clone().map(|v| release(&v, false)))
}

fn harness(answer: Result<&str, &str>) -> Harness<'static, PdfCraftApp> {
    Harness::builder().with_size(egui::vec2(1200.0, 800.0)).build_eframe(move |cc| {
        crate::support::install_runtime(&cc.egui_ctx);
        let mut app = crate::control::new_app();
        app.set_option(&egui::Context::default(), "language", "en").unwrap();
        app.update_source = Some(source(answer));
        app
    })
}

/// Run frames until `done` holds (background work reports on its own thread), or give up.
fn wait(h: &mut Harness<'static, PdfCraftApp>, done: impl Fn(&Harness<'static, PdfCraftApp>) -> bool) {
    for _ in 0..400 {
        h.run_steps(2);
        if done(h) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    h.run_steps(2);
}

/// Run frames until the background check has reported.
fn settle(h: &mut Harness<'static, PdfCraftApp>) {
    wait(h, |h| h.query_by_label_contains("Checking for a newer version").is_none());
}

#[test]
fn versions_compare_by_number() {
    assert!(is_newer("v0.2.0", "0.1.1"));
    assert!(is_newer("v0.1.10", "0.1.9"));
    assert!(is_newer("1", "0.9.9"));
    assert!(!is_newer("v0.1.1", "0.1.1"));
    assert!(!is_newer("v0.1.0", "0.1.1"));
    assert!(!is_newer("v0.1.1-beta.2", "0.1.1"), "a pre-release comes before its release");
    assert!(is_newer("v0.1.1", "0.1.1-beta.2"), "the release is newer than its pre-releases");
    assert!(is_newer("v0.2.1-test.10", "0.2.1-test.9"), "test builds compare by number");
    assert!(!is_newer("v0.2.1-test.9", "0.2.1-test.10"));
    assert!(!is_newer("v0.2.1-test.9", "0.2.1-test.9"));
    assert!(is_newer("v0.2.2-test.1", "0.2.1-test.40"), "the core version comes first");
    // The workspace moved to 0.3.0 with PdfCraft's version: its test builds replace the 0.2.1 ones.
    assert!(is_newer("v0.3.0-test.41", "0.2.1-test.40"));
    assert!(is_newer("v0.3.0-test.1", "0.2.1-test.99"), "whatever the run numbers");
    assert!(!is_newer("v0.2.1-test.99", "0.3.0-test.41"), "an older line is never offered");
    assert!(is_newer("v0.2.1-rc.1", "0.2.1-beta.5"), "identifiers compare in ASCII order");
    assert!(is_newer("v0.2.1-test.1.1", "0.2.1-test.1"), "more identifiers win a tie");
    assert!(!is_newer("v0.2.1+build.5", "0.2.1"), "build metadata is ignored");
    assert!(!is_newer("v0.2.1-te$t.1", "0.2.0"), "a malformed pre-release doesn't parse");
    assert!(!is_newer("nightly", "0.1.1"), "a tag that isn't a version is never newer");
    assert!(!is_newer("v1.2.3.4", "0.1.1"));
    assert!(!is_newer("v99999999999999999999.0.0", "0.1.1"), "out of range");
}

#[test]
fn a_newer_release_is_offered_for_download() {
    let mut h = harness(Ok("v99.0.0"));
    h.execute("help.check_updates");
    settle(&mut h);
    h.get_by_label_contains("PeDeeFe 99.0.0 is available");
    // No installer here (other systems): the release page offers the download.
    h.get_by_label("Download");
    assert!(h.query_by_label("Download and install").is_none());
    h.get_by_label("Later").click();
    h.run_steps(3);
    assert!(h.query_by_label_contains("is available").is_none(), "Later closes the dialog");
}

#[test]
fn an_up_to_date_or_failed_check_says_so() {
    let mut h = harness(Ok(concat!("v", env!("CARGO_PKG_VERSION"))));
    h.execute("help.check_updates");
    settle(&mut h);
    h.get_by_label_contains("You're using the latest version");
    assert!(h.query_by_label("Download").is_none());

    let mut h = harness(Err("couldn't reach GitHub"));
    h.execute("help.check_updates");
    settle(&mut h);
    h.get_by_label_contains("Couldn't check for updates. Check that you're connected to the internet");
    h.get_by_label("couldn't reach GitHub");
}

/// A source that counts its calls.
fn counted(answer: &'static str) -> (UpdateSource, Arc<AtomicUsize>) {
    let calls = Arc::new(AtomicUsize::new(0));
    let c = calls.clone();
    (
        Arc::new(move || {
            c.fetch_add(1, Ordering::SeqCst);
            Ok(release(answer, false))
        }),
        calls,
    )
}

/// MELHORIAS item 3: the automatic check asks at every start (once per session) and offers a
/// newer version in a window until it is installed or not to be reminded of that version.
#[test]
fn the_automatic_check_offers_a_newer_version_at_every_start() {
    let (src, calls) = counted("v99.0.0");
    let mut h = Harness::builder().with_size(egui::vec2(1200.0, 800.0)).build_eframe(move |cc| {
        crate::support::install_runtime(&cc.egui_ctx);
        let mut app = crate::control::new_app();
        app.set_option(&egui::Context::default(), "language", "en").unwrap();
        app.update_source = Some(src);
        app
    });
    h.run_steps(2);
    // Nothing is asked until the desktop app starts the automatic check.
    assert_eq!(calls.load(Ordering::SeqCst), 0);
    assert!(h.state().auto_update_check(), "on by default");
    let t = 1_800_000_000;
    assert!(h.state_mut().start_automatic_update_check(t));
    wait(&mut h, |h| h.state().update_notice().is_some());
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    // A window with three answers; nothing downloads on its own.
    h.get_by_label_contains("PeDeeFe 99.0.0 is available");
    h.get_by_label("Download");
    h.get_by_label("Don't remind me again");
    assert!(h.query_by_label_contains("Downloading").is_none());
    h.get_by_label("Later").click();
    h.run_steps(3);
    assert!(h.state().update_notice().is_none(), "Later closes it");
    // Once per session.
    assert!(!h.state_mut().start_automatic_update_check(t + 60));

    // The next start (a minute later) asks and offers it again.
    let saved = h.state().settings_snapshot();
    let start = |saved: &PdfCraftSettings| {
        let (src, calls) = counted("v99.0.0");
        let saved = saved.clone();
        let mut h = Harness::builder().with_size(egui::vec2(1200.0, 800.0)).build_eframe(move |cc| {
            crate::support::install_runtime(&cc.egui_ctx);
            let mut app = crate::control::new_app();
            app.apply_settings(&saved);
            app.set_option(&egui::Context::default(), "language", "en").unwrap();
            app.update_source = Some(src);
            app
        });
        h.run_steps(2);
        assert!(h.state_mut().start_automatic_update_check(t + 60));
        wait(&mut h, |_| calls.load(Ordering::SeqCst) == 1);
        wait(&mut h, |h| h.state().update_notice().is_some());
        h
    };
    let mut next = start(&saved);
    assert!(next.state().update_notice().is_some(), "offered at every start");
    // Don't remind me again: that version is not offered any more (remembered).
    next.get_by_label("Don't remind me again").click();
    next.run_steps(3);
    assert!(next.state().update_notice().is_none());
    let saved = next.state().settings_snapshot();
    let quiet = start(&saved);
    assert!(quiet.state().update_notice().is_none(), "the dismissed version stays quiet");
    // A newer one than that is offered again.
    let mut later = crate::control::new_app();
    later.apply_settings(&saved);
    later.update_source = Some(counted("v99.1.0").0);
    assert!(later.start_automatic_update_check(t));

    // Turned off: never.
    let mut off = crate::control::new_app();
    off.apply_settings(&with_updates(r#"{"last_check": 0}"#, Some(false)));
    off.update_source = Some(counted("v99.0.0").0);
    assert!(!off.auto_update_check());
    assert!(!off.start_automatic_update_check(t));
    // Malformed settings keep the defaults.
    let mut odd = crate::control::new_app();
    odd.apply_settings(&with_updates(r#"{"auto": "yes", "last_check": -5, "skipped": 7}"#, None));
    assert!(odd.auto_update_check());
    // Without a source (the web build) nothing is asked.
    assert!(!crate::control::new_app().start_automatic_update_check(t));
}

/// The window waits for a dialog to close (Quick Print's, Preferences…).
#[test]
fn the_update_window_waits_for_a_dialog() {
    let (src, _) = counted("v99.0.0");
    let mut h = Harness::builder().with_size(egui::vec2(1200.0, 800.0)).build_eframe(move |cc| {
        crate::support::install_runtime(&cc.egui_ctx);
        let mut app = crate::control::new_app();
        app.set_option(&egui::Context::default(), "language", "en").unwrap();
        app.update_source = Some(src);
        app
    });
    h.run_steps(2);
    assert!(h.execute("app.preferences"));
    h.run_steps(2);
    assert!(h.state_mut().start_automatic_update_check(1_800_000_000));
    wait(&mut h, |h| h.state().update_notice().is_some());
    assert!(h.query_by_label("Don't remind me again").is_none(), "not over a dialog");
    h.set_option("dialog", "none").unwrap();
    h.run_steps(3);
    h.get_by_label("Don't remind me again");
}

#[test]
fn an_automatic_check_without_news_stays_quiet() {
    for answer in [Ok(concat!("v", env!("CARGO_PKG_VERSION"))), Err("offline")] {
        let mut h = harness(answer);
        h.run_steps(2);
        assert!(h.state_mut().start_automatic_update_check(1_800_000_000));
        settle(&mut h);
        std::thread::sleep(std::time::Duration::from_millis(50));
        h.run_steps(4);
        assert!(h.state().update_notice().is_none(), "{answer:?}");
        assert!(h.query_by_label_contains("is available").is_none());
        assert!(h.query_by_label_contains("Couldn't check").is_none(), "errors aren't shown unasked");
    }
}

/// What a stand-in installer was asked to do.
#[derive(Default)]
struct Calls {
    downloads: usize,
    launched: Vec<PathBuf>,
}

type DownloadStep = Box<dyn Fn(&pdfcraft_ui_egui::updates::Progress) -> Result<PathBuf, UpdateError> + Send + Sync>;

/// An app offering `v99.0.0` with an installer; `download` decides how its download goes and
/// `launch_ok` whether the installer starts.
fn installing(download: DownloadStep, launch_ok: bool, dirty: bool) -> (Harness<'static, PdfCraftApp>, Arc<Mutex<Calls>>) {
    let calls = Arc::new(Mutex::new(Calls::default()));
    let (dc, lc) = (calls.clone(), calls.clone());
    let download = Arc::new(download);
    let mut h = Harness::builder().with_size(egui::vec2(1200.0, 900.0)).build_eframe(move |cc| {
        crate::support::install_runtime(&cc.egui_ctx);
        let mut app = crate::control::new_app();
        if dirty {
            let ctx = egui::Context::default();
            app.open_bytes(&ctx, "doc.pdf", None, fixture()).expect("fixture opens");
            app.apply_edit(&ctx, pdfcraft_engine::Edit::RotatePages { pages: vec![0], degrees: 90 });
        }
        app.update_source = Some(Arc::new(|| Ok(release("v99.0.0", true))));
        let download = download.clone();
        app.update_installer = Some(UpdateInstaller {
            download: Arc::new(move |r: &Release, p| {
                assert!(r.installer.is_some());
                dc.lock().unwrap().downloads += 1;
                download(p)
            }),
            launch: Arc::new(move |path: &Path| {
                lc.lock().unwrap().launched.push(path.to_path_buf());
                if launch_ok { Ok(()) } else { Err(UpdateError::Launch("PowerShell is missing".into())) }
            }),
        });
        app.set_option(&egui::Context::default(), "dialog", "updates").unwrap();
        app
    });
    h.run_steps(3);
    h.get_by_label("Check now").click();
    wait(&mut h, |h| h.query_by_label("Download and install").is_some());
    (h, calls)
}

/// A one-page PDF.
fn fixture() -> Vec<u8> {
    let objs =
        ["<< /Type /Catalog /Pages 2 0 R >>", "<< /Type /Pages /Kids [3 0 R] /Count 1 /MediaBox [0 0 200 300] >>", "<< /Type /Page /Parent 2 0 R >>"];
    let mut out = b"%PDF-1.7\n".to_vec();
    let mut offsets = Vec::new();
    for (i, o) in objs.iter().enumerate() {
        offsets.push(out.len());
        out.extend_from_slice(format!("{} 0 obj\n{o}\nendobj\n", i + 1).as_bytes());
    }
    let xref = out.len();
    out.extend_from_slice(format!("xref\n0 {}\n0000000000 65535 f \n", objs.len() + 1).as_bytes());
    for o in offsets {
        out.extend_from_slice(format!("{o:010} 00000 n \n").as_bytes());
    }
    out.extend_from_slice(format!("trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n", objs.len() + 1).as_bytes());
    out
}

fn close_root(h: &mut Harness<'static, PdfCraftApp>) {
    h.input_mut().viewports.entry(egui::ViewportId::ROOT).or_default().events.push(egui::ViewportEvent::Close);
}

fn root_close_sent(h: &Harness<'static, PdfCraftApp>) -> bool {
    h.output().viewport_output.get(&egui::ViewportId::ROOT).is_some_and(|v| v.commands.iter().any(|c| matches!(c, egui::ViewportCommand::Close)))
}

/// Run frames until the quit asks about unsaved changes; `false` if it never does.
fn ask_to_save(h: &mut Harness<'static, PdfCraftApp>) -> bool {
    wait(h, |h| h.query_all_by_label_contains("Save changes to").next().is_some());
    h.query_all_by_label_contains("Save changes to").next().is_some()
}

/// Run frames one at a time until the app asks to close; `false` if it never does.
fn wait_for_close(h: &mut Harness<'static, PdfCraftApp>) -> bool {
    for _ in 0..400 {
        h.step();
        if root_close_sent(h) {
            return true;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    false
}

#[test]
fn preferences_show_the_version_the_switch_and_the_check() {
    let (src, calls) = counted(concat!("v", env!("CARGO_PKG_VERSION")));
    let mut h = Harness::builder().with_size(egui::vec2(1200.0, 900.0)).build_eframe(move |cc| {
        crate::support::install_runtime(&cc.egui_ctx);
        let mut app = crate::control::new_app();
        app.update_source = Some(src);
        app.set_option(&egui::Context::default(), "dialog", "updates").unwrap();
        app
    });
    h.run_steps(3);
    h.get_by_label("Current version");
    h.get_by_label(pdfcraft_ui_egui::updates::APP_VERSION);
    // Up to date.
    h.get_by_label("Check now").click();
    wait(&mut h, |h| h.query_by_label_contains("You're using the latest version").is_some());
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    h.get_by_label("Check now");
    // The switch is remembered.
    h.get_by_label("Check for updates automatically").click();
    h.run_steps(2);
    assert!(!h.state().auto_update_check());
    assert_eq!(h.state().settings_snapshot().layout.update_check_at_start, Some(false));
}

#[test]
fn download_progress_and_errors_show_in_preferences() {
    // The download waits until the test lets it finish, with a known amount done.
    let gate = Arc::new(Mutex::new(None::<Result<PathBuf, UpdateError>>));
    let g = gate.clone();
    let step: DownloadStep = Box::new(move |p| {
        p.set(250, Some(1000));
        loop {
            if p.cancelled() {
                return Err(UpdateError::Cancelled);
            }
            if let Some(r) = g.lock().unwrap().take() {
                return r;
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
    });
    let (mut h, calls) = installing(step, true, false);
    h.get_by_label_contains("PeDeeFe 99.0.0 is available");
    h.get_by_label("Download and install").click();
    wait(&mut h, |h| h.query_by_label_contains("250 bytes of 1000 bytes").is_some());
    h.get_by_label_contains("Downloading PeDeeFe 99.0.0");
    h.get_by_label("Cancel");
    assert!(h.query_by(|n| n.label().as_deref() == Some("Check now") && n.is_disabled()).is_some(), "no new check while downloading");
    // The checksum doesn't match: said plainly, nothing installed, and it can be tried again.
    *gate.lock().unwrap() = Some(Err(UpdateError::Mismatch));
    wait(&mut h, |h| h.query_by_label_contains("checksum doesn't match").is_some());
    h.get_by_label_contains("The downloaded file is damaged or was changed");
    h.get_by_label("Try again");
    assert!(calls.lock().unwrap().launched.is_empty());
    assert!(!root_close_sent(&h));
    // Cancelling a second attempt goes back to the offer, without an error.
    h.get_by_label("Try again").click();
    wait(&mut h, |h| h.query_by_label("Cancel").is_some());
    h.get_by_label("Cancel").click();
    wait(&mut h, |h| h.query_by_label("Download and install").is_some());
    assert!(h.query_by_label_contains("cancelled").is_none());
    assert_eq!(calls.lock().unwrap().downloads, 2);
    // A missing checksum and a network failure, in plain words with the detail below.
    for (error, words) in [
        (UpdateError::NoChecksum, "the release has no checksum for it"),
        (UpdateError::TooLarge, "much larger than expected"),
        (UpdateError::Network("timed out".into()), "Check that you're connected to the internet"),
    ] {
        *gate.lock().unwrap() = Some(Err(error));
        h.query_by_label("Download and install").or_else(|| h.query_by_label("Try again")).expect("the download is offered").click();
        wait(&mut h, |h| h.query_by_label_contains(words).is_some());
        h.get_by_label_contains(words);
    }
    h.get_by_label("timed out");
}

#[test]
fn a_verified_download_installs_after_the_app_closes() {
    let msi = PathBuf::from("pedeefe-99.0.0-windows-x64.msi");
    let path = msi.clone();
    let (mut h, calls) = installing(Box::new(move |_| Ok(path.clone())), true, false);
    h.get_by_label("Download and install").click();
    assert!(wait_for_close(&mut h), "the app closes to install");
    assert!(h.query_by_label("Check now").is_none(), "the Updates window closed");
    assert!(calls.lock().unwrap().launched.is_empty(), "the installer starts only as the app closes");
    close_root(&mut h);
    h.step();
    assert_eq!(calls.lock().unwrap().launched, vec![msi]);
}

/// The restart that installs an update opens the same files again, at their pages and with the
/// same tab in front, even with Reopen the last session off; the start after it follows the
/// preference again.
#[test]
fn the_files_open_before_an_update_open_again_after_it() {
    let dir = std::env::temp_dir().join(format!("pedeefe-update-resume-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let files: Vec<String> = ["a.pdf", "b.pdf"]
        .iter()
        .map(|n| {
            let p = dir.join(n);
            std::fs::write(&p, fixture()).unwrap();
            p.to_string_lossy().into_owned()
        })
        .collect();
    let (mut h, calls) = installing(Box::new(|_| Ok(PathBuf::from("pedeefe-99.0.0-windows-x64.msi"))), true, false);
    // Files open once no dialog is in front (Preferences is opened again below).
    h.set_option("dialog", "none").unwrap();
    for f in &files {
        h.state_mut().open_path(f);
    }
    // Files open on a worker thread.
    wait(&mut h, |h| h.state().views.len() == 2);
    h.set_option("dialog", "updates").unwrap();
    h.run_steps(3);
    assert_eq!(h.state().views.len(), 2);
    h.state_mut().active = Some(0);
    h.run_steps(3);
    assert!(!h.state().reopen_last_session, "the preference is off");
    h.get_by_label("Download and install").click();
    assert!(wait_for_close(&mut h));
    close_root(&mut h);
    h.step();
    assert_eq!(calls.lock().unwrap().launched.len(), 1, "the installer started");
    let settings = h.state().settings_snapshot();

    let paths = |app: &PdfCraftApp| -> Vec<String> {
        app.views.iter().map(|v| app.session.get(v.id).and_then(|d| d.path.clone()).unwrap_or_default()).collect()
    };
    // A start on `settings`, reopening the last files as the desktop app does; files open on a
    // worker thread.
    let start = |settings: PdfCraftSettings, expect: usize| {
        let mut h = Harness::builder().with_size(egui::vec2(1200.0, 800.0)).build_eframe(move |cc| {
            crate::support::install_runtime(&cc.egui_ctx);
            let mut app = crate::control::new_app();
            app.apply_settings(&settings);
            app.reopen_last_files(&[]);
            app
        });
        wait(&mut h, |h| h.state().views.len() >= expect);
        h
    };
    let next = start(settings, 2);
    assert_eq!(paths(next.state()), files, "the new version opens the same files");
    assert_eq!(next.state().active, Some(0), "with the same tab in front");
    // Once: the start after that follows the preference (off) again.
    let after = start(next.state().settings_snapshot(), 0);
    assert!(after.state().views.is_empty(), "a normal start reopens nothing");
    std::fs::remove_dir_all(&dir).ok();
}

/// Cancelling the close keeps the files from being reopened at a later, ordinary start.
#[test]
fn a_cancelled_update_close_does_not_reopen_files_later() {
    let (mut h, _calls) = installing(Box::new(|_| Ok(PathBuf::from("x.msi"))), true, true);
    h.get_by_label("Download and install").click();
    // Unsaved changes: the quit asks first, before the window closes.
    assert!(ask_to_save(&mut h));
    h.get_by_label("Cancel").click();
    h.run_steps(3);
    let settings = h.state().settings_snapshot();
    assert_eq!(updates_of(&settings)["resume"], false);
    assert!(settings.session.last_session.is_none(), "nothing kept with the preference off");
}

#[test]
fn unsaved_changes_are_asked_about_and_cancelling_keeps_the_update_ready() {
    let msi = PathBuf::from("pedeefe-99.0.0-windows-x64.msi");
    let path = msi.clone();
    let (mut h, calls) = installing(Box::new(move |_| Ok(path.clone())), true, true);
    h.get_by_label("Download and install").click();
    assert!(ask_to_save(&mut h), "the quit asks about the unsaved changes first");
    assert!(h.query_all_by_label_contains("Save changes to “doc.pdf”").next().is_some());
    h.get_by_label("Cancel").click();
    h.run_steps(3);
    assert!(calls.lock().unwrap().launched.is_empty(), "cancelled: nothing installs");
    assert_eq!(h.state().views.len(), 1, "the document stays open");
    h.get_by_label_contains("The update wasn't installed");
    // The Updates window offers to install the downloaded update.
    h.set_option("dialog", "updates").unwrap();
    h.run_steps(3);
    h.get_by_label_contains("PeDeeFe 99.0.0 is downloaded and verified");
    h.get_by_label("Install and restart").click();
    assert!(ask_to_save(&mut h));
    h.get_by_label("Don't save").click();
    // The quit goes ahead once the document is closed: the window closes and the installer starts.
    assert!(wait_for_close(&mut h));
    close_root(&mut h);
    h.step();
    assert_eq!(calls.lock().unwrap().launched, vec![msi]);
}

#[test]
fn an_installer_that_cannot_start_cancels_the_close_and_says_why() {
    let (mut h, calls) = installing(Box::new(|_| Ok(PathBuf::from("x.msi"))), false, false);
    h.get_by_label("Download and install").click();
    assert!(wait_for_close(&mut h));
    close_root(&mut h);
    h.run_steps(3);
    assert_eq!(calls.lock().unwrap().launched.len(), 1);
    h.get_by_label("The installer couldn't be started.");
    h.get_by_label("PowerShell is missing");
}

#[test]
fn the_screenshot_states_render() {
    for state in ["idle", "up-to-date", "available", "downloading", "ready", "failed", "error"] {
        let mut h = Harness::builder().with_size(egui::vec2(1200.0, 900.0)).build_eframe(move |cc| {
            crate::support::install_runtime(&cc.egui_ctx);
            let mut app = crate::control::new_app();
            app.set_option(&egui::Context::default(), "dialog", "updates").unwrap();
            app.set_option(&egui::Context::default(), "update-state", state).unwrap();
            app
        });
        h.run_steps(3);
        h.get_by_label("Check now");
        let marker = match state {
            "idle" => "Check for updates automatically",
            "up-to-date" => "You're using the latest version",
            "available" => "Download and install",
            "downloading" => "Downloading PeDeeFe",
            "ready" => "Install and restart",
            "failed" => "checksum doesn't match",
            _ => "Couldn't check for updates",
        };
        assert!(h.query_by_label_contains(marker).is_some(), "{state}: {marker}");
    }
    assert!(crate::control::new_app().set_option(&egui::Context::default(), "update-state", "bogus").is_err());
}
