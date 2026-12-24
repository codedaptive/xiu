pub fn report(message: &str) {
    eprintln!("{message}");
    if !std::thread::panicking() {
        panic!("{message}");
    }
}
