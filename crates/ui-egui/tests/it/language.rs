//! The interface language: the first-run "Choose your language / Escolha o idioma" prompt and the
//! Preferences choice, which offer exactly English and European Portuguese.

use egui::accesskit::Role;
use egui::{Key, Modifiers};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use pdfcraft_ui_egui::PdfCraftApp;
use pdfcraft_ui_egui::settings::{PdfCraftSettings, import_json};

/// Whether the Preferences window is on screen: its search field shows while it is open.
fn preferences_shown(h: &Harness<'static, PdfCraftApp>) -> bool {
    h.query_by_role_and_label(Role::TextInput, "Search settings").is_some()
}

const TITLE: &str = "Choose your language / Escolha o idioma";

/// The app as the desktop app starts it: settings restored (`None`: a first start), then asked.
fn first_start(settings: Option<PdfCraftSettings>) -> Harness<'static, PdfCraftApp> {
    let mut h = Harness::builder().with_size(egui::vec2(1200.0, 800.0)).build_eframe(move |cc| {
        crate::support::install_runtime(&cc.egui_ctx);
        let mut app = crate::control::new_app();
        if let Some(saved) = &settings {
            app.apply_settings(saved);
        }
        app.ask_language_if_unset();
        app
    });
    h.run_steps(4);
    h
}

#[test]
fn first_start_asks_for_the_language_and_applies_it_at_once() {
    let mut h = first_start(None);
    assert!(h.state().language_prompt);
    h.get_by_label(TITLE);
    // Both hints, each in its own language.
    h.get_by_label("You can change it later in Preferences.");
    h.get_by_label("Pode alterá-lo mais tarde nas Preferências.");
    // Escape and the app's shortcuts don't get past it.
    h.key_press(Key::Escape);
    h.key_press_modifiers(Modifiers::COMMAND, Key::Comma);
    h.run_steps(2);
    assert!(h.state().language_prompt, "Escape doesn't dismiss the prompt");
    assert!(!preferences_shown(&h), "no shortcut runs under the prompt");

    h.get_by_role_and_label(Role::Button, "Português (Portugal)").click();
    h.run_steps(3);
    assert!(!h.state().language_prompt);
    assert_eq!(h.state().language, "pt-pt");
    assert!(h.query_by_label(TITLE).is_none(), "the prompt is gone");
    // The home screen is in Portuguese in the same run, not after a restart.
    h.get_by_label("Bem-vindo ao PeDeeFe");
    assert!(h.query_all_by_label("Ferramentas recomendadas").next().is_some());
    assert!(h.query_by_label("Recommended tools").is_none());

    // Saved: the next start neither asks again nor forgets the choice.
    let saved = h.state().settings_snapshot();
    let next = first_start(Some(saved));
    assert!(!next.state().language_prompt);
    assert_eq!(next.state().language, "pt-pt");
    next.get_by_label("Bem-vindo ao PeDeeFe");
}

#[test]
fn choosing_english_keeps_the_english_interface() {
    let mut h = first_start(None);
    h.get_by_role_and_label(Role::Button, "English").click();
    h.run_steps(3);
    assert!(!h.state().language_prompt);
    assert_eq!(h.state().language, "en");
    h.get_by_label("Welcome to PeDeeFe");
    let next = first_start(Some(h.state().settings_snapshot()));
    assert!(!next.state().language_prompt);
}

#[test]
fn only_an_explicit_choice_of_an_offered_language_skips_the_prompt() {
    for (settings, asks) in [
        ("{}", true),
        ("not json", true),
        (r#"{"language":"auto"}"#, true),
        // Languages upstream PdfCraft offers but PeDeeFe doesn't.
        (r#"{"language":"ja"}"#, true),
        (r#"{"language":"pt-br"}"#, true),
        (r#"{"language":"en"}"#, false),
        (r#"{"language":"pt-pt"}"#, false),
    ] {
        let mut app = crate::control::new_app();
        app.apply_settings(&import_json(settings).0);
        app.ask_language_if_unset();
        assert_eq!(app.language_prompt, asks, "{settings}");
    }
    // `--language` (and the control channel) answers it too.
    let mut app = crate::control::new_app();
    app.ask_language_if_unset();
    app.set_option(&egui::Context::default(), "language", "pt-pt").unwrap();
    assert!(!app.language_prompt);
    // Screenshots and scripts can show and hide it.
    app.set_option(&egui::Context::default(), "language-prompt", "show").unwrap();
    assert!(app.language_prompt);
    app.set_option(&egui::Context::default(), "language-prompt", "hide").unwrap();
    assert!(!app.language_prompt);
    assert!(app.set_option(&egui::Context::default(), "language-prompt", "maybe").is_err());
    // Unknown codes change nothing.
    assert!(!app.choose_language("xx"));
    assert_eq!(app.language, "pt-pt");
}

/// Open the Preferences language selector (named "Interface language" in either language).
fn open_language_menu(h: &mut Harness<'static, PdfCraftApp>) {
    let named = |text: Option<String>| text.is_some_and(|t| t == "Interface language" || t == "Idioma da interface");
    h.get_by(|n| named(n.label()) && !matches!(n.role(), Role::Label | Role::GenericContainer | Role::Group)).click();
    h.run_steps(2);
}

/// Press the Preferences window's Apply button, labelled `label` in the language shown.
fn apply(h: &mut Harness<'static, PdfCraftApp>, label: &str) {
    h.get_by(|n| n.role() == Role::Button && n.label().as_deref() == Some(label)).click();
    h.run_steps(3);
}

#[test]
fn preferences_offer_english_and_european_portuguese_only() {
    let mut h = Harness::builder().with_size(egui::vec2(1200.0, 800.0)).build_eframe(|cc| {
        crate::support::install_runtime(&cc.egui_ctx);
        let mut app = crate::control::new_app();
        // A setting from elsewhere (`auto`, a language this build doesn't embed) still shows as
        // what it is.
        app.set_option(&egui::Context::default(), "language", "auto").unwrap();
        app.set_option(&egui::Context::default(), "dialog", "preferences").unwrap();
        app
    });
    h.run_steps(4);
    open_language_menu(&mut h);
    h.get_by_label("English");
    h.get_by_label("Português (Portugal)");
    for not_offered in ["Auto", "Español", "Čeština", "Português (Brasil)", "简体中文", "繁體中文"] {
        assert!(h.query_by_label(not_offered).is_none(), "{not_offered} is offered");
    }
    h.get_by_label("Português (Portugal)").click();
    h.run_steps(3);
    assert!(preferences_shown(&h));
    // The dialog is relabelled at once, as a preview; Apply keeps the pick.
    assert!(h.query_all_by_label("Idioma da interface").next().is_some());
    apply(&mut h, "Aplicar");
    assert_eq!(h.state().language, "pt-pt");

    open_language_menu(&mut h);
    h.get_by_label("English").click();
    h.run_steps(3);
    assert!(h.query_all_by_label("Interface language").next().is_some());
    apply(&mut h, "Apply");
    assert_eq!(h.state().language, "en");
}
