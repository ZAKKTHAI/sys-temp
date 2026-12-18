mod app;
mod display;
mod sensors;

fn main() -> anyhow::Result<()> {
    app::run()
}
