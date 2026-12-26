fn main() {
    // Programmsymbol in die Windows-EXE einbetten
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/icon/bigtimefm.ico");
        res.set("ProductName", "BigTimeFM");
        res.set("FileDescription", "BigTimeFM Radio");
        res.compile().expect("Windows-Ressourcen");
    }
}
