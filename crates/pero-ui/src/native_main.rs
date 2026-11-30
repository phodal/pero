fn main() -> anyhow::Result<()> {
    #[cfg(all(target_os = "macos", feature = "native-shell"))]
    nsh_platform_gpui::set_ui_sets(vec![nsh_base::registry_of([
        nsh_base::parts::core as nsh_base::parts::Part,
        nsh_base::parts::menu,
    ])]);
    pero_ui::native::run()
}
