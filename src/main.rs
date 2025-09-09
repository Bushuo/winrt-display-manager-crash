use windows::{Devices::Display::Core::DisplayManager, Foundation::TypedEventHandler};

#[tokio::main]
async fn main() {
    let x = tokio::task::spawn_blocking(|| {
        let display_manager =
            DisplayManager::Create(windows::Devices::Display::Core::DisplayManagerOptions::None)
                .unwrap();
        let changed_handler = TypedEventHandler::new(|_, _| {
            println!("Display Manager Changed Event Fired");
            Ok(())
        });
        let enabled_handler = TypedEventHandler::new(|_, _| {
            println!("Display Manager Enabled Event Fired");
            Ok(())
        });
        let disabled_handler = TypedEventHandler::new(|_, _| {
            println!("Display Manager Disabled Event Fired");
            Ok(())
        });
        let paths_failed_handler = TypedEventHandler::new(|_, _| {
            println!("Display Manager PathsFailedOrInvalidated Event Fired");
            Ok(())
        });
        let _token1 = display_manager.Changed(&changed_handler).unwrap();
        let _token2 = display_manager.Enabled(&enabled_handler).unwrap();
        let _token3 = display_manager.Disabled(&disabled_handler).unwrap();
        let _token4 = display_manager
            .PathsFailedOrInvalidated(&paths_failed_handler)
            .unwrap();
        display_manager.Start().unwrap();
        loop {
            std::thread::sleep(std::time::Duration::from_secs(10));
        }
    });

    x.await.expect("Task panicked");
}
