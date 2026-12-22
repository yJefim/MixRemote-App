fn main() {
    #[cfg(windows)]
    {
        let mut r = winresource::WindowsResource::new();
        r.set_icon("../../mixremote/marcas/tecnico/icon.ico");
        r.set("ProductName", "MixRemote Painel");
        r.set("FileDescription", "Painel administrativo do MixRemote");
        if let Err(e) = r.compile() {
            println!("cargo:warning=sem ícone: {e}");
        }
    }
}
