#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::{webview::WebviewWindowBuilder, Manager, WebviewUrl};
use tauri_plugin_opener::OpenerExt;

const APP_URL: &str = "https://perchance.org/corex-nuage";

const PAGE_SCRIPT: &str = r##"
(() => {
    const selectors = [
        "#adCtn",
        "#menuBarEl",
        "#perchance-error-indicator",
        "#minimalModeMenuBtn",
        "#perchanceConsoleEl",
        "#mainModelTextEditorCtn",
        "#mainOutputTemplateEditorCtn"
    ];

    function removeUnwantedElements() {
        for (const element of document.querySelectorAll(selectors.join(","))) {
            element.remove();
        }
    }

    function initialize() {
        if (!document.body) {
            setTimeout(initialize, 10);
            return;
        }

        removeUnwantedElements();

        const observer = new MutationObserver(removeUnwantedElements);
        observer.observe(document.body, {
            childList: true,
            subtree: true
        });
    }

    window.addEventListener("keydown", (event) => {
        const control = event.ctrlKey || event.metaKey;
        if (event.key === "F5" || (control && event.key.toLowerCase() === "r")) {
            event.preventDefault();
            window.location.reload();
        }
    }, true);

    initialize();
})();
"##;

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.show();
                let _ = window.set_focus();
            }
        }))
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let app_handle = app.handle().clone();
            let url = APP_URL.parse().expect("Invalid application URL");

            WebviewWindowBuilder::new(app, "main", WebviewUrl::External(url))
                .title("Corex-Nuage")
                .inner_size(1000.0, 700.0)
                .min_inner_size(700.0, 550.0)
                .resizable(true)
                .center()
                .initialization_script(PAGE_SCRIPT)
                .on_navigation(move |url| {
                    let host = url.host_str().unwrap_or_default();
                    if host == "perchance.org" || host.ends_with(".perchance.org") {
                        true
                    } else {
                        let _ = app_handle.opener().open_url(url.as_str(), None::<&str>);
                        false
                    }
                })
                .build()?;

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("Error while running Corex Nuage");
}
