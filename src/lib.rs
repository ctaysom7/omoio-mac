#[path = "tied_linux.rs"]
pub mod tied;
pub mod spawn {
    pub fn command(program: &str) -> std::process::Command { std::process::Command::new(program) }
}
