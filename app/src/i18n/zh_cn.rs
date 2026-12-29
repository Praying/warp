//! Simplified Chinese dictionary for [`crate::i18n::tr`].
//!
//! Keys are the exact English source strings; a missing key falls back to
//! English. Keep entries sorted alphabetically so merges stay mechanical.

pub fn translate(text: &str) -> Option<&'static str> {
    Some(match text {
        // ── App menus ──
        "About Warp" => "关于 Warp",
        "Bring All to Front" => "全部置前",
        "Check for Updates..." => "检查更新...",
        "Close" => "关闭",
        "Close Window" => "关闭窗口",
        "Compact Mode" => "紧凑模式",
        "Copy" => "复制",
        "Copy on Select within the Terminal" => "在终端中选择即复制",
        "Create anonymous user" => "创建匿名用户",
        "Cut" => "剪切",
        "Debug" => "调试",
        "Edit" => "编辑",
        "Export Default Settings as CSV to home dir" => "将默认设置导出为 CSV 到主目录",
        "File" => "文件",
        "GitHub Issues..." => "GitHub Issues...",
        "Help" => "帮助",
        "Hide" => "隐藏",
        "Hide Others" => "隐藏其他",
        "Hide Warpified SSH Blocks" => "隐藏 Warpified SSH 块",
        "Join our Slack community..." => "加入 Slack 社区...",
        "Launch Configurations" => "启动配置",
        "Log out" => "登出",
        "Manually Toggle Network Status" => "手动切换网络状态",
        "Minimize" => "最小化",
        "New Agent Tab" => "新建智能体标签页",
        "New Terminal Tab" => "新建终端标签页",
        "New Window" => "新建窗口",
        "Open Recent" => "最近打开",
        "Paste" => "粘贴",
        "Preferences" => "偏好设置",
        "Privacy Policy..." => "隐私政策...",
        "Redo" => "重做",
        "Reopen closed session" => "重新打开已关闭的会话",
        "Save New..." => "另存为...",
        "Select All" => "全选",
        "Send Feedback..." => "发送反馈...",
        "Set Warp as Default Terminal" => "将 Warp 设为默认终端",
        "Show All" => "显示全部",
        "Show In-band Command Blocks" => "显示带内命令块",
        "Show Initialization Block" => "显示初始化块",
        "Show Warpified SSH Blocks" => "显示 Warpified SSH 块",
        "Synchronize Inputs" => "同步输入",
        "Toggle Focus Reporting" => "切换焦点上报",
        "Toggle Mouse Reporting" => "切换鼠标上报",
        "Toggle Scroll Reporting" => "切换滚动上报",
        "Undo" => "撤销",
        "Use Warp's Prompt" => "使用 Warp 提示符",
        "View" => "查看",
        "Warp Documentation..." => "Warp 文档...",

        // ── Shared menu / settings labels ──
        "Blocks" => "命令块",
        "Tab" => "标签页",
        "Warp" => "Warp",
        "Warp Drive" => "Warp Drive",
        "Window" => "窗口",
        "Zoom" => "缩放",

        // ── Settings sidebar and page titles ──
        "About" => "关于",
        "Account" => "账户",
        "Appearance" => "外观",
        "Billing and usage" => "账单与用量",
        "Cloud platform" => "云平台",
        "Code" => "代码",
        "Agents" => "智能体",
        "Editor and Code Review" => "编辑器与代码审查",
        "Environments" => "环境",
        "Features" => "功能",
        "Indexing and projects" => "索引与项目",
        "Keyboard shortcuts" => "键盘快捷键",
        "Knowledge" => "知识库",
        "MCP servers" => "MCP 服务器",
        "Privacy" => "隐私",
        "Profiles" => "配置档案",
        "Referrals" => "推荐计划",
        "Scripting" => "脚本",
        "Search" => "搜索",
        "Settings" => "设置",
        "Shared blocks" => "共享命令块",
        "Teams" => "团队",
        "Third party CLI agents" => "第三方 CLI 智能体",
        "Warp Agent" => "Warp 智能体",
        "API keys" => "API 密钥",

        // ── Settings appearance page: categories ──
        "Cursor" => "光标",
        "Full-screen Apps" => "全屏应用",
        "Icon" => "图标",
        "Input" => "输入",
        "Language" => "语言",
        "Panes" => "窗格",
        "Tabs" => "标签页",
        "Text" => "文本",
        "Themes" => "主题",
        "Tools panel" => "工具面板",

        // ── Settings appearance page: widget labels ──
        "Adjusts the default zoom level across all windows" => "调整所有窗口的默认缩放级别",
        "Agent conversations" => "智能体会话",
        "Agent font" => "智能体字体",
        "Bar" => "竖线",
        "Blinking cursor" => "光标闪烁",
        "Block" => "块",
        "Columns" => "列",
        "Compact mode" => "紧凑模式",
        "Cursor type" => "光标样式",
        "Customize your app icon" => "自定义应用图标",
        "Dim inactive panes" => "弱化非活动窗格",
        "Enforce minimum contrast" => "强制最低对比度",
        "Fallback font" => "回退字体",
        "Focus follows mouse" => "焦点跟随鼠标",
        "Global search" => "全局搜索",
        "Header toolbar layout" => "顶栏工具栏布局",
        "Hide search bar in vertical tab layout" => "在竖排标签页布局中隐藏搜索栏",
        "Input position" => "输入位置",
        "Input type" => "输入类型",
        "Open new windows with custom size" => "以自定义尺寸打开新窗口",
        "Preserve active tab color for new tabs" => "为新标签页保留活动标签页颜色",
        "Project explorer" => "项目浏览器",
        "Rows" => "行",
        "Show block dividers" => "显示块分隔线",
        "Show Jump to Bottom of Block button" => "显示“跳到块底部”按钮",
        "Show ligatures in terminal" => "在终端中显示连字",
        "Show tab indicators" => "显示标签页指示器",
        "Show the tab bar" => "显示标签栏",
        "Show vertical tabs panel in restored windows" => "在恢复的窗口中显示竖排标签页面板",
        "Show Warp in Dock" => "在 Dock 中显示 Warp",
        "Sync with OS" => "跟随系统",
        "Tab close button position" => "标签页关闭按钮位置",
        "Terminal font" => "终端字体",
        "Tools panel visibility is consistent across tabs" => "工具面板在各标签页间保持可见性一致",
        "Underline" => "下划线",
        "Use custom padding in alt-screen" => "在全屏应用中使用自定义内边距",
        "Use latest user prompt as conversation title in tab names" => {
            "在标签页名称中使用最新用户输入作为会话标题"
        }
        "Use thin strokes" => "使用细笔画",
        "Use vertical tab layout" => "使用竖排标签页布局",
        "Window backdrop" => "窗口背景材质",

        // ── Settings appearance page: prompts and hints ──
        "Create your own custom theme" => "创建自定义主题",
        "Backdrop is not visible at opacity 100%" => "不透明度为 100% 时看不到背景材质",
        "Changing the app icon requires the app to be bundled." => {
            "更改应用图标需要应用以打包方式运行。"
        }

        // ── Common dropdown option labels ──
        "Always" => "总是",
        "Bold" => "粗体",
        "Current theme" => "当前主题",
        "Dark" => "深色",
        "Left" => "左侧",
        "Light" => "浅色",
        "Never" => "从不",
        "Normal" => "常规",
        "On high-DPI displays" => "在高 DPI 显示器上",
        "On low-DPI displays" => "在低 DPI 显示器上",
        "Only for named colors" => "仅限命名颜色",
        "Only on hover" => "仅悬停时",
        "Right" => "右侧",
        "When windowed" => "窗口化时",
        "Shell (PS1)" => "Shell (PS1)",

        // ── Settings pages: Features / general toggles ──
        "1 teammate" => "1 名成员",
        "Agent thinking display" => "智能体思考过程显示",
        "Asynchronous find" => "异步查找",
        "Autocomplete quotes, parentheses, and brackets" => "自动补全引号和括号",
        "Auto-handoff before sleep" => "睡眠前自动交接",
        "Automatically open links in desktop app whenever possible." => {
            "尽可能在桌面应用中打开链接。"
        }
        "Auto open code review panel" => "自动打开代码审查面板",
        "Auto reload" => "自动重载",
        "Auto save" => "自动保存",
        "Auto show/hide Rich Input based on agent status" => "根据智能体状态自动显示/隐藏富输入框",
        "Base model" => "基础模型",
        "Call MCP servers" => "调用 MCP 服务器",
        "Clipboard access (OSC 52)" => "剪贴板访问 (OSC 52)",
        "Cloud handoff" => "云端交接",
        "Cloud Handoff" => "云端交接",
        "Code editor line numbers:" => "代码编辑器行号：",
        "Computer use in Cloud Agents" => "云智能体使用计算机",
        "Confirm before closing shared session" => "关闭共享会话前确认",
        "Context window (tokens)" => "上下文窗口（token）",
        "Copy on select" => "选中即复制",
        "Ctrl+Tab behavior:" => "Ctrl+Tab 行为：",
        "Custom Routers" => "自定义路由",
        "Default long-running command submission mode" => "长时命令的默认提交模式",
        "Default prompt submission mode" => "输入内容的默认提交模式",
        "Default shell for new sessions" => "新会话的默认 Shell",
        "Double-click smart selection" => "双击智能选择",
        "Edit code and commands with Vim keybindings" => "使用 Vim 键位编辑代码和命令",
        "Enable '@' context menu in terminal mode" => "在终端模式下启用 '@' 上下文菜单",
        "Enable agent attribution" => "标注智能体贡献",
        "Enabled by your organization." => "由你的组织启用。",
        "Enable Focus Reporting" => "启用焦点上报",
        "Enable Mouse Reporting" => "启用鼠标上报",
        "Enable Scroll Reporting" => "启用滚动上报",
        "Enable slash commands in terminal mode" => "在终端模式下启用斜杠命令",
        "Enables the use of Wayland" => "启用 Wayland 支持",
        "Error underlining for commands" => "命令错误下划线",
        "Expand aliases as you type" => "输入时展开别名",
        "Experimental" => "实验性",
        "Format on save (requires an active language server)" => {
            "保存时格式化（需要运行中的语言服务器）"
        }
        "General" => "通用",
        "Global file search" => "全局文件搜索",
        "Global hotkey:" => "全局热键：",
        "Honor linux selection clipboard" => "遵循 Linux 选择剪贴板",
        "Install SSH extension" => "安装 SSH 扩展",
        "Join this workspace and start collaborating on workflows, notebooks, and more." => {
            "加入此工作区，开始协作使用工作流、笔记本等功能。"
        }
        "Key for Activating Voice Input" => "激活语音输入的按键",
        "Keys" => "按键",
        "Ligatures may reduce performance" => "连字可能降低性能",
        "Lines scrolled by mouse wheel interval" => "鼠标滚轮单次滚动行数",
        "Maximum rows in a block" => "单个块的最大行数",
        "Middle-click to paste" => "中键粘贴",
        "Models" => "模型",
        "Native shell completions" => "原生 Shell 补全",
        "Network log console" => "网络日志控制台",
        "New tab placement" => "新标签页位置",
        "Notifications" => "通知",
        "Open completions menu as you type" => "输入时打开补全菜单",
        "Open links in desktop app" => "在桌面应用中打开链接",
        "Orchestration message display" => "编排消息显示",
        "Other" => "其他",
        "Outline codebase symbols for '@' context menu" => "为 '@' 上下文菜单提取代码库符号",
        "Permissions" => "权限",
        "Preferred graphics backend" => "首选图形后端",
        "Preferred layout when opening existing agent conversations" => {
            "打开已有智能体会话时的首选布局"
        }
        "Prefer rendering new windows with integrated GPU (low power)" => {
            "优先用集成显卡渲染新窗口（低功耗）"
        }
        "Preserve input focus on block selection" => "选择块时保持输入焦点",
        "Quit when all windows are closed" => "所有窗口关闭后退出",
        "Receive desktop notifications from Warp" => "接收 Warp 桌面通知",
        "Requires the Warp plugin for your coding agent" => "需要为你的编码智能体安装 Warp 插件",
        "Restore windows, tabs, and panes on startup" => "启动时恢复窗口、标签页和窗格",
        "Reuse existing SSH ControlMaster" => "复用已有的 SSH ControlMaster",
        "Right-click:" => "右键：",
        "Send crash reports" => "发送崩溃报告",
        "Session" => "会话",
        "Sets the monthly overage spending limit beyond the plan amount" => {
            "设置超出套餐金额的月度消费上限"
        }
        "Settings sync" => "设置同步",
        "Show autosuggestion ignore button" => "显示自动建议忽略按钮",
        "Show autosuggestion keybinding hint" => "显示自动建议快捷键提示",
        "Show changelog toast after updates" => "更新后显示更新日志提示",
        "Show code review button" => "显示代码审查按钮",
        "Show diff stats on code review button" => "在代码审查按钮上显示差异统计",
        "Show Global Workflows in Command Search (ctrl-r)" => "在命令搜索中显示全局工作流 (ctrl-r)",
        "Show help block in new sessions" => "在新会话中显示帮助块",
        "Show hidden files in project explorer" => "在项目浏览器中显示隐藏文件",
        "Show in-app agent notifications" => "显示应用内智能体通知",
        "Show sticky command header" => "显示固定命令头",
        "Show terminal input message line" => "显示终端输入消息行",
        "Show tooltip on click on links" => "点击链接时显示提示",
        "Show warning before quitting/logging out" => "退出/登出前显示警告",
        "Speech Language" => "语音语言",
        "Store AI conversations in the cloud" => "在云端存储 AI 会话",
        "Suggest corrected commands" => "建议纠正后的命令",
        "Supports floating point values between 1 and 20." => "支持 1 到 20 之间的浮点值。",
        "Syntax highlighting for commands" => "命令语法高亮",
        "System" => "系统",
        "Terminal" => "终端",
        "Terminal Input" => "终端输入",
        "Text Editing" => "文本编辑",
        "Usage" => "用量",
        "Usage display unit" => "用量显示单位",
        "Use Audible Bell" => "使用响铃",
        "Use IAP for staging requests" => "使用 IAP 发起预发布请求",
        "Use & to trigger handoff" => "使用 & 触发交接",
        "Use Wayland for window management" => "使用 Wayland 管理窗口",
        "Voice" => "语音",
        "Warp completions" => "Warp 补全",
        "Warp Control CLI command" => "Warp Control CLI 命令",
        "Warpify SSH Sessions" => "Warpify SSH 会话",
        "Whether the Linux primary clipboard should be supported." => {
            "是否支持 Linux 主选择剪贴板。"
        }
        "Window Opacity:" => "窗口不透明度：",
        "Workflows" => "工作流",
        "Working directory for new sessions" => "新会话的工作目录",

        // ── Common buttons ──
        "+ Add custom model" => "+ 添加自定义模型",
        "+ Add router" => "+ 添加路由",
        "Add Profile" => "添加配置档案",
        "Add repo" => "添加仓库",
        "Cancel" => "取消",
        "Cancelling…" => "取消中…",
        "Change default model" => "更改默认模型",
        "Continue with ChatGPT" => "使用 ChatGPT 继续",
        "Continue with Grok" => "使用 Grok 继续",
        "Create" => "创建",
        "Create environment" => "创建环境",
        "Default" => "默认",
        "Delete" => "删除",
        "Delete environment" => "删除环境",
        "Delete profile" => "删除配置档案",
        "Disconnect" => "断开连接",
        "Index new folder" => "索引新文件夹",
        "Load more" => "加载更多",
        "Not now" => "暂不",
        "Open file" => "打开文件",
        "Refresh" => "刷新",
        "Remove" => "移除",
        "Remove endpoint" => "移除端点",
        "Save" => "保存",
        "Set as default profile" => "设为默认配置档案",
        "Sign up" => "注册",

        // ── Features page: inline hints ──
        "Autohides on loss of keyboard focus" => "失去键盘焦点时自动隐藏",
        "Change keybinding" => "更改快捷键",
        "Height %" => "高度 %",
        "Keybinding" => "快捷键",
        "Not supported on Wayland. " => "Wayland 不支持。",
        "Press new keyboard shortcut" => "按下新的快捷键",
        "Tab key behavior" => "Tab 键行为",
        "Toast notifications stay visible for" => "浮动通知显示时长为",
        "When a command takes longer than" => "当命令耗时超过",
        "Width %" => "宽度 %",
        "Window positions won't be restored on Wayland. " => "Wayland 下不会恢复窗口位置。",
        "seconds" => "秒",
        "seconds to complete" => "秒时通知你",

        // ── Warp Agent page ──
        "Agent Attribution" => "智能体署名",
        "Configure keyboard shortcuts" => "配置键盘快捷键",
        "Connect your ChatGPT plan to use OpenAI models in the Warp Agent through your OpenAI account." => {
            "连接你的 ChatGPT 套餐，通过你的 OpenAI 账号在 Warp 智能体中使用 OpenAI 模型。"
        }
        "Connect your SuperGrok plan to use Grok models in the Warp Agent through your xAI account." => {
            "连接你的 SuperGrok 套餐，通过你的 xAI 账号在 Warp 智能体中使用 Grok 模型。"
        }
        "Custom endpoints" => "自定义端点",
        "OpenAI ChatGPT plan" => "OpenAI ChatGPT 套餐",
        "Premium or SuperGrok plan" => "Premium 或 SuperGrok 套餐",
        "To use AI features, please create an account." => "使用 AI 功能请先创建账户。",
        "Use your" => "使用你的",
        "Your organization disallows AI when the active pane contains content from a remote session" => {
            "当活动窗格包含远程会话内容时，你的组织禁止使用 AI"
        }

        // ── Keybindings page ──
        "Add your own custom keybindings to existing actions below." => {
            "在下方为现有操作添加自定义快捷键。"
        }
        "Command" => "命令",
        "Keyboard shortcuts are not synced to the cloud" => "键盘快捷键不会同步到云端",
        "This shortcut conflicts with other keybinds" => "此快捷键与其他键位冲突",
        "to reference these keybindings in a side pane at anytime." => {
            "可随时在侧边栏中查看这些快捷键。"
        }
        "Use" => "使用",

        // ── Shared settings and account ──
        "All" => "全部",
        "Close pane" => "关闭窗格",
        "Cloud" => "云端",
        "Local" => "本地",
        "Local User" => "本地用户",
        "Maximize pane" => "最大化窗格",
        "Minimize pane" => "还原窗格",
        "Open settings" => "打开设置",
        "Other members" => "其他成员",
        "Plan and Todo List" => "计划和待办事项",
        "Split pane down" => "向下拆分窗格",
        "Split pane left" => "向左拆分窗格",
        "Split pane right" => "向右拆分窗格",
        "Split pane up" => "向上拆分窗格",
        "Your usage" => "你的用量",
        ", or " => "、",
        "A new version of Warp is available but can't be installed" => {
            "有新版 Warp 可用，但无法自动安装"
        }
        "A new version of Warp is installed but can't be launched." => {
            "新版 Warp 已安装，但无法启动。"
        }
        "Add regex patterns to show the coding agent toolbar for matching commands." => {
            "添加正则表达式，为匹配的命令显示编码智能体工具栏。"
        }
        "Auto dismiss Rich Input after prompt submission" => "提交提示词后自动关闭富输入框",
        "Auto open Rich Input when a coding agent session starts" => {
            "编码智能体会话开始时自动打开富输入框"
        }
        "BETA" => "测试版",
        "Check for updates" => "检查更新",
        "Clear" => "清除",
        "Click to learn more in docs" => "点击查看文档，了解更多",
        "Commands that enable the toolbar" => "启用工具栏的命令",
        "Enabled" => "已启用",
        "Fix with Warp Agent" => "使用 Warp 智能体修复",
        "Free" => "免费",
        "Install" => "安装",
        "Install the warpctrl command for scripting Warp from your terminal." => {
            "安装 warpctrl 命令，以便从终端通过脚本控制 Warp。"
        }
        "Installed update" => "更新已安装",
        "Installing…" => "正在安装…",
        "Let AI suggest rules to save based on your interactions." => {
            "让 AI 根据你的交互建议可保存的规则。"
        }
        "Manage billing" => "管理账单",
        "Manage rules" => "管理规则",
        "No matches found." => "未找到匹配项。",
        "No settings match your search." => "未找到匹配的设置。",
        "Open settings file" => "打开设置文件",
        "Relaunch Warp" => "重新启动 Warp",
        "Rules" => "规则",
        "Rules help the Warp Agent follow your conventions, whether for codebases or specific workflows. " => {
            "规则可帮助 Warp 智能体遵循代码库或特定工作流中的约定。"
        }
        "Search by name or by keys (ex. \"cmd d\")" => "按名称或按键搜索（如“cmd d”）",
        "Select coding agent" => "选择编码智能体",
        "Show a toolbar with quick actions when running coding agents like " => {
            "运行以下编码智能体时显示快捷操作工具栏："
        }
        "Show coding agent toolbar" => "显示编码智能体工具栏",
        "Submit Rich Input with Ctrl+Enter" => "使用 Ctrl+Enter 提交富输入框",
        "Suggested Rules" => "建议规则",
        "The Warp Agent can leverage your Warp Drive Contents to tailor responses to your personal and team developer workflows and environments. This includes any Workflows, Notebooks, and Environment Variables." => {
            "Warp 智能体可以利用 Warp Drive 中的工作流、笔记本和环境变量，结合你和团队的开发流程与环境提供回复。"
        }
        "This option is enforced by your organization's settings and cannot be customized." => {
            "此选项由你的组织统一设置，无法自定义。"
        }
        "This setting is not synced to your other devices" => "此设置不会同步到你的其他设备",
        "To use Warp Drive, please create an account." => "请先创建账户，再使用 Warp Drive。",
        "Up to date" => "已是最新版本",
        "Update Warp manually" => "手动更新 Warp",
        "Update available" => "有可用更新",
        "Updating..." => "正在更新…",
        "Upgrade to Lightspeed plan" => "升级到 Lightspeed 套餐",
        "Upgrade to Turbo plan" => "升级到 Turbo 套餐",
        "Version" => "版本",
        "Warp Drive as agent context" => "将 Warp Drive 用作智能体上下文",
        "Warp Drive is a workspace in your terminal where you can save Workflows, Notebooks, Prompts, and Environment Variables for personal use or to share with a team." => {
            "Warp Drive 是终端内的工作区，可保存工作流、笔记本、提示词和环境变量，供个人使用或与团队共享。"
        }
        "You may want to try using different keywords or checking for any possible typos." => {
            "请尝试其他关键词，或检查输入是否有误。"
        }
        "checking for update..." => "正在检查更新…",
        "downloading update..." => "正在下载更新…",
        "warpctrl allows for scripting Warp's UI. Use with care." => {
            "warpctrl 支持通过脚本控制 Warp 界面，请谨慎使用。"
        }

        // ── Appearance, toolbar and editor ──
        " Try changing the settings for the graphics backend or integrated GPU in Features > System." => {
            "可尝试在“功能 > 系统”中调整图形后端或集成显卡设置。"
        }
        "+ Add directory…" => "+ 添加目录…",
        "Absolute" => "绝对行号",
        "Acrylic" => "亚克力",
        "Add directory color" => "添加目录颜色",
        "Adds an IDE-style project explorer / file tree to the left side tools panel." => {
            "在左侧工具面板中添加 IDE 风格的项目浏览器（文件树）。"
        }
        "Adds global file search to the left side tools panel." => {
            "在左侧工具面板中添加全局文件搜索。"
        }
        "Agent Management" => "智能体管理",
        "Attach File" => "添加附件",
        "Aurora" => "极光",
        "Autodetection" => "自动检测",
        "Automatic" => "自动",
        "Automatically color tabs based on the directory or repo you're working in." => {
            "根据当前目录或仓库自动设置标签页颜色。"
        }
        "Automatically saves changes in the Warp text editor as you type and when the editor loses focus." => {
            "在 Warp 文本编辑器中输入时，或编辑器失去焦点时，自动保存更改。"
        }
        "Automatically switch between light and dark themes when your system does." => {
            "随系统自动切换浅色和深色主题。"
        }
        "Available chips" => "可用组件",
        "Available items" => "可用项目",
        "Blue" => "蓝色",
        "Classic 1" => "经典 1",
        "Classic 2" => "经典 2",
        "Classic 3" => "经典 3",
        "Code Review" => "代码审查",
        "Comets" => "彗星",
        "Context Usage" => "上下文用量",
        "Conversation Usage" => "会话用量",
        "Cow" => "奶牛",
        "Cursor type is disabled in Vim mode" => "Vim 模式下无法更改光标样式",
        "Cyan" => "青色",
        "Default (no color)" => "默认（无颜色）",
        "Directory tab colors" => "目录标签页颜色",
        "Edit CLI agent toolbelt" => "编辑 CLI 智能体工具栏",
        "Edit agent toolbelt" => "编辑智能体工具栏",
        "Edit toolbar" => "编辑工具栏",
        "Fast Forward" => "快进",
        "File Explorer" => "文件浏览器",
        "Font size (px)" => "字号（像素）",
        "Font weight" => "字重",
        "Glass Sky" => "琉璃天空",
        "Glitch" => "故障风",
        "Glow" => "辉光",
        "Green" => "绿色",
        "Hack (default)" => "Hack（默认）",
        "Hand off to cloud" => "交接到云端",
        "Holographic" => "全息",
        "Left side" => "左侧",
        "Line height" => "行高",
        "Magenta" => "品红色",
        "Match terminal" => "与终端一致",
        "Mica" => "云母",
        "Mica Alt" => "云母变体",
        "Model Selector" => "模型选择器",
        "Mono" => "单色",
        "Neon" => "霓虹",
        "No material" => "无材质",
        "Notebook font size" => "笔记本字号",
        "Only applies when a language server is active for the file. Automatically formats the file with the language server on save; other LSP features (hover, go-to-definition, references, diagnostics) are unaffected." => {
            "保存时，使用当前文件已启用的语言服务器自动格式化。悬停提示、跳转到定义、查找引用和诊断等其他 LSP 功能照常可用。"
        }
        "Original" => "初始样式",
        "Pin to the bottom (Warp mode)" => "固定在底部（Warp 模式）",
        "Pin to the top (Reverse mode)" => "固定在顶部（反向模式）",
        "Red" => "红色",
        "Relative" => "相对行号",
        "Reset to default" => "恢复默认值",
        "Restore default" => "恢复默认值",
        "Rich Input" => "富输入框",
        "Right side" => "右侧",
        "Save changes" => "保存更改",
        "Show a button in the top right of the window to toggle the code review panel." => {
            "在窗口右上角显示用于打开或关闭代码审查面板的按钮。"
        }
        "Show dotfiles and hidden files (starting with .) in the project explorer." => {
            "在项目浏览器中显示以点号（.）开头的文件和其他隐藏文件。"
        }
        "Show lines added and removed counts on the code review button." => {
            "在代码审查按钮上显示新增和删除的行数。"
        }
        "Show the Warp Drive tab in the tools panel." => "在工具面板中显示 Warp Drive 标签页。",
        "Show the agent conversation history tab in the tools panel." => {
            "在工具面板中显示智能体会话历史标签页。"
        }
        "Show the global file search tab in the tools panel." => {
            "在工具面板中显示全局文件搜索标签页。"
        }
        "Show the latest user prompt instead of the generated conversation title for Oz and third-party agent sessions in vertical tabs." => {
            "在竖排标签页中，使用最近一次用户输入替代自动生成的 Oz 和第三方智能体会话标题。"
        }
        "Show the project explorer / file tree tab in the tools panel." => {
            "在工具面板中显示项目浏览器（文件树）标签页。"
        }
        "Starburst" => "星芒",
        "Start at the top (Classic mode)" => "从顶部开始（经典模式）",
        "Sticker" => "贴纸",
        "Tabs Panel" => "标签页面板",
        "The selected graphics settings may not support rendering transparent windows." => {
            "当前图形设置可能不支持透明窗口。"
        }
        "The selected hardware may not support rendering transparent windows." => {
            "所选硬件可能不支持透明窗口。"
        }
        "Tools Panel" => "工具面板",
        "Transparency is not supported with your graphics drivers." => {
            "当前显卡驱动不支持透明效果。"
        }
        "Uniform padding (px)" => "统一内边距（像素）",
        "Used for characters missing from the terminal font." => "用于显示终端字体中缺失的字符。",
        "View all available system fonts" => "显示所有可用的系统字体",
        "When enabled, reopening or restoring a window opens the vertical tabs panel even if it was closed when the window was last saved." => {
            "启用后，重新打开或恢复窗口时都会显示竖排标签页面板，即使上次保存窗口时已关闭该面板。"
        }
        "When this setting is on, the code review panel will open on the first accepted diff of a conversation" => {
            "启用后，在会话中首次接受代码更改时会自动打开代码审查面板。"
        }
        "When using the vertical tab layout, hide the search bar in the title bar. Search stays available via the command palette and keyboard shortcuts." => {
            "使用竖排标签页布局时，隐藏标题栏中的搜索栏。你仍可通过命令面板或快捷键搜索。"
        }
        "Window Blur Radius:" => "窗口模糊半径：",
        "Yellow" => "黄色",
        "You may need to restart Warp for MacOS to apply the preferred icon style." => {
            "在 macOS 上，你可能需要重启 Warp 才能应用所选图标样式。"
        }

        // ── Features ──
        "1 million" => "100 万",
        "10 million" => "1000 万",
        "Accept autosuggestion" => "接受自动建议",
        "Activate previous/next tab" => "按标签页顺序切换",
        "Active Screen" => "当前屏幕",
        "Advanced" => "高级",
        "After all tabs" => "所有标签页之后",
        "After current tab" => "当前标签页之后",
        "Agent" => "智能体",
        "Allowed Values: 1-20" => "允许的范围为 1 到 20",
        "Changes will apply to new windows." => "更改将在新窗口中生效。",
        "Characters considered part of a word" => "视为单词一部分的字符",
        "Choose a layout to open files in Warp" => "在 Warp 中打开文件时使用的布局",
        "Choose an editor to open file links" => "打开文件链接时使用的编辑器",
        "Choose an editor to open files from the code review panel, project explorer, and global search" => {
            "从代码审查面板、项目浏览器和全局搜索打开文件时使用的编辑器"
        }
        "Click to set global hotkey" => "点击设置全局热键",
        "Cloud agent" => "云智能体",
        "Completions open as you type (or {keystroke})." => {
            "输入时自动打开补全菜单，也可按 {keystroke} 打开。"
        }
        "Completions open as you type." => "输入时自动打开补全菜单。",
        "Controls whether programs running in the terminal can read or write your system clipboard." => {
            "控制终端中运行的程序能否读写系统剪贴板。"
        }
        "Current backend: {backend}" => "当前后端：{backend}",
        "Custom" => "自定义",
        "Custom directory" => "自定义目录",
        "Cycle most recent session" => "按最近使用顺序切换会话",
        "Cycle most recent tab" => "按最近使用顺序切换标签页",
        "Dedicated hotkey window" => "专用热键窗口",
        "Default App" => "默认应用",
        "Default mode for new sessions" => "新会话的默认模式",
        "Deny" => "拒绝",
        "Directory path" => "目录路径",
        "Disabled" => "已禁用",
        "Enable reopening of closed sessions" => "允许重新打开已关闭的会话",
        "Enabling this setting disables global hotkey support. When disabled, text may be blurry if your Wayland compositor is using fraction scaling (ex: 125%)." => {
            "启用此设置会禁用全局热键。关闭此设置后，如果 Wayland 合成器使用分数缩放（如 125%），文字可能会变得模糊。"
        }
        "Executable path" => "可执行文件路径",
        "Grace period (seconds)" => "保留时间（秒）",
        "Group files into single editor pane" => "在同一编辑器窗格中打开多个文件",
        "Home directory" => "主目录",
        "Left Alt key is Meta" => "将左侧 Alt 键用作 Meta 键",
        "Left Option key is Meta" => "将左侧 Option 键用作 Meta 键",
        "Local Docker Sandbox" => "本地 Docker 沙盒",
        "Main Screen" => "主屏幕",
        "Make Warp the default terminal" => "将 Warp 设为默认终端",
        "Native shell completions aren't generated as you type; press {keystroke} to fetch them." => {
            "按 {keystroke} 获取原生 Shell 补全。此类补全不会在输入时自动生成。"
        }
        "New Tab" => "新建标签页",
        "New tab" => "新建标签页",
        "New window" => "新建窗口",
        "Notify when a command or agent needs your attention to continue" => {
            "当命令或智能体需要你操作才能继续时通知你"
        }
        "Notify when an agent completes a task" => "智能体完成任务时通知你",
        "Open Markdown files in Warp's Markdown Viewer by default" => {
            "默认使用 Warp 的 Markdown 查看器打开 Markdown 文件"
        }
        "Open completions menu" => "打开补全菜单",
        "Open the context menu" => "打开上下文菜单",
        "Opening the completion menu is unbound." => "尚未设置打开补全菜单的快捷键。",
        "Paste from the clipboard" => "从剪贴板粘贴",
        "Pin to bottom" => "固定到底部",
        "Pin to left" => "固定到左侧",
        "Pin to right" => "固定到右侧",
        "Pin to top" => "固定到顶部",
        "Play notification sounds" => "播放通知提示音",
        "Previous session's directory" => "上次会话的目录",
        "Read and write" => "允许读写",
        "Restart Warp for changes to take effect." => "重启 Warp 后更改生效。",
        "Right Alt key is Meta" => "将右侧 Alt 键用作 Meta 键",
        "Right Option key is Meta" => "将右侧 Option 键用作 Meta 键",
        "See docs." => "查看文档",
        "Set unnamed register as system clipboard" => "将无名寄存器设为系统剪贴板",
        "Setting the limit above 100k lines may impact performance. Maximum rows supported is {max_rows}." => {
            "超过 10 万行可能会影响性能。最多支持 {max_rows} 行。"
        }
        "Shift+right-click to open the context menu." => "按住 Shift 并点击右键可打开上下文菜单。",
        "Show Vim status bar" => "显示 Vim 状态栏",
        "Show/hide all windows" => "显示或隐藏所有窗口",
        "Split Pane" => "拆分窗格",
        "Split pane" => "拆分窗格",
        "Start Warp at login" => "登录时启动 Warp",
        "Start Warp at login (requires macOS 13+)" => "登录时启动 Warp（需要 macOS 13 或更高版本）",
        "Use an improved implementation of find to keep the UI responsive while searching for matches on large outputs." => {
            "在大量输出中查找时，使用改进的查找方式保持界面流畅。"
        }
        "User defined" => "用户自定义",
        "Warp is the default terminal" => "Warp 已是默认终端",
        "When this setting is on, any files opened in the same tab will be automatically grouped into a single editor pane." => {
            "启用后，在同一标签页中打开的文件会自动归入同一个编辑器窗格。"
        }
        "Write only" => "仅允许写入",
        "{keystroke} accepts autosuggestions." => "按 {keystroke} 接受自动建议。",
        "{keystroke} opens completion menu." => "按 {keystroke} 打开补全菜单。",

        // ── Agents, models and permissions ──
        " Encountered an incorrect input detection? " => "输入识别有误？",
        " Reconnect to use your plan for requests." => "请重新连接，以便使用你的套餐发送请求。",
        " for more AI usage." => "以获得更多 AI 用量。",
        " or " => "或",
        " to enable bringing your own API keys on your Enterprise plan." => {
            "，为你的 Enterprise 套餐启用自带 API 密钥功能。"
        }
        " to get more AI usage." => "以获得更多 AI 用量。",
        " to use your own API keys." => "即可使用你自己的 API 密钥。",
        ")." => "）。",
        "+ Add model" => "+ 添加模型",
        "API key" => "API 密钥",
        "API keys added here are stored only on this device, not on Warp's servers." => {
            "在此添加的 API 密钥仅存储在本设备上，Warp 服务器不会保存这些密钥。"
        }
        "API schema" => "API 协议",
        "AWS Bedrock Disabled" => "AWS Bedrock 已停用",
        "AWS Profile" => "AWS 配置档案",
        "AWS credentials not configured" => "尚未配置 AWS 凭据",
        "Active AI" => "AI 主动建议",
        "Add a server" => "添加服务器",
        "Add custom endpoint" => "添加自定义端点",
        "Add custom endpoints to use third-party models. Custom endpoints must support OpenAI Chat Completions, OpenAI Responses, or Anthropic Messages." => {
            "添加自定义端点以使用第三方模型。端点须支持 OpenAI Chat Completions、OpenAI Responses 或 Anthropic Messages。"
        }
        "Add endpoint" => "添加端点",
        "Agent decides" => "由智能体决定",
        "Allow auto-approve to bypass command denylist" => "允许自动批准绕过命令拒绝列表",
        "Allow in specific directories" => "仅允许指定目录",
        "Allow the Warp Agent to call these MCP servers." => {
            "允许 Warp 智能体调用这些 MCP 服务器。"
        }
        "Allow the Warp Agent to generate an outline of your codebase that can be used for context. No code is ever stored on our servers. " => {
            "允许 Warp 智能体生成代码库大纲作为上下文。我们的服务器不会存储你的代码。"
        }
        "Alt (Left)" => "左 Alt 键",
        "Alt (Right)" => "右 Alt 键",
        "Always allow" => "始终允许",
        "Always ask" => "总是询问",
        "Always collapse" => "始终折叠",
        "Always show" => "始终显示",
        "Apply code diffs" => "应用代码更改",
        "Apply code diffs:" => "应用代码更改：",
        "Are you sure you want to remove this endpoint? You won't be able to use its models in your agent sessions moving forward." => {
            "确定要移除此端点吗？移除后，智能体会话将无法再使用此端点提供的模型。"
        }
        "Ask on first write" => "首次写入时询问",
        "Ask questions:" => "提问：",
        "Ask unless auto-approve" => "启用自动批准时跳过询问",
        "Ask your team's admin to upgrade to the Build plan to use your own API keys." => {
            "请联系团队管理员升级到 Build 套餐，以使用你自己的 API 密钥。"
        }
        "Auto-detect" => "自动检测",
        "Auto-sync plans to Warp Drive:" => "自动将计划同步到 Warp Drive：",
        "Autodetect agent prompts in terminal input" => "自动识别终端输入中的智能体提示词",
        "Autodetect terminal commands in agent input" => "自动识别智能体输入中的终端命令",
        "Automatically route tasks to specific models based on task complexity or custom rules. Custom routers will appear in your model selector menu." => {
            "根据任务复杂度或自定义规则自动选择模型。自定义路由会显示在模型选择器中。"
        }
        "Automatically run login command" => "自动运行登录命令",
        "Base model:" => "基础模型：",
        "Call MCP servers:" => "调用 MCP 服务器：",
        "Call web tools:" => "调用网络工具：",
        "Change your default model?" => "更改默认模型？",
        "ChatGPT subscription not connected. Warp needs your permission in the browser to use your plan." => {
            "尚未连接 ChatGPT 订阅。请在浏览器中授权 Warp 使用你的套餐。"
        }
        "Chinese" => "中文",
        "Cloud handoff requires cloud conversations to be enabled." => {
            "请先启用云端会话，再使用云端交接。"
        }
        "Codebase Context" => "代码库上下文",
        "Command (Left)" => "左 Command 键",
        "Command (Right)" => "右 Command 键",
        "Command allowlist" => "命令允许列表",
        "Command allowlist:" => "命令允许列表：",
        "Command denylist" => "命令拒绝列表",
        "Command denylist:" => "命令拒绝列表：",
        "Commands listed here will never trigger natural language detection." => {
            "此列表中的命令不会触发自然语言检测。"
        }
        "Commands, comma separated" => "输入命令，以英文逗号分隔",
        "Commit & Pull Request Generation" => "生成提交说明和拉取请求",
        "Compare plans" => "比较套餐",
        "Computer use:" => "使用计算机：",
        "Connected as {email} on %m/%d/%Y at %-I:%M%P." => {
            "已于 %Y 年 %-m 月 %-d 日 %H:%M 连接账户 {email}。"
        }
        "Connected on %m/%d/%Y at %-I:%M%P." => "已于 %Y 年 %-m 月 %-d 日 %H:%M 连接。",
        "Connected." => "已连接。",
        "Contact sales" => "联系销售团队",
        "Contact support" => "联系支持团队",
        "Context window" => "上下文窗口",
        "Control (Left)" => "左 Control 键",
        "Control (Right)" => "右 Control 键",
        "Controls how reasoning/thinking traces are displayed." => "设置推理和思考过程的显示方式。",
        "Controls whether orchestration messages stay expanded." => "设置是否让编排消息保持展开。",
        "Copy URL" => "复制链接",
        "Couldn't authenticate with Warp" => "无法通过 Warp 身份验证",
        "Couldn't connect SuperGrok: {err}" => "无法连接 SuperGrok。{err}",
        "Couldn't connect your ChatGPT subscription. Please try again." => {
            "无法连接 ChatGPT 订阅，请重试。"
        }
        "Couldn't connect your ChatGPT subscription. That ChatGPT account is already connected to a different Warp account, or this Warp account already has a ChatGPT account connected. Disconnect it first, then try again." => {
            "无法连接 ChatGPT 订阅。该 ChatGPT 账户已连接其他 Warp 账户，或当前 Warp 账户已连接其他 ChatGPT 账户。请先断开现有连接，再重试。"
        }
        "Couldn't connect your ChatGPT subscription. Verify the email on your ChatGPT account with OpenAI, then try again." => {
            "无法连接 ChatGPT 订阅。请先通过 OpenAI 验证你的 ChatGPT 账户邮箱，再重试。"
        }
        "Couldn't connect your ChatGPT subscription. Your browser is signed in to a different Warp account than this one. Sign in to this account in the browser, then try again." => {
            "无法连接 ChatGPT 订阅。浏览器中登录的 Warp 账户与当前账户不同。请在浏览器中登录当前账户，再重试。"
        }
        "Couldn't disconnect your ChatGPT subscription. Please try again." => {
            "无法断开 ChatGPT 订阅连接，请重试。"
        }
        "Couldn't reach Google to authorize Gemini Enterprise" => {
            "无法连接 Google 以授权 Gemini Enterprise"
        }
        "Couldn't start Grok login: {err}" => "无法启动 Grok 登录流程。{err}",
        "Couldn't start connecting your ChatGPT subscription. Please try again." => {
            "无法启动 ChatGPT 订阅连接流程，请重试。"
        }
        "Create an account" => "创建账户",
        "Credentials loaded" => "已加载凭据",
        "Credits" => "额度",
        "Custom Inference" => "自定义推理",
        "Default model updated" => "已更新默认模型",
        "Directory allowlist" => "目录允许列表",
        "Directory allowlist:" => "目录允许列表：",
        "Edit custom endpoint" => "编辑自定义端点",
        "Enable '#' trigger for AI Command Search" => "允许使用 # 触发 AI 命令搜索",
        "Enable computer use in cloud agent conversations started from the Warp app." => {
            "允许在 Warp 应用中启动的云智能体会话使用计算机。"
        }
        "Enabling natural language detection will detect when natural language is written in the terminal input, and then automatically switch to Agent Mode for AI queries." => {
            "在终端输入中检测到自然语言时，自动切换到智能体模式向 AI 提问。"
        }
        "Encountered an incorrect detection? " => "识别有误？",
        "Endpoint URL" => "端点 URL",
        "Endpoint added" => "已添加端点",
        "Endpoint name" => "端点名称",
        "Endpoint removed" => "已移除端点",
        "Endpoint saved" => "已保存端点",
        "Execute commands" => "执行命令",
        "Execute commands:" => "执行命令：",
        "Full terminal use:" => "完整终端使用权限：",
        "Gemini Enterprise credentials not loaded" => "尚未加载 Gemini Enterprise 凭据",
        "Gemini Enterprise disabled" => "Gemini Enterprise 已停用",
        "Gemini Enterprise is misconfigured" => "Gemini Enterprise 配置有误",
        "Gemini Enterprise service account access is misconfigured" => {
            "Gemini Enterprise 服务账户访问配置有误"
        }
        "Gemini Enterprise setup conflicts across teams" => {
            "团队之间的 Gemini Enterprise 配置存在冲突"
        }
        "Gemini Enterprise setup incomplete" => "Gemini Enterprise 配置不完整",
        "Give the Agent full autonomy  — no manual approval ever required." => {
            "允许智能体完全自主操作，无需人工批准。"
        }
        "Give the agent file access to certain directories." => "允许智能体访问指定目录中的文件。",
        "Google rejected Warp's identity token. Ask your team admin to verify that the Workload Identity Federation audience exactly matches the provider's full resource name, the provider trusts Warp's OIDC issuer, and its attribute condition allows this workspace." => {
            "Google 拒绝了 Warp 的身份令牌。请联系团队管理员，确认工作负载身份联合的受众群体与提供商的完整资源名称完全匹配，且提供商信任 Warp 的 OIDC 签发者，属性条件也允许此工作区访问。"
        }
        "Google's IAM service was unavailable while authorizing the service account. This is usually temporary — try again in a moment." => {
            "授权服务账户时，Google IAM 服务暂时不可用，请稍后重试。"
        }
        "Google's token service was unavailable. This is usually temporary — try again in a moment." => {
            "Google 令牌服务暂时不可用，请稍后重试。"
        }
        "Hand off local agent conversations to a cloud agent." => {
            "将本地智能体会话交给云智能体继续处理。"
        }
        "High" => "高",
        "Images" => "支持图片",
        "Include agent-executed commands in history" => "将智能体执行的命令记入历史记录",
        "Interact with running commands" => "与运行中的命令交互",
        "Interact with running commands:" => "与运行中的命令交互：",
        "Interrupt response" => "中断回复",
        "Language used when transcribing voice input." => "转写语音输入时使用的语言。",
        "Learn more" => "了解更多",
        "Let AI generate a title for your shared block based on the command and output." => {
            "让 AI 根据命令和输出为共享命令块生成标题。"
        }
        "Let AI generate commit messages and pull request titles and descriptions." => {
            "让 AI 生成提交说明以及拉取请求的标题和描述。"
        }
        "Let AI suggest code diffs and queries as inline banners in the blocklist, based on recent commands and their outputs." => {
            "让 AI 根据最近的命令及其输出，在命令块列表中以横幅形式推荐代码修改和查询。"
        }
        "Let AI suggest natural language autosuggestions, based on recent commands and their outputs." => {
            "让 AI 根据最近的命令及其输出，自动提供自然语言建议。"
        }
        "Let AI suggest natural language prompts, as inline banners in the input, based on recent commands and their outputs." => {
            "让 AI 根据最近的命令及其输出，在输入框内以横幅形式推荐自然语言提示词。"
        }
        "Let AI suggest the next command to run based on your command history, outputs, and common workflows." => {
            "让 AI 根据命令历史、输出和常用工作流建议下一条命令。"
        }
        "Let us know" => "向我们反馈",
        "Loading your AWS CLI credentials into Warp" => "正在将你的 AWS CLI 凭据加载到 Warp",
        "Loading your Gemini Enterprise credentials into Warp" => {
            "正在将你的 Gemini Enterprise 凭据加载到 Warp"
        }
        "Log in to the AWS CLI or configure AWS credentials for this profile, then refresh." => {
            "请登录 AWS CLI 或为此配置档案设置 AWS 凭据，然后刷新。"
        }
        "Login Command" => "登录命令",
        "Low" => "低",
        "MCP allowlist" => "MCP 允许列表",
        "MCP allowlist:" => "MCP 允许列表：",
        "MCP denylist" => "MCP 拒绝列表",
        "MCP denylist:" => "MCP 拒绝列表：",
        "MODELS" => "模型",
        "Max output" => "最大输出",
        "Medium" => "中",
        "Model alias (optional)" => "模型别名（可选）",
        "Model name" => "模型名称",
        "Natural Language Autosuggestions" => "自然语言自动建议",
        "Natural language denylist" => "自然语言检测排除列表",
        "Natural language detection" => "自然语言检测",
        "Never ask" => "从不询问",
        "Never show" => "从不显示",
        "Next Command" => "下一条命令",
        "None" => "无",
        "Off" => "关闭",
        "On" => "开启",
        "Opening your browser to connect your ChatGPT subscription. You may be asked to sign in to Warp first…" => {
            "正在打开浏览器以连接你的 ChatGPT 订阅。系统可能会要求你先登录 Warp…"
        }
        "Opening your browser to connect your SuperGrok subscription…" => {
            "正在打开浏览器以连接你的 SuperGrok 订阅…"
        }
        "Option (Left)" => "左 Option 键",
        "Option (Right)" => "右 Option 键",
        "PERMISSIONS" => "权限",
        "Paste sign-in code" => "粘贴登录代码",
        "Please include 'https://'" => "请包含 https:// 前缀",
        "Press and hold to activate." => "按住即可激活。",
        "Profiles let you define how your Agent operates — from the actions it can take and when it needs approval, to the models it uses for tasks like coding and planning. You can also scope them to individual projects." => {
            "在配置档案中指定智能体可执行的操作、何时需要批准，以及编写代码和制定计划等任务使用的模型。你也可以为单个项目指定配置档案。"
        }
        "Prompt Suggestions" => "提示词建议",
        "Provide your endpoint details below. You can add as many models from the endpoint as you'd like and can also provide aliases for the model picker in your input." => {
            "请填写端点信息。你可以添加此端点提供的任意多个模型，并设置在输入框的模型选择器中显示的别名。"
        }
        "Queue until command finishes" => "排队至命令结束",
        "Queue until response finishes" => "排队至回复结束",
        "Read files" => "读取文件",
        "Read files:" => "读取文件：",
        "Read only" => "只读",
        "Refreshing credentials..." => "正在刷新凭据…",
        "Regular expressions to match commands that can be automatically executed by the Warp Agent." => {
            "Warp 智能体可以自动执行匹配这些正则表达式的命令。"
        }
        "Regular expressions to match commands that the Warp Agent should always ask permission to execute." => {
            "Warp 智能体每次执行匹配这些正则表达式的命令前都会请求许可。"
        }
        "Remove endpoint?" => "移除端点？",
        "Require explicit approval before the Agent takes any action." => {
            "智能体执行任何操作前都必须先获得明确批准。"
        }
        "Resets %b %d" => "%-m 月 %-d 日重置",
        "Restricted due to billing issue" => "因账单问题而受限",
        "Run agents:" => "运行智能体：",
        "Select MCP servers" => "选择 MCP 服务器",
        "Send immediately" => "立即发送",
        "Set the boundaries for how your Agent operates. Choose what it can access, how much autonomy it has, and when it must ask for your approval. You can also fine-tune behavior around natural language input, codebase awareness, and more." => {
            "设置智能体的访问范围、自主操作权限以及需要你批准的操作。你还可以调整自然语言输入、代码库感知等行为。"
        }
        "Shared Block Title Generation" => "生成共享命令块标题",
        "Shift (Left)" => "左 Shift 键",
        "Shift (Right)" => "右 Shift 键",
        "Show \"Use Agent\" footer" => "显示“使用智能体”页脚",
        "Show & collapse" => "先显示再折叠",
        "Show Warp Agent changelog in new conversation view" => {
            "在新会话中显示 Warp 智能体更新日志"
        }
        "Show agent tips" => "显示智能体提示",
        "Show conversation history in tools panel" => "在工具面板中显示会话历史记录",
        "Show input hint text" => "显示输入提示文本",
        "Show model picker in prompt" => "在提示符中显示模型选择器",
        "Shows hint to use the \"Full Terminal Use\"-enabled agent in long running commands." => {
            "运行长时命令时，提示你使用已获完整终端使用权限的智能体。"
        }
        "Some of your permissions are managed by your workspace." => "你的部分权限由工作区管理。",
        "Steer at next turn" => "下一轮调整方向",
        "Suggested Code Banners" => "代码建议横幅",
        "Super (Left)" => "左 Super 键",
        "Super (Right)" => "右 Super 键",
        "SuperGrok subscription connected" => "已连接 SuperGrok 订阅",
        "SuperGrok subscription disconnected" => "已断开 SuperGrok 订阅连接",
        "Supervised" => "受监督",
        "The Agent chooses the safest path: acting on its own when confident, and asking for approval when uncertain." => {
            "智能体会选择最安全的方式，有把握时自行操作，不确定时请求批准。"
        }
        "The Warp Agent will always ask for permission before calling any MCP servers on this list." => {
            "Warp 智能体每次调用此列表中的 MCP 服务器前都会请求许可。"
        }
        "The agent will always ask for permission to interact with a running command." => {
            "智能体每次与运行中的命令交互前都会请求许可。"
        }
        "The agent will ask for permission the first time it needs to interact with a running command. After that, it will continue automatically for the rest of that command." => {
            "智能体首次与运行中的命令交互时会请求许可，获准后会自动继续，直到该命令结束。"
        }
        "Thinking" => "思考强度",
        "This is the {period} limit of AI {unit} for your account." => {
            "这是你账户{period}的 AI {unit}上限。"
        }
        "This model serves as the primary engine behind the Warp Agent. It powers most interactions and invokes other models for tasks like planning or code generation when necessary. Warp may automatically switch to alternate models based on model availability or for auxiliary tasks such as conversation summarization." => {
            "此模型负责 Warp 智能体的大部分交互，必要时会调用其他模型来制定计划或生成代码。Warp 可能会根据模型可用性或为生成会话摘要等辅助任务自动切换模型。"
        }
        "Toolbar layout" => "工具栏布局",
        "Type & as the first character to enter cloud handoff compose mode." => {
            "在开头输入 & 即可进入云端交接编辑模式。"
        }
        "Unable to load credentials" => "无法加载凭据",
        "Unknown" => "未知",
        "Unlimited" => "不限",
        "Untitled" => "未命名",
        "Upgrade" => "升级",
        "Upgrade to the Build plan" => "升级到 Build 套餐",
        "Use AWS Bedrock credentials" => "使用 AWS Bedrock 凭据",
        "Use Gemini Enterprise credentials" => "使用 Gemini Enterprise 凭据",
        "Use your own API keys from model providers for Warp Agent. API keys are used to make requests to your chosen model provider. Using auto models or models you do not have available API keys for will consume Warp credits." => {
            "为 Warp 智能体配置你自己的 API 密钥，以便向选择的模型提供商发送请求。使用自动选择的模型或没有可用 API 密钥的模型时会消耗 Warp 额度。"
        }
        "Voice Input" => "语音输入",
        "Voice input allows you to control Warp by speaking directly to your terminal (powered by " => {
            "通过语音输入直接对终端说话来控制 Warp（技术支持 "
        }
        "Warp Agent can add attribution to commit messages and pull requests it creates" => {
            "允许 Warp 智能体在其生成的提交说明和拉取请求中添加署名。"
        }
        "Warp couldn't create Gemini Enterprise credentials. Check your network connection and that you're signed in to Warp, then try again." => {
            "Warp 无法创建 Gemini Enterprise 凭据。请检查网络连接并确认已登录 Warp，然后重试。"
        }
        "Warp couldn't obtain credentials for the service account configured by your team admin. Ask them to verify the service account email, confirm the Warp workload identity has the Workload Identity User role on that service account, and ensure the IAM Service Account Credentials API is enabled." => {
            "Warp 无法获取团队管理员所配置的服务账户凭据。请联系管理员核对服务账户邮箱，确认 Warp 工作负载身份在此服务账户上具有 Workload Identity User 角色，且已启用 IAM Service Account Credentials API。"
        }
        "Warp credit fallback" => "出错时使用 Warp 额度",
        "Warp hasn't loaded your Gemini Enterprise credentials yet." => {
            "Warp 尚未加载你的 Gemini Enterprise 凭据。"
        }
        "Warp loads and sends local AWS CLI credentials for Bedrock-supported models." => {
            "对于 Bedrock 支持的模型，Warp 会加载并发送本地 AWS CLI 凭据。"
        }
        "Warp loads and sends local AWS CLI credentials for Bedrock-supported models. This setting is managed by your organization." => {
            "对于 Bedrock 支持的模型，Warp 会加载并发送本地 AWS CLI 凭据。此设置由你的组织管理。"
        }
        "Warp routes eligible requests through your workspace's Gemini Enterprise Google Cloud project." => {
            "Warp 通过工作区的 Gemini Enterprise Google Cloud 项目发送符合条件的请求。"
        }
        "Warp routes eligible requests through your workspace's Gemini Enterprise Google Cloud project. This setting is managed by your organization." => {
            "Warp 通过工作区的 Gemini Enterprise Google Cloud 项目发送符合条件的请求。此设置由你的组织管理。"
        }
        "Warp will not load Gemini Enterprise credentials until it's enabled by you or your team admin." => {
            "你或团队管理员启用 Gemini Enterprise 后，Warp 才会加载相应凭据。"
        }
        "Warp will not load your AWS CLI credentials until AWS Bedrock is enabled by you or your workspace admin" => {
            "你或工作区管理员启用 AWS Bedrock 后，Warp 才会加载你的 AWS CLI 凭据。"
        }
        "What happens when you submit a new prompt while the agent is still responding. You can override this per conversation using the auto-queue toggle." => {
            "设置智能体仍在回复时如何处理新输入。可使用自动排队开关单独调整每个会话的行为。"
        }
        "What happens when you submit a prompt while an agent is driving an agent-requested long-running command. Queued prompts are sent to the agent when the command finishes." => {
            "设置智能体正在控制其发起的长时命令时如何处理新输入。排队的内容会在命令结束后发送给智能体。"
        }
        "When enabled, agent requests may be routed to one of Warp's provided models in the event of an error. Warp will prioritize using your API keys over your Warp credits." => {
            "启用后，请求出错时，智能体可改用 Warp 提供的模型。Warp 会优先使用你的 API 密钥，其次才会消耗 Warp 额度。"
        }
        "When enabled, fast forward and auto-approve run denylisted commands without asking for confirmation." => {
            "启用后，快进和自动批准模式会直接执行拒绝列表中的命令，无需确认。"
        }
        "When enabled, the login command will run automatically when AWS Bedrock credentials expire." => {
            "启用后，AWS Bedrock 凭据过期时会自动运行登录命令。"
        }
        "When macOS is about to sleep, automatically moves the most recently focused running local Warp Agent conversation to Cloud Mode so it can keep working." => {
            "macOS 即将睡眠时，将最近聚焦且仍在运行的本地 Warp 智能体会话自动切换到云端模式，以便继续工作。"
        }
        "Windows (Left)" => "左 Windows 键",
        "Windows (Right)" => "右 Windows 键",
        "You added the \"{endpoint}\" custom endpoint, " => "你已添加自定义端点“{endpoint}”。",
        "You added your own {provider_name} API key, " => {
            "你已添加自己的 {provider_name} API 密钥。"
        }
        "You haven't added any MCP servers yet. Once you do, you'll be able to control how much autonomy the Warp Agent has when interacting with them. " => {
            "你尚未添加 MCP 服务器。添加后，你可以设置 Warp 智能体与这些服务器交互时的自主操作权限。"
        }
        "Your organization has provided an API key for {provider_name}. A key entered here takes precedence for {provider_name} requests." => {
            "你的组织已提供 {provider_name} 的 API 密钥。向 {provider_name} 发送请求时会优先使用你在此输入的密钥。"
        }
        "Your organization manages custom inference. Personal API keys and custom endpoints are currently disabled." => {
            "自定义推理由你的组织管理。个人 API 密钥和自定义端点当前已停用。"
        }
        "Your team admin needs to configure the Workload Identity Federation audience before Warp can load credentials." => {
            "团队管理员需要先配置工作负载身份联合的受众群体，Warp 才能加载凭据。"
        }
        "biweekly" => "每两周",
        "but your default model is currently set to {current_default}, which won't work without Warp credits. Would you like to change your default model?" => {
            "当前默认模型 {current_default} 需要 Warp 额度才能使用。要更改默认模型吗？"
        }
        "credits" => "额度",
        "e.g. ls .*" => "例如，ls .*",
        "e.g. rm .*" => "例如，rm .*",
        "e.g. ~/code-repos/repo" => "例如，~/code-repos/repo",
        "e.g., 128000" => "如 128000",
        "e.g., 8192" => "如 8192",
        "e.g., GLM-5" => "例如，GLM-5",
        "e.g., GLM-5-FP8" => "例如，GLM-5-FP8",
        "e.g., Zach's external models" => "例如，Zach 的外部模型",
        "e.g., sk-..." => "例如，sk-...",
        "learn more about MCPs." => "进一步了解 MCP。",
        "monthly" => "每月",
        "usage" => "用量",
        "weekly" => "每周",

        // ── Privacy, SSH and code indexing ──
        "AI Features must be enabled to use codebase indexing." => {
            "请先启用 AI 功能，再使用代码库索引。"
        }
        "Add all" => "全部添加",
        "Add regex" => "添加正则表达式",
        "Add regex pattern" => "添加正则表达式",
        "Added commands" => "已添加的命令",
        "Agent conversations are only stored locally on your machine, are lost upon logout, and cannot be shared. Note: conversation data for ambient agents are still stored in the cloud." => {
            "智能体会话仅保存在本机，退出登录后会丢失，且无法共享。后台智能体的会话数据仍会存储在云端。"
        }
        "Agent conversations can be shared with others and are retained when you log in on different devices. This data is only stored for product functionality, and Warp will not use it for analytics." => {
            "你可以与他人共享智能体会话，并在不同设备上登录后继续访问。Warp 仅为提供产品功能而存储这些数据，不会将其用于分析。"
        }
        "Always install" => "总是安装",
        "Always show secrets" => "始终显示敏感信息",
        "App analytics help us make the product better for you. We may collect certain console interactions to improve Warp's AI capabilities." => {
            "应用分析可帮助我们改进产品。我们可能会收集部分控制台交互数据，以改进 Warp 的 AI 功能。"
        }
        "App analytics help us make the product better for you. We only collect app usage metadata, never console input or output." => {
            "应用分析可帮助我们改进产品。我们只收集应用使用情况的元数据，不会收集控制台输入或输出。"
        }
        "Asterisks" => "星号",
        "At any time, you may choose to delete your Warp account permanently. You will no longer be able to use Warp." => {
            "你可以随时永久删除 Warp 账户。删除后，你将无法继续使用 Warp。"
        }
        "Attach to a live SSH ControlMaster you already have configured for the destination host instead of creating a Warp-owned one. Takes effect in new tabs." => {
            "复用你为目标主机配置的活动 SSH ControlMaster 连接，Warp 将不再创建单独的连接。此设置在新标签页中生效。"
        }
        "Available" => "可用",
        "Available for download" => "可下载",
        "Busy" => "忙碌",
        "Checking..." => "正在检查…",
        "Choose how secrets are visually presented in the block list while keeping them searchable. This setting only affects what you see in the block list." => {
            "选择敏感信息在命令块列表中的显示方式。此设置仅影响显示，仍可搜索这些信息。"
        }
        "Codebase Indexing" => "代码库索引",
        "Codebase indexing" => "代码库索引",
        "Codebase indexing is unavailable because {team_name} has disabled it." => {
            "{team_name} 已禁用代码库索引，当前无法使用此功能。"
        }
        "Codebase too large" => "代码库过大",
        "Configure whether Warp attempts to “Warpify” (add support for blocks, input modes, etc) certain shells. " => {
            "设置 Warp 是否尝试为指定的 Shell 启用 Warpify，以支持命令块、输入模式等功能。"
        }
        "Controls the installation behavior for Warp's SSH extension when a remote host doesn't have it installed." => {
            "设置远程主机尚未安装 Warp SSH 扩展时的安装方式。"
        }
        "Crash reports assist with debugging and stability improvements." => {
            "崩溃报告有助于排查问题并提高稳定性。"
        }
        "Custom secret redaction" => "自定义敏感信息脱敏",
        "Denylisted commands" => "拒绝列表中的命令",
        "Discovered {total_nodes} chunks" => "已发现 {total_nodes} 个代码片段",
        "Enterprise" => "企业",
        "Enterprise secret redaction cannot be modified." => "无法修改企业敏感信息脱敏规则。",
        "Failed" => "失败",
        "Help improve Warp" => "帮助改进 Warp",
        "INDEXING" => "索引",
        "Index limit reached" => "已达到索引上限",
        "Index new folders by default" => "默认索引新文件夹",
        "Indexing" => "正在索引",
        "Indexing..." => "正在索引…",
        "Initialization Settings" => "初始化设置",
        "Initialized / indexed folders" => "已初始化或已索引的文件夹",
        "Installed" => "已安装",
        "Installing..." => "正在安装…",
        "Invalid regex" => "正则表达式无效",
        "LSP SERVERS" => "语言服务器（LSP）",
        "Manage your data" => "管理你的数据",
        "Name (optional)" => "名称（可选）",
        "Never install" => "从不安装",
        "No enterprise regexes have been configured by your organization." => {
            "你的组织尚未配置企业正则表达式。"
        }
        "No folders have been initialized yet." => "尚未初始化任何文件夹。",
        "No index built" => "尚未构建索引",
        "No index created" => "尚未创建索引",
        "Not running" => "未运行",
        "Open project rules" => "打开项目规则",
        "Personal" => "个人",
        "Privacy policy" => "隐私政策",
        "Queued" => "已排队",
        "Read Warp's privacy policy" => "阅读 Warp 的隐私政策",
        "Read more about Warp's use of data" => "详细了解 Warp 如何使用数据",
        "Recommended" => "推荐",
        "Regex pattern" => "正则表达式",
        "Restart server" => "重启服务器",
        "Secret redaction" => "敏感信息脱敏",
        "Secret visual redaction mode" => "敏感信息显示方式",
        "Stale" => "已过期",
        "Stopped" => "已停止",
        "Strikethrough" => "删除线",
        "Subshells" => "子 Shell",
        "Subshells supported: bash, zsh, and fish." => "支持 bash、zsh 和 fish 子 Shell。",
        "Synced" => "已同步",
        "Syncing" => "正在同步",
        "Syncing..." => "正在同步…",
        "Team admins have disabled codebase indexing." => "团队管理员已禁用代码库索引。",
        "Team admins have enabled codebase indexing." => "团队管理员已启用代码库索引。",
        "This setting is managed by your organization." => "此设置由你的组织管理。",
        "To exclude specific files or directories from indexing, add them to the .warpindexingignore file in your repository directory. These files will still be accessible to AI features, but they won't be included in codebase embeddings." => {
            "若要从索引中排除特定文件或目录，请将其添加到仓库目录中的 .warpindexingignore 文件。AI 功能仍可访问这些文件，但它们不会纳入代码库向量索引。"
        }
        "Unavailable" => "不可用",
        "Use regex to define additional secrets or data you'd like to redact. This will take effect when the next command runs. You can use the inline (?i) flag as a prefix to your regex to make it case-insensitive." => {
            "使用正则表达式指定其他需要脱敏的密钥或数据。规则在下一条命令运行时生效。在表达式开头加上 (?i) 即可忽略大小写。"
        }
        "View logs" => "查看日志",
        "View network logging" => "查看网络日志",
        "Visit the data management page" => "前往数据管理页面",
        "Warp can automatically index code repositories as you navigate them, helping agents quickly understand context and provide solutions. Code is never stored on the server. If a codebase is unable to be indexed, Warp can still navigate your codebase and gain insights via grep and find tool calling." => {
            "浏览代码仓库时，Warp 可以自动建立索引，帮助智能体快速了解上下文并提供解决方案。服务器不会存储你的代码。即使无法建立索引，Warp 仍能通过 grep 和 find 工具浏览和分析代码库。"
        }
        "Warpify your interactive SSH sessions." => "为交互式 SSH 会话启用 Warpify。",
        "We've built a native console that allows you to view all communications from Warp to external servers to ensure you feel comfortable that your work is always kept safe." => {
            "你可以通过内置控制台查看 Warp 与外部服务器之间的所有通信，了解工作数据的安全情况。"
        }
        "When set to true, Warp will automatically index code repositories as you navigate them - helping agents quickly understand context and provide targeted solutions." => {
            "启用后，Warp 会在你浏览代码仓库时自动建立索引，帮助智能体快速了解上下文并提供有针对性的解决方案。"
        }
        "When this setting is enabled, Warp will scan blocks, the contents of Warp Drive objects, and Oz prompts for potential sensitive information and prevent saving or sending this data to any servers. You can customize this list via regexes." => {
            "启用后，Warp 会扫描命令块、Warp Drive 对象内容和 Oz 提示词，识别可能的敏感信息，防止将其保存到或发送至任何服务器。你可以用正则表达式自定义脱敏规则。"
        }
        "You have reached the maximum number of codebase indices for your plan. Delete existing indices to auto-index new codebases." => {
            "代码库索引数量已达到套餐上限。请删除已有索引，以便自动索引新代码库。"
        }
        "Your administrator has enabled zero data retention for your team. User generated content will never be collected." => {
            "管理员已为你的团队启用零数据保留，系统不会收集用户生成的内容。"
        }
        "command (supports regex)" => "命令（支持正则表达式）",
        "e.g. \"Google API Key\"" => "例如“Google API 密钥”",

        // ── MCP servers ──
        "1 rule" => "1 条规则",
        "Add" => "添加",
        "Add MCP servers to extend the Warp Agent's capabilities. MCP servers expose data sources or tools to agents through a standardized interface, essentially acting like plugins. Add a custom server, or use the presets to get started with popular servers. You can also find team servers that have been shared with you here. " => {
            "添加 MCP 服务器以扩展 Warp 智能体的能力。MCP 服务器类似于插件，通过标准接口向智能体提供数据源或工具。你可以添加自定义服务器、使用预设接入热门服务器，也可以在这里找到团队与你共享的服务器。"
        }
        "Authenticating..." => "正在验证身份…",
        "Auto-spawn servers from third-party agents" => "自动启动第三方智能体的 MCP 服务器",
        "Automatically detect and spawn MCP servers from globally-scoped third-party AI agent configuration files (e.g. in your home directory). Servers detected inside a repository are never spawned automatically and must be enabled individually in the \"Detected from\" sections below. " => {
            "自动检测并启动第三方 AI 智能体全局配置文件（例如主目录下的配置文件）中指定的 MCP 服务器。在仓库内检测到的服务器需在下方对应的“检测来源”分组中逐一启用。"
        }
        "Available to install" => "可安装",
        "Complexity-based routing" => "按复杂度路由",
        "Default:" => "默认：",
        "Detected from config file" => "来自配置文件",
        "Detected from {provider}" => "检测来源：{provider}",
        "Easy:" => "简单：",
        "Edit config" => "编辑配置",
        "Finish the current MCP install before opening another install link." => {
            "请完成当前 MCP 安装后再打开其他安装链接。"
        }
        "From another device" => "来自其他设备",
        "Hard:" => "困难：",
        "Learn more." => "了解更多。",
        "MCP Servers" => "MCP 服务器",
        "MCP server '{name}' cannot be installed from this link." => {
            "无法通过此链接安装 MCP 服务器“{name}”。"
        }
        "MCP server updated" => "MCP 服务器已更新",
        "Medium:" => "中等：",
        "My MCPs" => "我的 MCP 服务器",
        "No search results found" => "未找到相关结果",
        "No tools available" => "暂无可用工具",
        "Offline" => "离线",
        "Once you add a MCP server, it will be shown here." => "添加的 MCP 服务器将显示在这里。",
        "Other Agents" => "其他智能体",
        "Prompt-based routing" => "按提示词路由",
        "Search MCP Servers" => "搜索 MCP 服务器",
        "See supported providers." => "查看支持的提供商。",
        "Server update available" => "有可用的服务器更新",
        "Set up" => "设置",
        "Share server" => "共享服务器",
        "Shared by Warp and from other devices" => "由 Warp 和其他设备共享",
        "Shared by Warp and {name}" => "由 Warp 和 {name} 共享",
        "Shared by a team member" => "由团队成员共享",
        "Shared by: {creator}" => "共享者：{creator}",
        "Shared from Warp" => "由 Warp 共享",
        "Show logs" => "显示日志",
        "Shutting down..." => "正在关闭…",
        "Starting server..." => "正在启动服务器…",
        "Successfully logged out of MCP server" => "已退出 MCP 服务器的登录",
        "Successfully logged out of {name} MCP server" => "已退出 MCP 服务器 {name} 的登录",
        "Unknown MCP server '{name}'" => "未知的 MCP 服务器“{name}”",
        "{count} tools available" => "有 {count} 个可用工具",
        "{rule_count} rules" => "{rule_count} 条规则",

        // ── Cloud platform and shared blocks ──
        "+ Create API Key" => "+ 创建 API 密钥",
        "API key deleted" => "API 密钥已删除",
        "Are you sure you want to unshare this block?\n\nIt will no longer be accessible by link and will be permanently deleted from Warp servers." => {
            "确定要取消共享此命令块吗？\n\n取消后，共享链接将失效，Warp 服务器上的命令块也会被永久删除。"
        }
        "Authorize" => "授权",
        "Block was successfully unshared." => "已取消共享该命令块。",
        "Choose a locally set up project and we’ll help you set up an environment based on it" => {
            "选择一个已在本地配置好的项目，智能体将根据该项目帮你设置环境。"
        }
        "Choose how you’d like to set up your environment:" => "选择环境设置方式",
        "Copy link" => "复制链接",
        "Create a key to manage external access to Warp" => "创建密钥来管理对 Warp 的外部访问",
        "Create and manage API keys to allow cloud agents to access your Warp account.\nFor more information, visit the " => {
            "创建和管理 API 密钥，允许云智能体访问你的 Warp 账户。\n详情请参阅"
        }
        "Created" => "创建时间",
        "Deleting..." => "正在删除…",
        "Documentation." => "文档。",
        "Env ID:" => "环境 ID：",
        "Environment deleted successfully" => "环境已删除",
        "Environments define where your ambient agents run. Set one up in minutes via GitHub (recommended), Warp-assisted setup, or manual configuration." => {
            "环境决定了云智能体在哪里运行。通过 GitHub（推荐）、Warp 辅助设置或手动配置，只需几分钟即可创建环境。"
        }
        "Executed on:" => "执行时间：",
        "Expires at" => "过期时间",
        "Failed to load blocks. Please try again." => "加载命令块失败，请重试。",
        "Failed to share environment with team" => "无法与团队共享环境",
        "Failed to unshare block. Please try again." => "取消共享命令块失败，请重试。",
        "Get started" => "开始使用",
        "Getting blocks..." => "正在获取命令块…",
        "Image:" => "镜像：",
        "Key" => "密钥",
        "Last edited:" => "上次编辑：",
        "Last used" => "上次使用",
        "Last used:" => "上次使用：",
        "Last used: never" => "尚未使用",
        "Launch agent" => "启动智能体",
        "Link copied." => "链接已复制。",
        "Loading..." => "加载中…",
        "Name" => "名称",
        "New API key" => "新建 API 密钥",
        "New environment" => "新建环境",
        "No API Keys" => "暂无 API 密钥",
        "No API keys match your search" => "没有找到匹配的 API 密钥",
        "No environments match your search." => "没有找到匹配的环境。",
        "Quick setup" => "快速设置",
        "Repos:" => "仓库：",
        "Retry" => "重试",
        "Save your key" => "保存你的密钥",
        "Scope" => "适用范围",
        "Search API keys" => "搜索 API 密钥",
        "Search environments..." => "搜索环境…",
        "Select the GitHub repositories you’d like to work with and we’ll suggest a base image and config" => {
            "选择要使用的 GitHub 仓库，Warp 会推荐基础镜像和配置。"
        }
        "Setup commands:" => "初始化命令：",
        "Share" => "共享",
        "Shared by Warp and your team" => "由 Warp 和你的团队共享",
        "Successfully created environment" => "环境已创建",
        "Successfully shared environment" => "环境已共享",
        "Successfully updated environment" => "环境已更新",
        "Suggested" => "推荐",
        "Team" => "团队",
        "Unable to create environment: not logged in." => "请先登录再创建环境。",
        "Unable to save: environment no longer exists." => "环境已不存在，无法保存。",
        "Unable to share environment: environment is not yet synced." => "环境同步后即可共享。",
        "Unable to share environment: you are not currently on a team." => {
            "请先加入团队再共享环境。"
        }
        "Unshare" => "取消共享",
        "Unshare block" => "取消共享命令块",
        "Use the agent" => "使用智能体",
        "View my runs" => "查看我的运行记录",
        "You don't have any shared blocks yet." => "你还没有共享过命令块。",
        "You haven’t set up any environments yet." => "你还没有设置环境。",

        // ── Teams, billing and usage ──
        " for a higher team member limit." => "以提高团队人数上限。",
        " for an unlimited team member limit." => "以取消团队人数上限。",
        " for more credits and access to more models." => "，获得更多额度并使用更多模型。",
        " to purchase add-on credits." => "即可购买额外额度。",
        " to purchase usage." => "即可购买用量。",
        "/ {limit} remaining" => "/ {limit}（剩余）",
        "1 credit remaining" => "剩余 1 点额度",
        "1 member" => "1 名成员",
        "1 team member" => "1 名团队成员",
        "A to Z" => "按名称升序",
        "ADMIN" => "管理员",
        "Add-on credits" => "额外额度",
        "Add-on credits are purchased in prepaid packages that roll over each billing cycle and expire after one year. Once your included credits are used, add-on credits will be consumed." => {
            "额外额度按预付套餐购买，可结转到下个账单周期，有效期为一年。套餐内额度用尽后才会使用额外额度。"
        }
        "Add-on credits are purchased in prepaid packages that roll over each billing cycle and expire after one year. The more you purchase, the better the per-credit rate. Once your included credits are used, add-on credits will be consumed." => {
            "额外额度按预付套餐购买，可结转到下个账单周期，有效期为一年。购买越多，单价越低。套餐内额度用尽后才会使用额外额度。"
        }
        "Add-on usage" => "额外用量",
        "Add-ons" => "额外额度",
        "Allow Warp users with an @{domain} email to find and join the team." => {
            "允许使用 @{domain} 邮箱的 Warp 用户查找并加入团队。"
        }
        "Allow Warp users with the same email domain as you to find and join the team." => {
            "允许与你使用相同邮箱域名的 Warp 用户查找并加入团队。"
        }
        "Ask a team admin to enable overages for more AI usage." => {
            "请联系团队管理员启用超额使用，以获取更多 AI 用量。"
        }
        "Auto reload is disabled due to recent failed reload. Contact your team admin to update their payment method." => {
            "上次充值失败，自动充值已停用。请联系团队管理员更新付款方式。"
        }
        "Auto reload is disabled due to recent failed reload. Please update your payment method and try again." => {
            "上次充值失败，自动充值已停用。请更新付款方式后重试。"
        }
        "Auto reload is disabled, as the next reload would exceed your monthly spend limit. Increase your limit to use auto reload." => {
            "下次充值将超出每月支出上限，自动充值已停用。请提高上限以继续自动充值。"
        }
        "Auto-reload" => "自动充值",
        "Auto-reload disabled." => "已关闭自动充值。",
        "Auto-reload is enabled" => "已启用自动充值",
        "Auto-reload is paused because the next reload would exceed your monthly spend limit. Increase your limit to continue using auto-reload." => {
            "下次充值将超出每月支出上限，自动充值已暂停。请提高上限以继续自动充值。"
        }
        "Auto-reload is paused because the next reload would exceed your team’s monthly spend limit. Contact a team admin to increase it." => {
            "下次充值将超出团队每月支出上限，自动充值已暂停。请联系团队管理员提高上限。"
        }
        "Back" => "返回",
        "Balance" => "余额",
        "Base" => "基础额度",
        "Billing and Usage" => "账单与用量",
        "Browse teams" => "浏览团队",
        "Buy" => "购买",
        "Buy credits" => "购买额度",
        "Buy more" => "购买更多",
        "Buy usage" => "购买用量",
        "Buying…" => "正在购买…",
        "By discovery" => "通过团队发现功能加入",
        "Cancel invite" => "取消邀请",
        "Cloud agent trial" => "云智能体试用",
        "Cloud-only" => "仅限云端",
        "Combined" => "合计",
        "Contact Admin to request access" => "联系管理员申请访问权限",
        "Contact a team admin to enable add-on credits." => "请联系团队管理员启用额外额度。",
        "Contact a team admin to enable usage purchases." => "请联系团队管理员启用用量购买。",
        "Contact a team admin to grow the team." => "请联系团队管理员增加成员名额。",
        "Contact a team admin to purchase add-on credits." => "请联系团队管理员购买额外额度。",
        "Contact a team admin to purchase usage." => "请联系团队管理员购买用量。",
        "Contact a team admin to restore access." => "请联系团队管理员恢复访问。",
        "Contact an admin to join a team to gain access to more features." => {
            "请联系管理员加入团队，以使用更多功能。"
        }
        "Contact sales to grow your team." => "请联系销售团队增加成员名额。",
        "Contact support to restore access." => "请联系支持团队恢复访问。",
        "Contact your Account Executive for more add-on credits." => {
            "请联系客户经理获取更多额外额度。"
        }
        "Contact your Account Executive for more usage." => "请联系客户经理获取更多用量。",
        "Continue" => "继续",
        "Continue using premium models beyond your plan's limits. Usage is charged in $20 increments up to your spending limit, with any remaining balance charged on your scheduled billing date." => {
            "套餐用量耗尽后可继续使用高级模型。每累计 20 美元扣费一次，直至达到支出上限。剩余费用将在预定账单日收取。"
        }
        "Create a team" => "创建团队",
        "Delete team" => "删除团队",
        "Demote from admin" => "取消管理员身份",
        "Dollars" => "美元",
        "EXPIRED" => "已过期",
        "Early adopter" => "早期用户",
        "Enable premium model usage overages" => "允许高级模型超额使用",
        "Enter email addresses" => "输入邮箱地址",
        "Expires %b %d, %Y" => "%Y 年 %-m 月 %-d 日到期",
        "Failed to update workspace settings" => "更新工作区设置失败",
        "Free plan usage limits" => "免费套餐用量上限",
        "Included personal credits" => "套餐内个人额度",
        "Included personal usage" => "套餐内个人用量",
        "Included team credits" => "套餐内团队额度",
        "Included team usage" => "套餐内团队用量",
        "Invite by email" => "通过邮件邀请",
        "Join" => "加入",
        "Join an existing team within your company" => "加入公司已有的团队",
        "Join an existing workspace or team within your company" => "加入公司已有的工作区或团队",
        "Join teams in {workspace}" => "加入 {workspace} 中的团队",
        "Join this team and start collaborating on workflows, notebooks, and more." => {
            "加入此团队，开始协作使用工作流、笔记本等功能。"
        }
        "Joining…" => "正在加入…",
        "Kick off an agent task to view usage history here." => {
            "启动智能体任务后，即可在这里查看用量记录。"
        }
        "Last 30 days" => "最近 30 天",
        "Leave team" => "退出团队",
        "Manage plan" => "管理套餐",
        "Monthly overage spending limit" => "每月超额支出上限",
        "Monthly spend limit" => "每月支出上限",
        "Need more seats? " => "需要更多席位？",
        "New agent" => "新建智能体",
        "No usage history" => "暂无用量记录",
        "Not set" => "未设置",
        "OWNER" => "所有者",
        "One-time purchase" => "单次购买",
        "Open admin panel" => "打开管理面板",
        "Open the admin panel" => "打开管理面板",
        "Opening your browser to complete your purchase" => "正在打开浏览器以完成购买",
        "Or, join an existing team within your company" => "或加入公司已有的团队",
        "Or, join an existing workspace or team within your company" => {
            "或加入公司已有的工作区或团队"
        }
        "Other team members' usage across add-on, pay-as-you-go, and cloud-only credits." => {
            "其他团队成员使用的额外额度、按量付费用量和云端专用额度总计。"
        }
        "Overview" => "概览",
        "PAST DUE" => "已逾期",
        "PENDING" => "待接受",
        "Pay-as-you-go" => "按量付费",
        "Payment past due" => "付款已逾期",
        "Personal credits" => "个人额度",
        "Personal usage" => "个人用量",
        "Plan" => "套餐",
        "Plan usage limits" => "套餐用量上限",
        "Premium model usage overages are enabled" => "已允许高级模型超额使用",
        "Premium model usage overages are not enabled" => "未启用高级模型超额使用",
        "Promote to admin" => "设为管理员",
        "Purchased add-on credits are added to your team's shared credit pool." => {
            "购买的额外额度将计入团队共享额度。"
        }
        "Purchased add-on credits are shared across your team." => "团队成员共享已购买的额外额度。",
        "Purchased this month" => "本月已购",
        "Purchased usage is added to your team's shared pool." => "购买的用量将计入团队共享用量。",
        "Purchased usage is shared across your team." => "团队成员共享已购买的用量。",
        "Remove from team" => "从团队中移除",
        "Remove from workspace" => "从工作区中移除",
        "Resets %b %d at %-I:%M %p" => "%-m 月 %-d 日 %H:%M 重置",
        "Resets %b %d, %-I:%M %p" => "%-m 月 %-d 日 %H:%M 重置",
        "Restricted due to billing issue. Contact your team admin to update their payment method." => {
            "账单存在问题，请联系团队管理员更新付款方式。"
        }
        "Restricted due to billing issue. Update your payment method to purchase add-on credits." => {
            "账单存在问题，请更新付款方式后再购买额外额度。"
        }
        "Restricted due to billing issue. Update your payment method to purchase usage." => {
            "账单存在问题，请更新付款方式后再购买用量。"
        }
        "Select the unit for usage and spend amounts." => "选择用量和支出的显示单位。",
        "Send" => "发送",
        "Send email invitations to join the team. Separate addresses with commas. Invitations are valid for 7 days." => {
            "通过电子邮件邀请成员加入团队。多个邮箱地址请用英文逗号分隔。邀请有效期为 7 天。"
        }
        "Sets the monthly limit spent on add-on credits" => "设置每月购买额外额度的支出上限",
        "Sets the monthly limit spent on purchased usage" => "设置每月购买用量的支出上限",
        "Shared Notebooks" => "共享笔记本",
        "Shared Workflows" => "共享工作流",
        "Some of the provided email addresses are invalid, already invited, or members of the team." => {
            "部分邮箱地址无效、已收到邀请，或已是团队成员。"
        }
        "Sort by" => "排序方式",
        "Subscription unpaid" => "订阅尚未付款",
        "Successfully purchased add-on credits" => "已购买额外额度",
        "Successfully purchased usage" => "已购买用量",
        "Switch team" => "切换团队",
        "Switch to the Build plan" => "切换到 Build 套餐",
        "Team credits" => "团队额度",
        "Team invites have been restricted due to a past-due payment." => {
            "付款逾期，团队邀请功能已受限。"
        }
        "Team invites have been restricted due to an unpaid subscription." => {
            "订阅尚未付款，团队邀请功能已受限。"
        }
        "Team members" => "团队成员",
        "Team name" => "团队名称",
        "Team total" => "团队合计",
        "Team usage" => "团队用量",
        "Teams are groups in your workspace that share context around specific projects and workflows." => {
            "团队是工作区内的协作小组，成员可以共享特定项目和工作流的上下文。"
        }
        "There are currently no joinable teams." => "当前没有可加入的团队。",
        "This purchase would exceed your monthly limit. Increase your limit to continue." => {
            "本次购买将超出每月支出上限。请提高上限后再试。"
        }
        "This purchase would exceed your team’s monthly spend limit. Contact a team admin to increase it." => {
            "本次购买将超出团队每月支出上限。请联系团队管理员提高上限。"
        }
        "This user's account is disabled" => "此用户的账户已停用",
        "Total overages" => "超额用量合计",
        "Transfer ownership" => "转让所有权",
        "UNPAID" => "未付款",
        "Unable to enable auto-reload until pricing options load." => {
            "价格选项加载完成后才能启用自动充值。"
        }
        "Update billing" => "更新账单信息",
        "Update your payment information to restore access." => "请更新付款信息以恢复访问。",
        "Upgrade to Build" => "升级到 Build 套餐",
        "Upgrade to Business" => "升级到 Business 套餐",
        "Upgrade to Enterprise" => "升级到 Enterprise 套餐",
        "Upgrade to grow your team." => "升级套餐以增加成员名额。",
        "Usage History" => "用量历史",
        "Usage ascending" => "按用量升序",
        "Usage descending" => "按用量降序",
        "Usage rolls over each billing cycle and expires after one year. Once your included usage is depleted, any additional purchased usage will be consumed." => {
            "用量可结转到下个账单周期，有效期为一年。套餐内用量耗尽后，才会使用额外购买的用量。"
        }
        "View details on overage usage" => "查看超额用量详情",
        "Visit the admin panel" => "前往管理面板",
        "WORKSPACE ADMIN" => "工作区管理员",
        "WORKSPACE OWNER" => "工作区所有者",
        "When you create a team, you can collaborate on agent-driven development by sharing cloud agent runs, environments, automations, and artifacts. You can also create a shared knowledge store for teammates and agents alike." => {
            "创建团队后，成员可以共享云智能体的运行记录、环境、自动化任务和产物，协作开发。你还可以创建供团队成员和智能体共同使用的知识库。"
        }
        "Workspace credits" => "工作区额度",
        "Workspace usage" => "工作区用量",
        "You are offline." => "你当前处于离线状态。",
        "You've exceeded your member limit" => "已超出成员人数上限",
        "You've exceeded your plan's member limit. Existing team members keep their access, but you won't be able to add new members." => {
            "团队人数已超出套餐上限。现有成员可以继续使用，暂时无法添加新成员。"
        }
        "You've reached your plan's member limit." => "团队人数已达到套餐上限。",
        "Your admin has enabled auto-reload for add-on credits. When your team's add-on credit balance runs low, Warp will automatically purchase add-on credits and add them to your team's shared pool." => {
            "管理员已启用额外额度自动充值。团队剩余额度不足时，Warp 会自动购买额外额度并计入团队共享额度。"
        }
        "Your admin has enabled auto-reload. When your team's purchased usage runs low, Warp will automatically purchase more and add it to your team's shared pool." => {
            "管理员已启用自动充值。团队购买的用量不足时，Warp 会自动加购并计入团队共享用量。"
        }
        "Your new team name" => "新团队名称",
        "Your plan ({plan_display}) has a maximum capacity of {cap} members." => {
            "你的套餐（{plan_display}）最多支持 {cap} 名成员。"
        }
        "Your team cannot be deleted with an active subscription." => {
            "团队仍有有效订阅，无法删除。"
        }
        "Your team cannot be deleted with other team members." => "团队中还有其他成员，无法删除。",
        "Your team cannot be deleted with unused add-on credits." => {
            "团队还有未使用的额外额度，无法删除。"
        }
        "Your team is full" => "团队已满",
        "Z to A" => "按名称降序",
        "bring your own key" => "使用自己的 API 密钥",
        "remaining" => "剩余",
        "to manage and create new teams." => "管理或创建团队。",
        "to manage workspace settings and spend limits." => "管理工作区设置和支出上限。",
        "to see fine-grained credit attribution and set per-user spend limits." => {
            "查看详细额度用量并为各用户设置支出上限。"
        }
        "to see per-user credit attribution." => "查看各用户的额度用量。",
        "to see team-level credit usage." => "查看团队额度用量。",
        "to set per-user spend limits." => "为各用户设置支出上限。",
        "{amount} remaining" => "剩余 {amount}",
        "{count} credits remaining" => "剩余 {count} 点额度",
        "{count} members" => "{count} 名成员",
        "{count} team members" => "{count} 名团队成员",
        "{count} teammates" => "{count} 名成员",

        // ── Keyboard shortcuts ──
        "(Experimental) Toggle Classic Completions Mode" => "（实验性）切换经典补全模式",
        "Accept Autosuggestion" => "接受自动建议",
        "Accept Prompt Suggestion" => "接受提示词建议",
        "Activate Next Pane" => "切换到下一个窗格",
        "Activate Next Tab" => "切换到下一个标签页",
        "Activate Previous Pane" => "切换到上一个窗格",
        "Activate Previous Tab" => "切换到上一个标签页",
        "Add Current Folder as Project" => "将当前文件夹添加为项目",
        "Add Cursor Above" => "在上方添加光标",
        "Add Cursor Below" => "在下方添加光标",
        "Add Selection for Next Occurrence" => "将下一个匹配项加入选区",
        "Alternate Terminal Paste" => "使用备用快捷键粘贴到终端",
        "Ask Warp AI" => "询问 Warp AI",
        "Ask Warp AI About Last Block" => "向 Warp AI 询问上一个命令块",
        "Ask Warp AI About Selection" => "向 Warp AI 询问所选内容",
        "Attach File to Agent Conversation" => "将文件附加到智能体会话",
        "Attach Selected Block as Agent Context" => "将选中的命令块添加为智能体上下文",
        "Attach Selected Text as Agent Context" => "将选中的文本添加为智能体上下文",
        "Backward Tabulation Within an Executing Command" => "在执行中的命令内退到上一个制表位",
        "Bookmark Selected Block" => "为所选命令块添加书签",
        "Cancel Active Process" => "中止当前进程",
        "Check for Updates" => "检查更新",
        "Clear Blocks" => "清空命令块",
        "Clear Command Editor" => "清空命令编辑器",
        "Clear Screen" => "清屏",
        "Clear Selected Lines" => "清空所选行",
        "Clear and Reset AI Context Menu Query" => "清空并重置 AI 上下文菜单的搜索内容",
        "Close All Tabs" => "关闭所有标签页",
        "Close Current Session" => "关闭当前会话",
        "Close Focused Panel" => "关闭当前面板",
        "Close Other Tabs" => "关闭其他标签页",
        "Close Saved Tabs" => "关闭已保存的标签页",
        "Close Tabs Below" => "关闭下方标签页",
        "Close Tabs to the Right" => "关闭右侧标签页",
        "Close the Current Tab" => "关闭当前标签页",
        "Command Search" => "命令搜索",
        "Copy Access Token to Clipboard" => "将访问令牌复制到剪贴板",
        "Copy Command" => "复制命令",
        "Copy Command Output" => "复制命令输出",
        "Copy Command and Output" => "复制命令及输出",
        "Copy Current Path" => "复制当前路径",
        "Copy Git Branch" => "复制 Git 分支名",
        "Copy Rich-Text Buffer" => "复制富文本缓冲区内容",
        "Copy Rich-Text Selection" => "复制所选富文本",
        "Copy Text or Cancel Active Process" => "复制文本或中止当前进程",
        "Copy and Clear Selected Lines" => "复制并清空所选行",
        "Crash the App (For Testing Sentry-Cocoa)" => "使应用崩溃（测试 Sentry Cocoa）",
        "Crash the App (For Testing Sentry-Native)" => "使应用崩溃（测试 Sentry Native）",
        "Create New Personal Environment Variables" => "新建个人环境变量",
        "Create New Project" => "新建项目",
        "Create New Tab" => "新建标签页",
        "Create New Tab Group" => "新建标签页组",
        "Create New Team Environment Variables" => "新建团队环境变量",
        "Create New Window" => "新建窗口",
        "Create Tab Group From Active or Selected Tab(s)" => "将当前或选中的标签页创建为一组",
        "Create a New Personal Folder" => "新建个人文件夹",
        "Create a New Personal Notebook" => "新建个人笔记本",
        "Create a New Personal Prompt" => "新建个人提示词",
        "Create a New Personal Workflow" => "新建个人工作流",
        "Create a New Team Folder" => "新建团队文件夹",
        "Create a New Team Notebook" => "新建团队笔记本",
        "Create a New Team Prompt" => "新建团队提示词",
        "Create a New Team Workflow" => "新建团队工作流",
        "Create or Edit Link" => "创建或编辑链接",
        "Cursor at Buffer End" => "将光标移到缓冲区末尾",
        "Cursor at Buffer Start" => "将光标移到缓冲区开头",
        "Cut All Left" => "剪切到行首",
        "Cut All Right" => "剪切到行尾",
        "Cut Word Left" => "剪切左侧单词",
        "Cut Word Right" => "剪切右侧单词",
        "Cycle Current Tab Color" => "循环切换当前标签页颜色",
        "Cycle to Next Orchestration Session" => "切换到下一个编排会话",
        "Cycle to Previous Orchestration Session" => "切换到上一个编排会话",
        "De-Select Shell Commands" => "取消选择 Shell 命令",
        "Decrease Font Size" => "减小字号",
        "Decrease Notebook Font Size" => "减小笔记本字号",
        "Decrease Zoom Level" => "缩小界面",
        "Delete All Left" => "删除到行首",
        "Delete All Right" => "删除到行尾",
        "Delete Word Left" => "删除左侧单词",
        "Delete Word Left Within an Executing Command" => "在执行中的命令内删除左侧单词",
        "Delete Word Right" => "删除右侧单词",
        "Delete to Line End Within an Executing Command" => "在执行中的命令内删除到行尾",
        "Delete to Line Start Within an Executing Command" => "在执行中的命令内删除到行首",
        "Edit Code Diff" => "编辑代码差异",
        "Edit Prompt" => "编辑提示符",
        "Edit Requested Command" => "编辑智能体请求执行的命令",
        "End" => "移到行尾",
        "Exit Vim Insert Mode" => "退出 Vim 插入模式",
        "Expand Selected Blocks Above" => "向上扩选命令块",
        "Expand Selected Blocks Below" => "向下扩选命令块",
        "Export All Warp Drive Objects" => "导出所有 Warp Drive 对象",
        "External Directory Search" => "使用外部工具搜索目录",
        "External File Search" => "使用外部工具搜索文件",
        "Find Within Selected Block" => "在所选命令块中查找",
        "Find in Code Editor" => "在代码编辑器中查找",
        "Find in Notebook" => "在笔记本中查找",
        "Find in Terminal" => "在终端中查找",
        "Find the Next Occurrence of Your Search Query" => "查找下一个匹配项",
        "Find the Previous Occurrence of Your Search Query" => "查找上一个匹配项",
        "Focus Next Match" => "聚焦下一个匹配项",
        "Focus Previous Match" => "聚焦上一个匹配项",
        "Focus Terminal Input" => "聚焦终端输入框",
        "Focus Terminal Input From File" => "将焦点从文件移到终端输入框",
        "Focus Terminal Input From Notebook" => "将焦点从笔记本移到终端输入框",
        "Focus Terminal Input From Warp AI" => "将焦点从 Warp AI 移到终端输入框",
        "Fold" => "折叠",
        "Fold Selected Ranges" => "折叠所选区域",
        "Go to Line" => "跳转到指定行",
        "History Search" => "搜索历史记录",
        "Home" => "移到行首",
        "Import External Settings" => "导入外部设置",
        "Import To Personal Drive" => "导入到个人 Warp Drive",
        "Import To Team Drive" => "导入到团队 Warp Drive",
        "Increase Font Size" => "增大字号",
        "Increase Notebook Font Size" => "增大笔记本字号",
        "Increase Zoom Level" => "放大界面",
        "Initiate Project for Warp" => "为 Warp 初始化项目",
        "Insert Command Correction" => "插入纠正后的命令",
        "Insert Last Word of Previous Command" => "插入上一条命令的最后一个单词",
        "Insert Newline" => "插入换行符",
        "Insert Non-Expanding Space" => "插入不触发别名展开的空格",
        "Inspect Command" => "检查命令",
        "Install Oz CLI Globally for Use Outside of Warp" => "全局安装 Oz CLI，供 Warp 外部使用",
        "Install Update and Relaunch" => "安装更新并重启",
        "Install Warp Control CLI Globally for Use Outside of Warp" => {
            "全局安装 Warp Control CLI，供 Warp 外部使用"
        }
        "Join Our Slack Community (Opens External Link)" => "加入我们的 Slack 社区（打开外部链接）",
        "Jump to Latest Agent Message" => "跳转到最新的智能体消息",
        "Jump to Latest Agent Task" => "跳转到最新的智能体任务",
        "Launch Configuration Palette" => "启动配置面板",
        "Left Panel: Agent Conversations" => "在左侧面板打开智能体会话",
        "Left Panel: Global Search" => "在左侧面板打开全局搜索",
        "Left Panel: Project Explorer" => "在左侧面板打开项目浏览器",
        "Left Panel: Warp Drive" => "在左侧面板打开 Warp Drive",
        "Load Agent Mode Conversation (From Debug Link in Clipboard)" => {
            "从剪贴板中的调试链接加载智能体会话"
        }
        "Log Editor State" => "记录编辑器状态",
        "Log Out" => "登出",
        "Move Backward One Subword" => "后移一个子词",
        "Move Backward One Word" => "后移一个单词",
        "Move Cursor Down" => "向下移动光标",
        "Move Cursor End Within an Executing Command" => "在执行中的命令内将光标移到行尾",
        "Move Cursor Home Within an Executing Command" => "在执行中的命令内将光标移到行首",
        "Move Cursor Left" => "向左移动光标",
        "Move Cursor One Word to the Left Within an Executing Command" => {
            "在执行中的命令内将光标左移一个单词"
        }
        "Move Cursor One Word to the Right Within an Executing Command" => {
            "在执行中的命令内将光标右移一个单词"
        }
        "Move Cursor Right" => "向右移动光标",
        "Move Cursor Up" => "向上移动光标",
        "Move Cursor to the Bottom" => "将光标移到底部",
        "Move Cursor to the Top" => "将光标移到顶部",
        "Move Forward One Subword" => "前移一个子词",
        "Move Forward One Word" => "前移一个单词",
        "Move Tab Down" => "向下移动标签页",
        "Move Tab Left" => "向左移动标签页",
        "Move Tab Right" => "向右移动标签页",
        "Move Tab Up" => "向上移动标签页",
        "Move to End of Line" => "移到行尾",
        "Move to End of Paragraph" => "移到段尾",
        "Move to Line End" => "移到行尾",
        "Move to Line Start" => "移到行首",
        "Move to Start of Line" => "移到行首",
        "Move to Start of Paragraph" => "移到段首",
        "Move to the End of the Buffer" => "移到缓冲区末尾",
        "Move to the End of the Paragraph" => "移到段落末尾",
        "Move to the Start of the Buffer" => "移到缓冲区开头",
        "Move to the Start of the Paragraph" => "移到段落开头",
        "New Agent Conversation" => "新建智能体会话",
        "New Agent Pane" => "新建智能体窗格",
        "New Cloud Agent Tab" => "新建云智能体标签页",
        "New File" => "新建文件",
        "Open AI Command Suggestions" => "打开 AI 命令建议",
        "Open AI Rules" => "打开 AI 规则",
        "Open Block Context Menu" => "打开命令块上下文菜单",
        "Open Completions Menu" => "打开补全菜单",
        "Open Global Search" => "打开全局搜索",
        "Open Keybindings Editor" => "打开快捷键编辑器",
        "Open Left Panel" => "打开左侧面板",
        "Open MCP Servers" => "打开 MCP 服务器",
        "Open Repository" => "打开仓库",
        "Open Settings" => "打开设置",
        "Open Settings File" => "打开设置文件",
        "Open Settings: AI" => "打开 AI 设置",
        "Open Settings: About" => "打开“关于”页面",
        "Open Settings: Account" => "打开账户设置",
        "Open Settings: Appearance" => "打开外观设置",
        "Open Settings: Billing and Usage" => "打开账单与用量设置",
        "Open Settings: Code" => "打开代码设置",
        "Open Settings: Environments" => "打开环境设置",
        "Open Settings: Features" => "打开功能设置",
        "Open Settings: Keyboard Shortcuts" => "打开键盘快捷键设置",
        "Open Settings: MCP Servers" => "打开 MCP 服务器设置",
        "Open Settings: Privacy" => "打开隐私设置",
        "Open Settings: Shared Blocks" => "打开共享命令块设置",
        "Open Settings: Teams" => "打开团队设置",
        "Open Settings: Warpify" => "打开 Warpify 设置",
        "Open Tab Configs Menu" => "打开标签页配置菜单",
        "Open Theme Picker" => "打开主题选择器",
        "Open View Tree Debugger" => "打开视图树调试器",
        "Pin Current Tab" => "固定当前标签页",
        "Pin Current Tab Group" => "固定当前标签页组",
        "Quit Warp" => "退出 Warp",
        "Reinput Selected Commands" => "重新输入所选命令",
        "Reinput Selected Commands as Root" => "以 root 身份重新输入所选命令",
        "Reload File" => "重新加载文件",
        "Remove Active or Selected Tab(s) From Group" => "将当前或选中的标签页移出分组",
        "Remove the Previous Character" => "删除前一个字符",
        "Rename the Current Pane" => "重命名当前窗格",
        "Rename the Current Tab" => "重命名当前标签页",
        "Reopen Closed Session" => "重新打开已关闭的会话",
        "Reset Font Size to Default" => "恢复默认字号",
        "Reset Notebook Font Size" => "恢复笔记本默认字号",
        "Reset Zoom Level to Default" => "恢复默认缩放级别",
        "Resize Pane > Move Divider Down" => "向下移动分隔线以调整窗格大小",
        "Resize Pane > Move Divider Left" => "向左移动分隔线以调整窗格大小",
        "Resize Pane > Move Divider Right" => "向右移动分隔线以调整窗格大小",
        "Resize Pane > Move Divider Up" => "向上移动分隔线以调整窗格大小",
        "Restart Warp AI" => "重启 Warp AI",
        "Run Selected Commands" => "运行所选命令",
        "Sample Process" => "对进程采样",
        "Save All Unsaved Files in Code Review" => "保存代码审查中所有未保存的文件",
        "Save File" => "保存文件",
        "Save File As" => "文件另存为",
        "Save New Launch Configuration" => "保存新的启动配置",
        "Save Workflow" => "保存工作流",
        "Scroll Down Half a Page (Vim)" => "向下滚动半页（Vim）",
        "Scroll Terminal Output Down One Line" => "向下滚动一行终端输出",
        "Scroll Terminal Output Down One Page" => "向下滚动一页终端输出",
        "Scroll Terminal Output Up One Line" => "向上滚动一行终端输出",
        "Scroll Terminal Output Up One Page" => "向上滚动一页终端输出",
        "Scroll Up Half a Page (Vim)" => "向上滚动半页（Vim）",
        "Scroll to Bottom of Selected Block" => "滚动到所选命令块底部",
        "Scroll to Top of Selected Block" => "滚动到所选命令块顶部",
        "Search Warp Drive" => "搜索 Warp Drive",
        "Select All Blocks" => "选择所有命令块",
        "Select Down" => "向下扩选",
        "Select Next Block" => "选择下一个命令块",
        "Select Next Command" => "选择下一条命令",
        "Select One Character to the Left" => "向左选择一个字符",
        "Select One Character to the Right" => "向右选择一个字符",
        "Select One Subword to the Left" => "向左选择一个子词",
        "Select One Subword to the Right" => "向右选择一个子词",
        "Select One Word to the Left" => "向左选择一个单词",
        "Select One Word to the Right" => "向右选择一个单词",
        "Select Previous Block" => "选择上一个命令块",
        "Select Previous Command" => "选择上一条命令",
        "Select Shell Command at Cursor" => "选择光标处的 Shell 命令",
        "Select To Line End" => "选至行尾",
        "Select To Line Start" => "选至行首",
        "Select Up" => "向上扩选",
        "Select and Move to the Bottom" => "选至底部",
        "Select and Move to the Top" => "选至顶部",
        "Select the Closest Bookmark Down" => "选择下方最近的书签",
        "Select the Closest Bookmark Up" => "选择上方最近的书签",
        "Select to End of Line" => "选至行尾",
        "Select to End of Paragraph" => "选至段尾",
        "Select to Start of Line" => "选至行首",
        "Select to Start of Paragraph" => "选至段首",
        "Send Feedback (Opens External Link)" => "发送反馈（打开外部链接）",
        "Set Input Mode to Agent Mode" => "切换到智能体输入模式",
        "Set Input Mode to Terminal Mode" => "切换到终端输入模式",
        "Share Current Session" => "共享当前会话",
        "Share Pane" => "共享窗格",
        "Share Selected Block" => "共享所选命令块",
        "Show Find Bar in Code Review" => "在代码审查中显示查找栏",
        "Show Warp Network Log" => "显示 Warp 网络日志",
        "Split Pane Down" => "向下拆分窗格",
        "Split Pane Left" => "向左拆分窗格",
        "Split Pane Right" => "向右拆分窗格",
        "Split Pane Up" => "向上拆分窗格",
        "Stop Sharing Current Session" => "停止共享当前会话",
        "Stop Synchronizing Any Panes" => "停止同步所有窗格",
        "Switch Focus to Left Panel" => "将焦点移到左侧面板",
        "Switch Focus to Right Panel" => "将焦点移到右侧面板",
        "Switch Panes Down" => "切换到下方窗格",
        "Switch Panes Left" => "切换到左侧窗格",
        "Switch Panes Right" => "切换到右侧窗格",
        "Switch Panes Up" => "切换到上方窗格",
        "Switch to 1st Tab" => "切换到第 1 个标签页",
        "Switch to 2nd Tab" => "切换到第 2 个标签页",
        "Switch to 3rd Tab" => "切换到第 3 个标签页",
        "Switch to 4th Tab" => "切换到第 4 个标签页",
        "Switch to 5th Tab" => "切换到第 5 个标签页",
        "Switch to 6th Tab" => "切换到第 6 个标签页",
        "Switch to 7th Tab" => "切换到第 7 个标签页",
        "Switch to 8th Tab" => "切换到第 8 个标签页",
        "Switch to Last Tab" => "切换到最后一个标签页",
        "Take Control of Running Command" => "接管正在运行的命令",
        "Terminal Session" => "终端会话",
        "Toggle Agent Conversation List View" => "显示或隐藏智能体会话列表",
        "Toggle Auto-Execute Mode" => "切换自动执行模式",
        "Toggle Block Filter on Selected or Last Block" => "切换所选或最后一个命令块的筛选器",
        "Toggle CLI Agent Rich Input" => "显示或隐藏 CLI 智能体富输入框",
        "Toggle Case-Sensitive Search" => "切换搜索时是否区分大小写",
        "Toggle Code Review" => "显示或隐藏代码审查面板",
        "Toggle Command Palette" => "显示或隐藏命令面板",
        "Toggle Comment" => "切换注释",
        "Toggle Conversation Details Panel" => "显示或隐藏会话详情面板",
        "Toggle File Navigation in Code Review" => "在代码审查中显示或隐藏文件导航",
        "Toggle Files Palette" => "显示或隐藏文件面板",
        "Toggle Fullscreen" => "切换全屏模式",
        "Toggle Hidden Files in Project Explorer" => "切换项目浏览器中的隐藏文件显示",
        "Toggle Hide CLI Responses" => "显示或隐藏 CLI 回复",
        "Toggle Inline Code Styling" => "切换行内代码格式",
        "Toggle Keyboard Shortcuts" => "显示或隐藏键盘快捷键",
        "Toggle Markdown Rendered/Raw View" => "切换 Markdown 预览与源码视图",
        "Toggle Maximize Active Pane" => "切换当前窗格最大化状态",
        "Toggle Maximize Code Review Panel" => "切换代码审查面板最大化状态",
        "Toggle Navigation Palette" => "显示或隐藏导航面板",
        "Toggle Notification Mailbox" => "显示或隐藏通知收件箱",
        "Toggle PTY Recording for Session" => "切换当前会话的 PTY 录制",
        "Toggle Project Explorer" => "显示或隐藏项目浏览器",
        "Toggle Queue Next Prompt" => "切换是否将下一条提示词加入队列",
        "Toggle Regular Expression Search" => "切换正则表达式搜索",
        "Toggle Resource Center" => "显示或隐藏资源中心",
        "Toggle Rich-Text Debug Mode" => "切换富文本调试模式",
        "Toggle Sticky Command Header" => "切换固定命令头",
        "Toggle Sticky Command Header in Active Pane" => "切换当前窗格的固定命令头",
        "Toggle Strikethrough Styling" => "切换删除线格式",
        "Toggle Synchronizing All Panes in All Tabs" => "切换所有标签页中的窗格同步",
        "Toggle Synchronizing All Panes in Current Tab" => "切换当前标签页中的窗格同步",
        "Toggle Team Workflows Modal" => "显示或隐藏团队工作流对话框",
        "Toggle Underline Styling" => "切换下划线格式",
        "Toggle Vertical Tabs Panel" => "显示或隐藏竖排标签页面板",
        "Toggle Warp AI" => "显示或隐藏 Warp AI",
        "Toggle Warp Drive" => "显示或隐藏 Warp Drive",
        "Toggle the Agent Management View" => "显示或隐藏智能体管理视图",
        "Trigger Auto Detection" => "触发自动检测",
        "Trigger a Panic (For Testing Sentry-Rust)" => "触发 panic（测试 Sentry Rust）",
        "Turn Notifications Off" => "关闭通知",
        "Turn Notifications On" => "开启通知",
        "Undo Global Oz CLI Installation (Oz Will Still Work Within Warp)" => {
            "卸载全局 Oz CLI（仍可在 Warp 内使用 oz）"
        }
        "Undo Global Warp Control CLI Installation (Warpctrl Will Still Work Within Warp)" => {
            "卸载全局 Warp Control CLI（仍可在 Warp 内使用 warpctrl）"
        }
        "Unfold" => "展开",
        "Unpin Current Tab" => "取消固定当前标签页",
        "Unpin Current Tab Group" => "取消固定当前标签页组",
        "View Latest Changelog" => "查看最新更新日志",
        "View Privacy Policy (Opens External Link)" => "查看隐私政策（打开外部链接）",
        "View User Docs (Opens External Link)" => "查看用户文档（打开外部链接）",
        "View Warp Logs" => "查看 Warp 日志",
        "Warpify Subshell" => "为子 Shell 启用 Warp 集成",
        "Write Current Codebase Index Snapshot" => "保存当前代码库的索引快照",
        "Write Heap Profile to Disk" => "将堆分析结果写入磁盘",
        "[Debug] Enter Onboarding State" => "[调试] 进入新手引导状态",
        "[Debug] Generate Codebase Index" => "[调试] 生成代码库索引",
        "[Debug] Install OpenCode Warp Plugin" => "[调试] 安装 OpenCode 的 Warp 插件",
        "[Debug] Log Review Comment Send Status for Active Tab" => {
            "[调试] 记录当前标签页审查评论的发送状态"
        }
        "[Debug] Onboarding Callout: Modality - No Project" => {
            "[调试] 新手引导提示（模式选择，无项目）"
        }
        "[Debug] Onboarding Callout: Modality - Project" => "[调试] 新手引导提示（模式选择，项目）",
        "[Debug] Onboarding Callout: Modality - Terminal" => {
            "[调试] 新手引导提示（模式选择，终端）"
        }
        "[Debug] Onboarding Callout: WarpInput - No Project" => {
            "[调试] 新手引导提示（Warp 输入，无项目）"
        }
        "[Debug] Onboarding Callout: WarpInput - Project" => {
            "[调试] 新手引导提示（Warp 输入，项目）"
        }
        "[Debug] Open Auto-Handoff Sleep Modal" => "[调试] 打开睡眠前自动交接对话框",
        "[Debug] Open Build Plan Migration Modal" => "[调试] 打开 Build 套餐迁移对话框",
        "[Debug] Open ChatGPT Plan Modal" => "[调试] 打开 ChatGPT 套餐对话框",
        "[Debug] Open Feature Intro Modal" => "[调试] 打开功能介绍对话框",
        "[Debug] Open Free AI Removal Modal" => "[调试] 打开免费 AI 停用对话框",
        "[Debug] Open OpenWarp Launch Modal" => "[调试] 打开 OpenWarp 发布对话框",
        "[Debug] Open Orchestration Launch Modal" => "[调试] 打开编排功能发布对话框",
        "[Debug] Open Oz Launch Modal" => "[调试] 打开 Oz 发布对话框",
        "[Debug] Open Session Config Modal" => "[调试] 打开会话配置对话框",
        "[Debug] Open Warp Agent CLI Launch Modal" => "[调试] 打开 Warp Agent CLI 发布对话框",
        "[Debug] Reset Auto-Handoff Sleep Modal State" => "[调试] 重置睡眠前自动交接对话框状态",
        "[Debug] Reset Build Plan Migration Modal State" => "[调试] 重置 Build 套餐迁移对话框状态",
        "[Debug] Reset ChatGPT Plan Modal State" => "[调试] 重置 ChatGPT 套餐对话框状态",
        "[Debug] Reset Feature Intro Modal State" => "[调试] 重置功能介绍对话框状态",
        "[Debug] Reset Free AI Removal Modal State" => "[调试] 重置免费 AI 停用对话框状态",
        "[Debug] Reset OpenWarp Launch Modal State" => "[调试] 重置 OpenWarp 发布对话框状态",
        "[Debug] Reset Orchestration Launch Modal State" => "[调试] 重置编排功能发布对话框状态",
        "[Debug] Reset Oz Launch Modal State" => "[调试] 重置 Oz 发布对话框状态",
        "[Debug] Reset Warp Agent CLI Launch Modal State" => {
            "[调试] 重置 Warp Agent CLI 发布对话框状态"
        }
        "[Debug] Start HOA Onboarding Flow" => "[调试] 启动 HOA 新手引导",
        "[Debug] Trigger Auto-Handoff to Cloud" => "[调试] 触发自动交接到云端",
        "[Debug] Un-Dismiss AWS Login Banner" => "[调试] 重新显示 AWS 登录横幅",
        "[Debug] Use Local OpenCode Warp Plugin (Testing Only)" => {
            "[调试] 使用本地 OpenCode Warp 插件（仅供测试）"
        }
        "[a11y] Set Concise Accessibility Announcements" => "[辅助功能] 使用简短播报",
        "[a11y] Set Verbose Accessibility Announcements" => "[辅助功能] 使用详细播报",

        _ => return None,
    })
}
