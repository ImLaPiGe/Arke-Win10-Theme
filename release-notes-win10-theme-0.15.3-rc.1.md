# Arke-Win10-Theme 0.15.0-win10.3-rc.1 预发布说明

这是 `v0.15.0-win10.2` 之后的测试版（预发布，不是稳定版）。主要带来 **JPEG XR 预览支持**，并完成内部的主题与默认值整理，为后续同步上游打基础。

> English version: [release-notes-win10-theme-0.15.3-rc.1.en.md](release-notes-win10-theme-0.15.3-rc.1.en.md)

> ⚠️ 预发布版本：如无特别原因，普通用户请继续使用稳定版 `v0.15.0-win10.2`；欢迎喜欢尝鲜的朋友帮忙测试并反馈问题。

## 新增：JPEG XR（`.jxr` / `.wdp`）预览与缩略图

- `.jxr` 和旧的 `.wdp` 扩展名现在被识别为图片：**缩略图、预览栏大图、放大查看**都交给 Windows 自带的 JPEG XR 解码器（`WMPhoto Decoder`）生成，与 HEIC / AVIF 的处理方式一致。
- 没有扩展名的文件也能通过 JPEG XR 的文件头特征（`II BC 01` / `MM 01 BC`）识别。
- `.jxl`（JPEG XL）此前已经支持，无需额外操作（需要系统安装 JPEG XL 解码器扩展；本机已装 `jxl-winthumb` 的电脑可直接预览）。
- 已生成 `.jxr`、`.wdp`、`.jxl` 测试图片并在本机验证了代码路径；如你手头有 JPEG XR 文件，欢迎实测反馈。

## 内部整理（面向后续更快接轨上游）

- **主题 token 收敛**：把原先散在业务文件里的 115 处 `win10_*` 调用降到 29 处，改为在 `crates/ui/src/theme.rs` 里让基础 token 直接返回 Win10 值（方角、蓝色选中、平面灰线、Explorer 文字灰阶）。以后上游重构这些文件时冲突会明显减少。
- **默认值集中**：新增 `crates/app/src/fork_defaults.rs`，统一管理 Windows 蓝、紧凑密度、系统图标、列表式收藏夹、回收站行等 Fork 默认值，下次同步上游只需核对这一个文件。
- 外观影响：由于基础 token 是全局的，**设置页、菜单和对话框也统一为方角、Win10 线条与文字灰阶**，比 win10.2 更平、更一致。

## 下载与升级

- 在 Release 附件下载 `Arke-Win10-Theme.exe`（约 62 MB），双击即可运行。
- 配置目录仍为 `%APPDATA%\Arke`；本次默认值没有变化，已有配置可继续使用。

## 许可证与致谢

- 上游项目：[Koimsurai/Arke](https://github.com/Koimsurai/Arke)，作者 Koimsurai。
- 本项目是其衍生作品，沿用 **AGPL-3.0-only**；源码位于本仓库 `win10-explorer-theme` 分支。
- 非官方发布，与原作者无关；问题请在本 Fork 提 Issue。
