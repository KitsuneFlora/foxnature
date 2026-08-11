//! foxnature 桌面进程入口。
//!
//! 实际装配位于本 crate 的 library 与 [`foxcore::runtime`]；binary 只负责
//! 确认实例根标记、准备 `plugins/`、选择配置目录并映射进程退出码。

use std::fs;
use std::path::Path;
use std::process::ExitCode;

const ROOT_MARKER_NAME: &str = ".foxnature-root";
const ROOT_MARKER_CONTENT: &str = "foxnature-root-v1";
const PLUGINS_DIR: &str = "plugins";

#[tokio::main]
async fn main() -> ExitCode {
    if let Err(message) = prepare_desktop_instance() {
        eprintln!("{message}");
        return ExitCode::FAILURE;
    }

    match foxnature::run("config").await {
        Ok(()) => ExitCode::SUCCESS,
        Err(_) => ExitCode::FAILURE,
    }
}

fn prepare_desktop_instance() -> Result<(), String> {
    let marker = Path::new(ROOT_MARKER_NAME);
    reject_reparse(marker, ROOT_MARKER_NAME)?;
    let content = fs::read_to_string(marker).map_err(|error| {
        format!("当前目录不是 FoxNature 运行实例：缺少 {ROOT_MARKER_NAME}（{error}）")
    })?;
    if content.trim() != ROOT_MARKER_CONTENT {
        return Err(format!(
            "当前目录不是 FoxNature 运行实例：{ROOT_MARKER_NAME} 内容必须为 {ROOT_MARKER_CONTENT}"
        ));
    }

    let plugins = Path::new(PLUGINS_DIR);
    if !plugins.exists() {
        fs::create_dir_all(plugins)
            .map_err(|error| format!("创建 {PLUGINS_DIR}/ 失败：{error}"))?;
    }
    reject_reparse(plugins, PLUGINS_DIR)?;
    if !plugins.is_dir() {
        return Err(format!("{PLUGINS_DIR} 存在但不是目录"));
    }

    Ok(())
}

fn reject_reparse(path: &Path, label: &str) -> Result<(), String> {
    let metadata =
        fs::symlink_metadata(path).map_err(|error| format!("检查 {label} 失败：{error}"))?;
    if metadata.file_type().is_symlink() {
        return Err(format!("{label} 不允许是符号链接"));
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
        if metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
            return Err(format!("{label} 不允许是重解析点"));
        }
    }
    Ok(())
}
