//! FoxNature 主程序装配入口。
//!
//! 桌面 binary 从这里注册桌面静态插件。嵌入式宿主直接调用 FoxCore
//! `start_app`，按自己的产品边界显式装配静态插件。

use foxcore::plugin::StaticPluginManager;
use foxcore::runtime::{AppError, AppRuntimePaths, run_app};

/// 主程序版本号。
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// 启动完整主程序并等待操作系统关闭信号。
pub async fn run(config_dir: &str) -> Result<(), AppError> {
    load_dotenv()?;
    run_app(
        AppRuntimePaths::working_directory(config_dir),
        register_plugins,
    )
    .await
}

fn load_dotenv() -> Result<(), AppError> {
    match dotenvy::from_path(".env") {
        Ok(()) => Ok(()),
        Err(error) if error.not_found() => Ok(()),
        Err(error) => Err(std::io::Error::other(format!("加载 .env 失败：{error}")).into()),
    }
}

/// 静态注册所有启用的 plugin。每个 Cargo feature gate 一个 plugin。
fn register_plugins(
    plugins: &mut StaticPluginManager,
    config_provider: &dyn Fn(&str) -> String,
) -> Result<(), AppError> {
    #[cfg(feature = "conv-default")]
    plugins.register_plugin(foxcore_conv_default::plugin(), config_provider)?;

    #[cfg(feature = "http-api")]
    plugins.register_plugin(foxcore_http_api::plugin(), config_provider)?;

    Ok(())
}
