# ToReview

基于 Todoist  + 艾宾浩斯遗忘曲线的桌面复习计划工具。

## 功能

- **复习计划管理** — 创建一个复习计划，自动按艾宾浩斯遗忘曲线（第 1、2、4、7、15、30 天）生成 6 次复习安排
- **Todoist 同步** — 每个复习计划在 Todoist 中创建一个父 Task，每个复习日期创建为带 Due Date 的 SubTask
- **优先级 & 标签** — 支持 Todoist 的 P1-P4 优先级和自定义标签，子任务自动继承同标签 + 降一级优先级
- **完成追踪** — 在应用内勾选完成复习，状态同步到 Todoist
- **统计面板** — 总体完成率环形图、各计划进度条、未来 7 天即将到期的复习数

## 技术栈

Electron 33 + React 18 + TypeScript + Tailwind CSS + sql.js + Recharts + Todoist REST API v2

## 快速开始

### 前置条件

- Node.js >= 18
- Todoist 账号及 [API Token](https://todoist.com/app/settings/integrations/developer)

### 安装

```bash
npm install
```

### 启动

```bash
npm run dev
```

或双击 `start.bat` 一键启动。

首次启动后，在设置页输入 Todoist API Token 验证即可使用。

## 项目结构

```
src/
  main/           # Electron 主进程
    index.ts      # 窗口创建入口
    database.ts   # SQLite 数据层 (sql.js)
    todoist.ts    # Todoist REST API 客户端
    ebbinghaus.ts # 艾宾浩斯引擎
    ipc.ts        # IPC 通信桥接
  preload/
    index.ts      # contextBridge 预加载
  renderer/
    src/
      pages/
        Settings.tsx   # 设置页（Token 验证、项目选择）
        PlanList.tsx   # 复习计划列表（创建/编辑/删除）
        PlanDetail.tsx # 复习计划详情（日期清单、完成勾选）
        Stats.tsx      # 统计面板（图表、进度）
      components/
        PlanForm.tsx   # 创建/编辑计划的模态表单
      App.tsx          # 应用外壳 + 路由
```

## 构建

```bash
npm run build
```

产物在 `out/` 目录。
