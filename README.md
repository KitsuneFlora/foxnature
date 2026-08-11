# FoxNature

FoxNature 是一个模块化的本地智能运行时，提供对话、记忆、知识管理、工具调用、
平台适配和动态插件能力，并通过内置 Web 控制台管理运行状态与配置。

本仓库用于发布 FoxNature 应用及其运行时资产。直接使用
[Releases](https://github.com/KitsuneFlora/foxnature/releases) 中的完整应用包即可。

## 下载与运行

1. 从 Releases 下载适合当前系统的压缩包。
2. 将压缩包完整解压到一个普通目录，不要只复制可执行文件。
3. 保留包内的 `.foxnature-root`、`prompts/` 和 `webcontrol/`。
4. 运行 Windows 下的 `foxnature.exe` 或 Linux 下的 `foxnature`。

首次启动会按需创建配置、数据、日志和插件目录。不要手工创建静态 `config/` 模板；
配置文件由当前版本的程序默认值生成。

## 运行目录

```text
foxnature/
├── .foxnature-root
├── foxnature(.exe)
├── prompts/                  # 应用 Prompt 资产
├── webcontrol/               # Web 控制台静态资源
├── config/                   # 自动生成的配置
├── data/                     # 数据库与运行数据
├── logs/                     # 运行日志
└── plugins/
    └── <plugin-id>.foxplugin # 已安装插件的原始包
```

`.foxplugin` 使用扁平存储：安装时保留经过校验的原始插件包，不在 `plugins/` 中再次
解压。运行时会在受控的临时 shadow 目录中准备当前 boot 所需的动态库。

请通过 Web 控制台或正式插件管理接口执行安装、更新、启用、停用和卸载，不要在程序
运行期间直接修改 `plugins/`。

## 动态插件开发

插件开发只依赖公开的
[`foxcore-plugin-sdk`](https://github.com/KitsuneFlora/foxcore-plugin-sdk)。SDK 仓库提供：

- 稳定 ABI 与宿主 API 类型
- 插件开发接口和示例
- `.foxplugin` 打包 Action
- 各平台预编译的打包 CLI

插件仓库可以独立构建和发布，不需要访问 FoxNature 的闭源核心源码。

## 更新

FoxNature 当前处于 pre-release 阶段，每个里程碑都可能包含破坏性更新。升级时请完整
阅读对应 Release Notes，并在操作前备份 `config/` 与 `data/`。
