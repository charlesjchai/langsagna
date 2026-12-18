mod layer_1;
mod panik_attacc;

use crate::{layer_1::Layer1VM, panik_attacc::prepare_panik};

fn main() {
    prepare_panik();
    let mut l1_vm = Layer1VM::new(
        [
            
            // Exit
            false, true, false, false, false, false, false, false,
            false, false, false, false,
        ]
        .into_iter()
        .collect(),
    );
    loop {
        unsafe {
            if l1_vm.clock() {
                println!("{}", l1_vm.r0);
                break;
            }
        }
        std::thread::sleep(std::time::Duration::from_secs(1));
    }
}
