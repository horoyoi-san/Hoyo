use anyhow::Result;

pub fn init_tracing() {
    #[cfg(target_os = "windows")]
    let _ = ansi_term::enable_ansi_support();

    env_logger::init_from_env(env_logger::Env::new().default_filter_or("info"));
}

#[tokio::main]
async fn main() -> Result<()> {
    init_tracing();

    std::thread::spawn(|| {
        for line in std::io::stdin()
            .lines()
            .map_while(std::result::Result::ok)
        {
            match line.trim() {
                "reset" => std::process::exit(42),
                "exit" => std::process::exit(0),
                "" => {}
                other => println!("ไม่รู้จักคำสั่ง '{other}' (ใช้ reset หรือ exit)"),
            }
        }
    });

    gameserver::start_gameserver().await
}