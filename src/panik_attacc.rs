// You should turn back
use std::panic;
use colored::Colorize;

// HAHAHAHAHAHAH
unsafe extern "C" {
    fn panik_attacc(str: *const std::ffi::c_char) -> !;
}

pub fn prepare_panik() {
    panic::set_hook(Box::new(|info| unsafe {
        let msg = info.payload_as_str().unwrap_or("<non-string>");
        /*#[cfg(debug_assertions)]
        {
            if let Some(location) = info.location() {
                eprint!(
                    "At {}:{}:{}: ",
                    location.file(),
                    location.line(),
                    location.column()
                );
            }
        }*/
        eprintln!("{0}PANIK{0}: {1}", "<!>".red(), msg);
        panik_attacc(
            std::ffi::CString::new(msg as &str)
                .unwrap_unchecked()
                .as_ptr(),
        );
    }));
}
