#![deny(unsafe_code)]

slint::include_modules!();

/// Ponto de entrada compartilhado entre desktop e Android.
pub fn run() -> Result<(), slint::PlatformError> {
    let window = MainWindow::new()?;
    window.set_app_title(lastra_core::app_title().into());
    window.set_app_subtitle(lastra_core::app_subtitle().into());
    window.run()
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: slint::android::AndroidApp) {
    slint::android::init(app).expect("Falha ao inicializar Slint no Android");
    run().expect("Falha ao executar o app no Android");
}
