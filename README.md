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

在 macOS（Apple Silicon）上，[Build 工作流](.github/workflows/build.yml) 会上传 `nerthus-macos-arm64.zip`，其中包含附带命令行构建器、应用图标和许可的 `Nerthus.app`。解压它并将应用移到 Applications。该应用为 ad-hoc 签名；未使用 Apple 开发者证书进行公证。

要在 macOS 上本地打包已有的发布构建：

```sh
brew install librsvg
packaging/package-macos.sh
```

脚本接受可选的二进制目录和输出目录，默认分别为 `target/release` 和 `target/packages`。它打包现有二进制文件而不重新构建。

macOS 包中的构建器为 `Nerthus.app/Contents/MacOS/nerthus-build`。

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

## 缺失的功能

Gaea 2.3.1.0 中的以下部分在 Nerthus 中缺失，或行为有所不同。

### 变量

- 颜色变量不会改变绑定到它们的属性。Gaea 会将 Color 变量应用到其绑定的 Color 属性（Constant、ColorThreshold、Tint、WaterColor 以及 LightX 的太阳色和环境色）。Nerthus 将颜色保存为普通的 `R`、`G`、`B` 对象，构建时不会读取，因此绑定的属性会保留自身的颜色。
- 在 Nerthus 中创建的 Range 变量（通过绑定范围或在 Vars 面板中创建）会以 Gaea 中不存在的类型名保存，因此 Gaea 拒绝打开包含它的工程。
- 以文本形式给出的变量值在 Range 和 Color 变量上使用不同的格式。Gaea 将 Range 读写为 `0.200 x 0.700`，将 Color 读写为 `#RRGGBB` 或 `0.7000 0.2000 0.1000`；Nerthus 使用 `0.2, 0.7` 和 `0.7,0.2,0.1`。因此，为 Gaea 编写的构建命令行、`-v`、`--va` 和 `--vars` 值以及批处理文件在此处不会设置这些变量（Range 中的逗号还会拆开 `--va` 列表）。Gaea 还会记录无法应用的变量（“Variable [X] could not be applied to N's [P] property as the data [V] was not valid.”）；Nerthus 则默不作声地跳过。

### 数学节点

- 表达式不能使用 ExprTk 的局部向量（`var v[3] := {1, 2, 3}`、`sum(v)`、`v[]`、向量算术）、字符串、`return` 或 `assert`。Gaea 能构建它们；Nerthus 会让节点报错失败。
- 一个括号后紧跟另一个括号（`(x)(y)`、`(a)[b]`）不会被相乘：Nerthus 会丢弃第一个因子且不报错。
- 未连接的 `a`、`b` 或 `c` 在 Gaea 中会为整幅图像保留表达式最后一次赋给它的值（按扫描顺序累计）；Nerthus 每一行都会重新开始。
- 作为值使用时，`swap(x, y)` 和 `x <=> y` 在 Gaea 中给出第一个变量的旧值，在 Nerthus 中给出第二个的。
- Gaea 对嵌套超过 400 层的表达式会失败，并给出 ExprTk 的词法错误名称（`Invalid numeric token: 1.2`）；Nerthus 没有深度限制，只有一条通用消息。

### 构建与命令行

- 无法创建构建文件夹时，Gaea 会回退到默认的 Builds 文件夹（“The build path could not be created. … Reverting to default path in BUILDS folder.”）；Nerthus 会拒绝构建。
- `--output` 使用目标模板（`[Filename]`、`[+++]`）时，Gaea 还会在构建前创建一个以模板字面名称命名的文件夹。
- `--resolution` 在 Gaea 中接受 512、1024、2048、4096、8192 或 16384，并忽略其他数字，因此会按工程自身的分辨率构建；Nerthus 则按给定的任何数字构建。
- 在编辑器中开始构建（Project › Build and Export、其快捷键，或 Build Settings 中的 Build 按钮）在 Gaea 中会删除孤立节点。接受“Build and Export?”并保存工程后，所有完全没有连接、不是 Export 节点且未标记导出的节点都会从打开的工程中移除；刚保存的文件仍会保留它。Nerthus 会保留它们。
- `--vars` JSON 文件中的数字按 Gaea 打印它们的方式读取（`5.0` 即 `5`，`1e5` 即 `100000`）；Nerthus 保留 `5.0`，因此以这种方式设置的 Int 或 Choice 变量会被忽略。
- 大多数模拟在构建时不显示进度。Gaea 会为 Erosion、Wizard、Snow、Shrubs、Anastomosis、FlowMapClassic、Craggy、Uplift、Sandstone、MountainSide、Distress、Recurve、Stratify 和 Debris 填充页脚进度条和状态文本（“Rendering pass 1 / 3”等）；Nerthus 只为 ErosionPro、EasyErosion、Wizard2、Sediments 和 Snowfield 这样做。
- Stones 和 Scree 的 Stones 输出是在石面被钳制到 0–1 之前算出的；Gaea 会先钳制，因此当石头将地形推出 0 或 1 的范围时，遮罩会不同。

### 节点与属性

- 新节点不会获得 Gaea 赋予它们的端口标签：MathX 的输入读作 a、b 和 c，RGBMerge 的读作 R、G 和 B，TextureBaker 和 MeshWarp 的第一个输入为 Mesher，Construction 的为 In Base，Gabor 的为 Modulation Direction，RGBSplit 的为 Out Gray。Nerthus 仅在加载的文件已有此类标签时才显示。
- 用于把连接放到节点上的菜单以及 Insert chokepoint 菜单按端口的原始名称（`AreaMask`）列出端口；Gaea 写作 `Area Mask`，并按节点自身的顺序排列。
- Reset（Reset Node、Ctrl+R、Reset to Defaults）在 Gaea 中还会移除节点的修改器，并且不触碰被旁路和已烘焙的节点；Nerthus 只重置参数。对 Macro 节点执行 Reset Node 在 Gaea 中会把其变量恢复为默认值；Nerthus 会用占位变量替换它们。
- 由已构建的 Mesher 供给的 TextureBaker 或 MeshWarp 在其面板显示时会将自己标记为导出，因此其文件会以默认高度场格式写出；Nerthus 需要 Mark for Export。
- 属性面板中 Macro 节点的变量没有颜色编辑器，没有分组或分隔行，也不按变量的顺序排序。安装的宏发生变化时，Macro 节点也从不更新其端口和变量。
- Accumulator 和 WaterColor 上的 Restrict to Group 在 Nerthus 中不起作用。Gaea 的编辑器会告诉每个节点它属于哪个组，随后的累加只统计该组的节点；Nerthus 从不把组传给构建。Gaea 的命令行构建也不会。
- Switch 的 Discard Alt in Final Build 被忽略。在 Gaea 的命令行构建中，它会断开 Alternate 输入，随后 Switch 会以“Required port [In] not connected.”失败；Nerthus 照常构建。
- Bomber 在构建出颜色映射后会隐藏 Height、Variable Height 和 Proportional；Nerthus 仍会显示它们。
- Combine 的 Swap Inputs（输入多于两个时）和 File 的 Purge Cache（开启 Never Cache 时）在 Gaea 中保持可见；Nerthus 会隐藏它们。
- 新建的 EasyErosion 节点在 Gaea 中种子为 0，而新建的 FractalTerraces 节点有两个不同的种子；Nerthus 为两者抽取同一个随机种子。
- SatelliteMap 的 Randomize 会从节点自身的库中选择调色板。Nerthus 会抽取一个小于 Rock 库大小（594）的数字并将其钳制到库的范围，因此 Blue 和 Color 大多落在它们的最后一个调色板上。
- 可以增加端口的节点（Layers、Combine、Bomber、Construction、Mixer）在 Gaea 中会按名称对额外的输入和输出行排序（`Layer1…Layer3` 排在 `Mask1…Mask3` 上方；`Input2` 在 `Input10` 之前）；Nerthus 保持端口添加时的顺序。
- 选项栏按写入时的原样显示描述，因此 PointCloud 的 Format 栏读作 `PLY (.ply)`、`PLY Binary (.ply)`、`XYZ (.xyz)` 和 `Unreal CSV (.csv)`；Nerthus 会将它们改为首字母大写（`PLY (.Ply)`）。悬停在 Export Format 或 Halftone Pattern 网格的单元格上时，Gaea 显示描述（`Pure Raw (.graw)`、`Floyd Steinberg`），Nerthus 显示原始成员名（`GaeaRaw`、`FloydSteinberg`）。
- MathX、FlowMap 和 FlowMapClassic 的第一组在 Gaea 中以类名作为标题（MathX、FlowMap、FlowMapClassic）；Nerthus 以节点名作为标题（Math、Flow、FlowClassic）。
- 每属性菜单在 Gaea 中遵循规则：Expression… 仅用于浮点属性，Bind to 不用于渐变列表，两者都不用于无法绑定的行。每一行都有菜单，包括 Reset。Nerthus 为每个属性都提供 Expression…，而曲线、调色板列表和渐变行没有菜单。

### 图表、菜单和对话框

- Gaea 中的 Render Intent 覆盖菜单会为颜色节点（SatelliteMap、CLUTer、HSL 等）将 Heightfield 和 Mask 置灰，并且为被固定为底图的节点选择任何意图都会取消固定。Nerthus 为每个节点提供所有选项并保持固定。
- 将连接拖到空白处会列出最常接在该端口之后的节点类型，频率最高的在前。Nerthus 会按每种节点类型被添加的总频率重新排序该列表。
- Options › Experimental › Custom Locations 不起作用。Gaea 会将这些文件夹（以及 Projects 文件夹）添加到 Open、Save、Import Image、Install Macro 和 Export Macro 对话框，以 Projects 文件夹作为起始位置并启用 Show only these locations，且拒绝保留不存在的路径。
- 新建的空注释在 Gaea 中显示“This is a Note, can be used to describe details”；在 Nerthus 中为空白。
- Options › Build › Remove Primary port name in Build output 在 Nerthus 中不起作用。在 Gaea 中它决定新工程 Build Settings 中同一复选框初始是否勾选；Nerthus 的新工程初始为未勾选。
- Gaea 会将选择无法使用的 Node Commands 和 Node 菜单项置灰：除非恰好选中一个节点，否则 Select upstream/downstream 和 Convert port to portals 不可用；少于两个节点时 Combine nodes 不可用；未选中任何内容时 Group / Ungroup 和 Move to Tab 不可用；没有选择时 Zoom › Selection 和 Presets 不可用；选中多个时 Lock Preview 和 Locked 2D Viewport 不可用；锁定组的颜色和图标也不可用。Nerthus 保持它们可用（未选中任何内容时 Group / Ungroup 会创建空组）。
- Select All（Ctrl+A）在 Gaea 中会选择每个图表标签页的所有节点、组、注释和连接，删除跨标签页的选择时会询问“Selected elements contains elements from other graphs. Do you want to continue deleting selected items?”；Nerthus 只选择当前标签页的节点。
- 将连接放到节点中部在 Gaea 中会显示该节点的端口菜单：连接到达一侧的端口（包括主端口）、在可接收遮罩的节点上显示 Add as Mask，在可扩展的节点上显示 Add new port；节点的外侧五分之一只会丢弃连接。Nerthus 仅在连接落在紧凑节点折叠端口上时显示该菜单，且不含主端口。放在节点其他任何位置都会打开节点搜索，因此普通节点无法通过在其上放置连接来获得遮罩或额外端口，而 Gaea 自己的文档描述了这一点。
- 在 Gaea 中右键单击空白图表会清除选择并打开节点搜索，且只有中键平移。Nerthus 则打开节点类别菜单、Add Note 和 Zoom to Extents，右键拖动也会平移。
- 在 Gaea 中连接两个节点会选中连线终点的节点，因此属性面板和预览会切换到它；Nerthus 保持选择不变。
- 在 Gaea 中按住已连接的输入并拖动会从该输入开始一条新连接，现有连线会保留到被新线替换。Nerthus 会立即拔掉连线并携带其源端，因此手滑会移除连接，在空白图表上松开时会提供从旧源馈入的节点。
- 在 Gaea 中普通单击多个已选节点、组或注释中的一个会保留整个选择，因此 Delete、Bypass 和 Group 仍作用于全部；Nerthus 会将选择缩减为被点击的元素。
- Bypass（B、Node 菜单）在 Gaea 中对烘焙节点不起作用；在 Nerthus 中会用旁路替换烘焙。
- Gaea 可一次选择多个注释（框选、Ctrl 或 Shift 单击），移动、删除、分组和 Move to Tab 会作用于所有这些注释；Nerthus 一次只选择一个注释。
- 在 Gaea 中拖动组或注释会移动整个选择，Snap to Grid 和 Snap to Items 也会作用于它。在 Nerthus 中，组（连同其自己的节点和注释）或注释会单独移动，且从不吸附。
- 缩放不同。Reset Zoom（Ctrl+1）在 Gaea 中将缩放设为 100% 并将视图移到节点的左上角；Nerthus 以视图中心为基准缩放到 100%。Gaea 在缩放低于 50% 时绘制简化形式的节点（Nerthus 为低于 40%），每个滚轮刻度将缩放乘以 1.26（Nerthus 的步长更小），且没有上限；Nerthus 在 200% 停止，并将 Gaea 以更大缩放保存的标签页以 200% 打开。
- 端口连接后圆点会以全强度绘制，未连接时变暗。Gaea 对输出也这样处理；Nerthus 会将所有输出变暗（无论是否接线），因此吸附轮廓（已连接端口为红色，空闲端口为蓝色）在输出上始终为蓝色。当隐藏端口已接线时，紧凑或小节点的“所有端口”圆点在 Nerthus 中不会亮起，而在 Gaea 中会。
- 在 Gaea 中，用作底图的节点会在其图标堆栈中携带一个小的品红色图标；Nerthus 在图表上不作任何标记。
- 在 Gaea 中选择 Bake › Cache to Disk › Delete Cache 时按住 Shift 会将每个节点的映射写出到磁盘缓存并在内存中释放它们，而不是删除缓存；Nerthus 没有这种手势。不按 Shift 时，Gaea 的 Delete Cache 还会将工程标记为已修改；Nerthus 不会。
- 保存时在 Gaea 中会警告未绑定变量：每次保存（Ctrl+S、Save As、Save Incremental、Export Macro、Build and Export、烘焙）都会先显示“Orphan Variables Detected”以及没有绑定的变量，除非 Options 框关闭。Nerthus 只在批量删除后显示它。
- 单击标题栏中的 GAEA 在 Gaea 中会打开 About；Nerthus 的品牌是纯文本。
- Gaea 会在图表上方显示一条会自动消失的彩色警报栏来呈现这些结果：Repair File 的结果，Delete Cache、Clear Cache 和 Clean Memory 的结果，以及 Bake Selected 的“Please wait…”、“Success!”和“Error!”（以及加载失败的烘焙缓存）。Nerthus 只将它们放入状态栏，下一条消息会替换它们。
- 状态栏在 Gaea 中显示 Idle、Working 或 Suspended；Nerthus 显示 Idle、Building、Engine suspended 或 Cancelling。
- 小的差异：未保存的工程在 Gaea 中为 `Untitled`，在 Nerthus 中为 `Untitled.terrain`；最近文件图标按其在列表中的位置编号，因此删除文件会留下空缺；保存后以及引擎恢复时文件框会闪绿；对未保存工程执行 Export Macro 会先询问保存位置，而烘焙会保存并继续；浮动视口窗口在编辑器激活时保持在编辑器上方；从 Graph 菜单添加的注释落在视图左上角附近，并会移到已有内容的右侧，而 Nerthus 将它放在视图中间。
- 构建运行时 Mutate（Node 菜单和 Mutate all nodes）会被拒绝（“Did not mutate. An existing build is in progress.”）；Nerthus 会重新设置节点种子并重新开始构建。
- 删除唯一的图表标签页时 Gaea 显示“You must have at least one graph tab in your project. You cannot delete this tab until you create another one.”；Nerthus 会将该项置灰。
- Build Settings › Copy Command Line 在 Gaea 中会打开 Build Command Line 窗口（命令、Copy to Clipboard、Close），而不是立即复制。Terrain 标签页的读数以等宽字体显示 `Real scale 2.441m/px` 和 `Height-Scale Ratio: 00.50`；Nerthus 的措辞和格式不同。
- Undo 菜单对若干编辑的措辞不同：“New Note added”、“{name} moved”、“Group renamed: {old} renamed to {new}.”、“Graph tab ({name}) renamed”、“Graph color changed.”、“Property {name} bound to new variable”、“Variable for property {name} unbound”，以及从工具箱或搜索添加节点时的“Node added: {name}”。

### 视口

- Options › Viewport 不会预览背景颜色。Gaea 在选取颜色时更改 3D 视图的背景，并在取消 Options 时恢复；Nerthus 在接受 Options 时更改。Gaea 还以线性值保存颜色，而 Nerthus 保存 sRGB，因此同一个 options 文件在两者中显示不同的背景。
- 录制转台动画时反馈更少且帧不同。Gaea 会为每一帧在状态栏显示“Frame captured: <file>”，并在录制结束前显示忙碌光标；除非勾选 Hide Grid and Compass，其帧包含罗盘；Nerthus 的帧从不包含罗盘。
- Reset Sky 在 Nerthus 中还会将 Mask Gradient 设为 Red。Gaea 仅重置太阳、空气、雾霭、臭氧、雾、环境、地面、阴影、天空盒和曝光设置，因此遮罩预览会保留在 Options 或面板中选择的渐变。
- 开启 Show Skybox 时，Gaea 会从自己的 256 级渐变图片中按太阳高度索引取雾色（地平线为橙色，高空中为蓝色）。Nerthus 从其自身的天空计算颜色，因此地形上方的雾霭更淡。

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
