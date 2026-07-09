# ToReview

基于 Todoist + 艾宾浩斯遗忘曲线的桌面复习计划工具。

## 功能

- **复习计划管理** — 创建一个复习计划，自动按艾宾浩斯遗忘曲线（第 1、2、4、7、15、30 天）生成 6 次复习安排
- **Todoist 同步** — 每个复习计划在 Todoist 中创建一个父 Task，每个复习日期创建为带 Due Date 的 SubTask
- **优先级 & 标签** — 支持 Todoist 的 P1-P4 优先级和自定义标签，子任务自动继承同标签 + 降一级优先级
- **完成追踪** — 在应用内勾选完成复习，状态同步到 Todoist
- **统计面板** — 总体完成率环形图、各计划进度条、未来 7 天即将到期的复习数

## 技术栈

Tauri 2 + React 18 + TypeScript + Tailwind CSS + Recharts + Rust (rusqlite + reqwest) + Todoist REST API v2

## 快速开始

### 前置条件

- Node.js >= 18
- Rust toolchain ([rustup](https://rustup.rs))
- **Visual Studio 2022 Build Tools** (MSVC, C++ workload)
  - 或者安装 GNU toolchain: `rustup toolchain install stable-x86_64-pc-windows-gnu && rustup default stable-x86_64-pc-windows-gnu`
  - 如使用 GNU，另外安装 MinGW-w64 (WinLibs 或 MSYS2)
- Todoist 账号及 [API Token](https://todoist.com/app/settings/integrations/developer)

### 安装

```bash
npm install
```

### 开发启动

```bash
npm run dev
```

首次运行时，Tauri 会自动启动 Vite 开发服务器并打开应用窗口。

首次启动后，在设置页输入 Todoist API Token 验证即可使用。

### 构建

```bash
npm run build
```

产物在 `src-tauri/target/release/` 目录。

## 项目结构

```
src-tauri/         # Tauri Rust 后端
  src/
    main.rs        # 入口
    lib.rs         # Tauri Builder + 命令注册
    database.rs    # SQLite 数据层 (rusqlite)
    todoist.rs     # Todoist REST API 客户端 (reqwest)
    ebbinghaus.rs  # 艾宾浩斯引擎
    commands/      # Tauri 命令处理器
      settings.rs  # 设置相关
      plans.rs     # 计划 CRUD
      stats.rs     # 统计数据
src/               # React 前端
  pages/
    Settings.tsx   # 设置页（Token 验证、项目选择）
    PlanList.tsx   # 复习计划列表（创建/编辑/删除）
    PlanDetail.tsx # 复习计划详情（日期清单、完成勾选）
    Stats.tsx      # 统计面板（图表、进度）
  components/
    PlanForm.tsx   # 创建/编辑计划的模态表单
  App.tsx          # 应用外壳 + 路由
  types.ts         # 共享类型定义
```
