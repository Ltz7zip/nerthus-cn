<div align="center" id = "top">
  <img alt="logo" height="200px" src="https://raw.githubusercontent.com/danemadsen/nerthus/refs/heads/main/crates/nerthus-app/assets/nerthus.svg">
</div>

# Nerthus

**简体中文** | [English](README.en.md)

Nerthus 是用 Rust 编写的 Gaea 2.3.1.0 净室重实现——一个基于节点的地形生成器。它可以打开并保存 Gaea 2 的 `.terrain` 工程，其保存的工程也能在 Gaea 中打开。它的目标是构建出与 Gaea 相同的高度场、遮罩和颜色映射。

Nerthus 是一个独立项目，与 Gaea 的开发者没有关联，也未获得其认可。

![Nerthus 编辑器](media/editor.png)

## 功能一览

地形以节点图的形式构建。构建时，视口以 3D 显示选中的节点，旁边的属性面板用于更改该节点的设置。大多数地形的制作都遵循相同的几个步骤：先从一个形状开始，再用模拟将其风化侵蚀，然后添加表面细节，最后上色。

![Volcanic Isle 示例的逐步构建：先是 Volcano，然后是 Lichtenberg 和 ErosionPro，再是 Sea，最后上色](media/workflow.gif)

### 创建

基本体和地形节点生成最初的形状：山峰、山脉、山脊、峡谷、火山、岛屿、沙丘、陨石坑和噪声。

![Volcano、MountainRange、DuneSea 和 CraterField](media/create.jpg)

### 模拟

侵蚀、河流、湖泊、海洋、热侵蚀、积雪和冰川对形状进行加工。

![ErosionPro、Lichtenberg、Snow 和 Glacier](media/simulate.jpg)

### 表面

表面节点添加岩石质感：岩层、阶地、砂岩、碎裂岩石和岩石露头。

![Stratify、Sandstone、Shatter 和 Outcrops](media/surface.jpg)

### 上色

颜色节点利用调色板、渐变以及其他节点生成的遮罩为地形着色。

![Badlands 示例的高度场，以及经 CLUTer 上色后的效果](media/colorize.jpg)

### 导出

构建并导出会将标记为导出的节点写为高度场、遮罩和颜色映射（EXR、PNG、TIFF、JPEG 或 RAW），每张图可输出为单张图像，也可输出为分块瓦片。

![Erosion Data Maps 示例生成的高度、流向、磨损、沉积和颜色映射](media/maps.jpg)

![构建设置中列出标记为导出的节点](media/build-settings.png)

### 示例

文件 › 打开示例… 可打开 Nerthus 自带的 16 个示例工程之一。

![Fractal Terraces 示例在视口中旋转展示](media/turntable.gif)

![示例工程](media/examples.jpg)

## 构建

Nerthus 需要 Rust 1.99 或更新版本。它是在 macOS 上开发的；Windows 和 Linux 构建尚未测试。

```sh
cargo build --release
```

## 运行

编辑器：

```sh
cargo run --release --bin nerthus -- path/to/project.terrain
```

`nerthus --help`（或 `-?`）会列出编辑器的选项，例如 `--no-start` 跳过启动对话框，`--safe-mode` 使用默认偏好设置和选项启动，以及 `--proxy <url>` 设置用于检查更新的代理。

命令行构建：

```sh
cargo run --release --bin nerthus-build -- build path/to/project.terrain
```

除非工程的构建设置另有指定，构建结果会写入 `Documents/Nerthus/Builds/<工程名>/` 下新的编号文件夹。每次运行都会在 Nerthus 用户文件夹（`~/.nerthus`，Windows 上为 `%LOCALAPPDATA%\Nerthus`）的 `Logs` 目录写入日志；`--verbose` 会附加调试消息，`--safemode` 使用默认偏好设置而非已保存的设置进行构建。运行 `nerthus-build --help` 查看其他命令和选项。

如需连续进行多次构建，`nerthus-build host` 会在多次构建之间保持一个构建宿主常驻：第一次运行会启动它，之后的运行把工程和选项交给它并打印其输出，`nerthus-build host --exit` 会关闭它。

## Web 版本

编辑器也可以通过 WebGL 2 在浏览器中运行。Web 工作流会为每个拉取请求构建它，并通过 GitHub Pages 发布 main 分支的版本：<https://nerthus.app>。

要自行构建，请添加 WebAssembly 目标以及 `Cargo.lock` 中对应版本的 `wasm-bindgen` 命令，然后运行构建脚本，站点会输出到 `target/web`：

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version <Cargo.lock 中的版本> --locked
crates/nerthus-app/web/build.sh
python3 -m http.server --directory target/web
```

网页没有文件、线程或其他程序可用，因此 Web 版本与桌面版有所不同：

- 节点完全在 CPU 上、在页面的单一线程中构建，帧与帧之间一次只构建一个节点，因此构建耗时更长。
- 工程仅为自带示例以及通过“打开”选择的文件；保存工程会下载它。设置、最近文件和自动保存不会在多次访问之间保留。
- 构建并导出、烘焙与磁盘缓存、截图与转台动画、导入文件、安装和导出宏、加载与保存相机、从磁盘读取的 File 节点、诊断、更新检查以及 MCP 服务器均不提供。

## MCP 服务器

编辑器可以运行一个 [MCP](https://modelcontextprotocol.io) 服务器，让 Claude Code 等 AI 助手在打开的项目上工作：添加并连接节点、设置参数、构建节点并查看结果，以及运行构建并导出。它们的编辑会随操作实时显示在编辑器中，并且可以撤销。

![通过 MCP 构建的节点图：添加了 Mountain、ErosionPro 和 SatelliteMap，更改了 Mountain 的种子并移动了相机](media/mcp.gif)

通过 工具 › MCP 服务器 开启（之后启动会保持开启），或以 `--mcp` 启动编辑器。它监听 `http://127.0.0.1:47110/mcp`；`--mcp-port <port>` 可指定其他端口。连接 Claude Code：

```sh
claude mcp add --transport http nerthus http://127.0.0.1:47110/mcp
```

服务器只接受来自本机的连接，且没有其他身份验证，因此在开启期间，本机上运行的任何程序都可以使用它。

其工具：

- **项目**：`get_project`、`open_project`、`new_project`、`save_project`、`set_project_settings`、`list_variables`、`set_variable`。
- **节点类型**：`search_node_types`、`describe_node_type`（附带示例工程如何使用各类型，以及 `calibrate_nodes` 实测它会构建出什么）、`describe_modifier`、`suggest_nodes`。类型也可以按 `.terrain` 文件中的命名来指定（`Erosion2` 即 ErosionPro，`SatMap` 即 SatelliteMap）。
- **构建图**：`create_graph`（将整个节点图——包括节点、修改器、导出标记和连接——作为一次可撤销的编辑）、`list_examples`、`open_example`、`add_node`、`set_parameters`、`update_node`、`connect_nodes`、`disconnect_input`、`delete_nodes`、`set_modifier`、`undo`、`redo`。
- **检查图**：`list_nodes`、`get_node`、`select_node`、`validate_graph`（针对已打开的工程、文件或提议的图；它会修复可安全修复的问题，并以小尺寸构建来确认）、`analyze_graph`、`optimize_parameters`。
- **构建与查看**：`build_node`、`get_node_image`、`capture_view`、`set_camera`、`export_node_map`、`mark_for_export`、`build_and_export`、`run_project`（可运行任何已保存的工程，支持命令行的选项：分辨率、构建文件夹、配置、区域、变异种子、变量、单个节点）、`build_history`、`analyze_build`、`analyze_terrain`（以米为单位的地势起伏、平缓地面、边缘与中部的对比、剖面）、`calibrate_nodes`。
- **工程文件**：`get_project_file`、`list_projects`、`repair_project_file`、`patch_project_file`，可在不于编辑器中打开的情况下修改 `.terrain` 文件。


## 有意保留的差异

以下 Gaea 功能被有意排除在 Nerthus 之外，或以不同方式实现：

- 许可授权。
- Houdini、Unity 和 Unreal 桥接：HoudiniOut、Unity 和 Unreal 节点，File 和 Export 节点的“为桥接准备”按钮，创建连接节点 › 面向插件，以及 工具 › 安装插件。
- Gaea 以禁用或未完成状态发布的功能，例如网络构建（Network Build）。
- 完全按照 Windows 的方式绘制 Windows 图元文件（`.emf`）。Nerthus 自行绘制它们，因此边缘和文本会略有差异，未安装的字体会用相似字体替代。
- 在 Windows 上，编辑器每次启动都会在旁边打开一个控制台窗口。Gaea 只在以 `-Console` 启动时才会打开。
- 读取 EPS、PostScript 和 PDF 文件。Gaea 将它们交给 Ghostscript——一个单独安装的程序——用它自带的字体绘制。
- 移植版本支持的八个厂商之外的相机原始文件。Nerthus 的相机原始格式支持涵盖 Canon、Nikon、Sony、Fujifilm、Olympus、Panasonic、Pentax 和 Samsung；Gaea 还能打开 LibRaw 支持的其他所有厂商（Leica、Sigma、Kodak、Minolta、GoPro、DJI 等）。在这八个家族内部，有三项 Gaea 能读取的内容被特意排除：传感器数据为 YCC 的 Sony R1；Nikon 的 Coolscan 胶片扫描仪；以及 Panasonic 的 encoding-8 RW2 流。任何厂商的 DNG 文件均不受影响。
- Gaea 的支持服务：Watson 的支持工单表单，以及为换取 Log Receipt 代码而向 QuadSpinner 上传崩溃日志。
- Gaea 的界面字体。Nerthus 使用 Roboto 和 Roboto Mono，因此文字间距略有不同，等宽文本约宽五分之一。
- 属于 Gaea 自有或授权艺术作品的图标，约 100 个（45 个节点图标、13 个家族和工具箱图标，以及界面图标）。Nerthus 改用 Tabler 图标。
- Gaea 的叠加图像和示例工程。Nerthus 自行绘制叠加图案，并附带 16 个示例：12 个为 Nerthus 制作，4 个以 MIT 许可贡献。
- Gaea 的颜色库。Nerthus 的调色板是自有的，取自 Sentinel-2 卫星影像，以便在与 Gaea 相同编号的调色板下呈现相似外观，因此 SatelliteMap、SuperColor、经由 SatelliteMap 的 Cartography 以及 Weathering 构建出的颜色会与 Gaea 有所不同，TextureBase 配合 New accentuation 会构建出略有不同的遮罩（Weathering 和 TextureBase 读取 Rock 调色板 117）。Gaea 保存的工程会保留其调色板编号。

## 许可证

MIT（见 [LICENSE](LICENSE)）。`crates/nerthus-app/assets/fonts` 中的 Roboto 和 Roboto Mono 字体采用 Apache License 2.0，许可文本位于其旁边。`crates/nerthus-nodes/data/color` 中的调色板包含 2023–2024 年修改过的哥白尼哨兵（Copernicus Sentinel）数据；旁边的 [README](crates/nerthus-nodes/data/color/README.md) 说明了每个调色板的来源。

`crates/nerthus-app/assets/docs`（帮助 › 用户指南）中的文档改编自 Gaea 2 的文档，后者以 MIT 许可发布；其许可文本位于 `crates/nerthus-app/assets/docs/LICENSE.txt`。

`crates/nerthus-app/assets/examples` 中的四个示例工程（Distance Ridges、Fractal Terraces、Kyrgyzstan Valley 和 Vosges Geology）是在 MIT 许可下贡献给 Nerthus 的。
