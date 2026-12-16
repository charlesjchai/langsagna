use std::{cell::RefCell, panic};

use colored::Colorize;

// HAHAHAHAHAHAH
unsafe extern "C" {
    fn panik_attacc(str: *const std::ffi::c_char) -> !;
}
thread_local! {
    static ERR_MSG: RefCell<String> = const { RefCell::new(String::new()) };
}
fn set_err_msg(msg: &str) {
    ERR_MSG.with_borrow_mut(|s| {
        s.replace_range(.., msg);
    });
}

fn main() {
    panic::set_hook(Box::new(|_| {
        ERR_MSG.with_borrow(|msg| unsafe {
            eprintln!("{0}PANIK{0}: {1}", "<!>".red(), msg);
            panik_attacc(
                std::ffi::CString::new(msg as &str)
                    .unwrap_unchecked()
                    .as_ptr(),
            );
        });
    }));
    println!("HEY THERE");
    set_err_msg("WHAT THE HEK");
    panic!();
}
