# zPlayer Dev37 · Windows x64 内测

解压到新目录后运行 zPlayer.exe，首页右下角应显示 Dev37。本包未签名，仅供本地测试。沿用 %APPDATA%\zPlayer-Dev 的内测配置。正式版与内测版分开，各内测包共用配置，避免同时编辑同一播放列表。自动更新默认关闭，手动检查仍指向正式版。F2 改动的系统关联会影响正式版，试用时可直接拖入文件。

## 这次可以试什么

- Dev33　同时打开不同目录下的两份 zPlayer，再从同一目录打开第二个视频，检查文件是否交给对应窗口。文件选择器改为按需加载。
- Dev34　试试连续切换剧集和最小化后还原。播放前复用音轨和字幕信息，最小化时释放面板绘制缓存，保留列表位置。
- Dev35　多视频轨文件优先使用已选轨道的解码参数。定位时间较长时，再次快进和退出续播会优先使用尚在解码的目标。硬解回退时保留最后一次精确定位。按 I 可看实际解码方式。
- Dev36　把播放列表拉窄，悬停在当前序号上，再试试放大字体。提示会适应窗口宽度，首页动效遵循 Windows 动画设置。
- Dev37　打包时排除本地测试视频、日志和调试产物。核对安装包和免安装包的程序、解码库、使用说明、源代码和许可文件。

## 常用操作

F1 查看和更改键盘、鼠标操作。F4 可以关闭「退出时清空列表」。下次启动恢复到选中的项目，按空格开始播放。按 L 打开列表，Ctrl+Shift+S 导出。按住左右键快进快退，松开定位。S 保存截图，Shift+S 带字幕保存，Ctrl+C 复制。

## 构建与验证

使用 cargo build --locked --release --features dev-preview 构建内测版。普通构建沿用正式版配置。分别运行 cargo test --locked 和 cargo test --locked --features dev-preview。Windows 上运行真实播放测试时请将匹配的 libmpv-2.dll 放在测试程序旁。窗口交互脚本需要隔离的桌面。Wine 或软件解码结果无法证明实体显卡的性能。

## 参考与许可

界面的深色导航、蓝色选中标记、按颜色区分的指标和文档布局参考 [Argus](https://github.com/Ray-lea/Argus) 的 [GPUI 布局](https://github.com/Ray-lea/Argus/blob/v0.10.1/src-gpui/src/frontend/layout.rs) 和[主题实现](https://github.com/Ray-lea/Argus/blob/v0.10.1/src-gpui/src/frontend/theme.rs)。Rust 与 libmpv 集成及交互设计参考 [Lumiere](https://github.com/vgarleanu/lumiere) 和 [RVP](https://github.com/woffko/rvp)。zPlayer 的标志为原创设计。

首页文件夹、导航、工具栏和播放列表使用 [Microsoft Fluent System Icons](https://github.com/microsoft/fluentui-system-icons)（[MIT 许可](assets/Fluent-LICENSE.txt)）。图标已转换为矢量路径，无需安装图标字体。

zPlayer 源码按 [AGPL-3.0-only](LICENSE) 提供。第三方组件保留各自许可。Windows 包的 `licenses.zip` 内有构建信息和许可声明，`source.zip` 包含播放器源码。

- [Windows 后端构建](https://github.com/immuch360/libmpv-builds/releases/tag/libmpv-windows-20261113-2) 使用未修改的 [libmpv-2.dll 原始包](https://github.com/immuch360/libmpv-builds/releases/download/libmpv-windows-20261113-2/mpv-dev-x86_64-20261113-git-0b7ed67.7z)，对应 [源码包](https://github.com/immuch360/libmpv-builds/releases/download/libmpv-windows-20261113-2/libmpv-windows-20261113-2-sources.tar.xz)。两种架构的原始 7z 摘要见[打包脚本](tools/package.py)，打包前会核验 SHA-256 以及程序和 DLL 的架构。
- 播放截图取自 Windows x64 版在 Wine 下的运行画面，使用 NASA / Bill Anders 的 [Earthrise（地出）](https://commons.wikimedia.org/wiki/File:NASA-Apollo8-Dec24-Earthrise.jpg)，阿波罗 8 号任务 AS08-14-2383。原图裁为宽屏，字幕为演示用文案。
