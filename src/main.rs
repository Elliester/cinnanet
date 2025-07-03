use std::process::ExitCode;

mod app;

#[tokio::main]
async fn main() -> ExitCode{
    let result = app::start().await;
    match result {
        Ok(..) => ExitCode::SUCCESS,
        Err(err) => {
            log::error!("{err:?}");
            ExitCode::FAILURE
        }
    }
}