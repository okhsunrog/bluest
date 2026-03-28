# Android Support

Android BLE client support is based on [android-ble-rs](https://github.com/wuwbobo2021/android-ble-rs).
Some portions of the code (especially `L2capChannel`) were originally written by [Dirbaio](https://github.com/Dirbaio).

This uses [ndk_context](https://crates.io/crates/ndk-context), which is automatically
initialized by [android_activity](https://crates.io/crates/android_activity).

## Requirements

The `unstable` feature must be enabled:

```toml
bluest = { version = "0.6", features = ["unstable"] }
```

For L2CAP support, also enable `l2cap`:

```toml
bluest = { version = "0.6", features = ["unstable", "l2cap"] }
```

## Testing

Make sure the Android SDK, NDK, Rust target `aarch64-linux-android` and
[cargo-apk](https://crates.io/crates/cargo-apk) (or [cargo-apk2](https://crates.io/crates/cargo-apk2)) are installed.

Create a test project from the template below, build with `cargo apk build -r`,
install the APK on the device, enable permissions manually, then check logs with:

```sh
adb logcat bluest_android_test:D '*:S'
```

### `cargo-apk` template

`Cargo.toml`:

```toml
[package]
name = "bluest-android-test"
version = "0.1.0"
edition = "2024"
publish = false

[dependencies]
log = "0.4"
bluest = { path = "../bluest", features = ["unstable"] }
android_logger = "0.15.1"
ndk-context = "0.1.1"
android-activity = { version = "0.6", features = ["native-activity"] }
futures-lite = "2.6"
async-channel = "2.2.0"

[lib]
crate-type = ["cdylib"]

[package.metadata.android]
package = "com.example.bluest_android_test"
build_targets = ["aarch64-linux-android"]

[package.metadata.android.sdk]
min_sdk_version = 23
target_sdk_version = 33

[[package.metadata.android.uses_feature]]
name = "android.hardware.bluetooth_le"
required = true

[[package.metadata.android.uses_permission]]
name = "android.permission.BLUETOOTH_SCAN"
min_sdk_version = 31

[[package.metadata.android.uses_permission]]
name = "android.permission.BLUETOOTH_CONNECT"
min_sdk_version = 31

[[package.metadata.android.uses_permission]]
name = "android.permission.ACCESS_FINE_LOCATION"

[[package.metadata.android.uses_permission]]
name = "android.permission.BLUETOOTH"
max_sdk_version = 30

[[package.metadata.android.uses_permission]]
name = "android.permission.BLUETOOTH_ADMIN"
max_sdk_version = 30
```

`src/lib.rs`:

```rust
use android_activity::{AndroidApp, MainEvent, PollEvent};
use futures_lite::{FutureExt, StreamExt};
use log::info;

#[unsafe(no_mangle)]
fn android_main(app: AndroidApp) {
    android_logger::init_once(
        android_logger::Config::default()
            .with_max_level(log::LevelFilter::Info)
            .with_tag("bluest_android_test".as_bytes()),
    );

    // Calling `block_on` with bluetooth operations in `android_main` thread may block forever.
    let (tx, rx) = async_channel::unbounded();
    std::thread::spawn(move || {
        let res = futures_lite::future::block_on(async_main().or(async {
            let _ = rx.recv().await;
            info!("async thread received stop signal.");
            Ok(())
        }));
        if let Err(e) = res {
            info!("async thread error: {e}");
        }
    });

    let mut on_destroy = false;
    loop {
        app.poll_events(None, |event| match event {
            PollEvent::Main(MainEvent::Stop) => {
                info!("Main Stop Event.");
                let _ = tx.send(());
            }
            PollEvent::Main(MainEvent::Destroy) => {
                on_destroy = true;
            }
            _ => (),
        });
        if on_destroy {
            return;
        }
    }
}

async fn async_main() -> Result<(), Box<dyn std::error::Error>> {
    let adapter = bluest::Adapter::default().await?;
    adapter.wait_available().await?;
    info!("starting scan...");
    let mut scan = adapter.scan(&[]).await?;
    info!("scan started.");
    while let Some(discovered) = scan.next().await {
        info!(
            "{}{}: {:?}",
            discovered.device.name().as_deref().unwrap_or("(unknown)"),
            discovered.rssi.map(|x| format!(" ({x}dBm)")).unwrap_or_default(),
            discovered.adv_data.services
        );
    }
    Ok(())
}
```
