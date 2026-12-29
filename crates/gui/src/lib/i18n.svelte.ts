export type Locale = 'en' | 'zh';

export const LOCALE_STORAGE_KEY = 'cove.locale';

const en = {
  'titlebar.minimize': 'Minimize',
  'titlebar.maximize': 'Maximize',
  'titlebar.restore': 'Restore',
  'titlebar.close': 'Close',

  'app.loadError': 'Could not load workspace',
  'app.retry': 'Try again',
  'app.loading': 'Loading workspace',

  'nav.primary': 'Primary',
  'nav.overview': 'Overview',
  'nav.profiles': 'Profiles',
  'nav.products': 'Products',
  'nav.settings': 'Settings',

  'common.cancel': 'Cancel',
  'common.close': 'Close',
  'common.working': 'Working…',
  'common.copy': 'Copy',
  'common.copied': 'Copied to clipboard',
  'common.copyFailed': 'Could not copy to clipboard',
  'common.dismiss': 'Dismiss notification',
  'common.done': 'Done',

  'settings.title': 'Settings',
  'settings.subtitle': 'Appearance, language and configuration.',
  'settings.appearance': 'Appearance',
  'settings.theme': 'Theme',
  'settings.themeHint': 'Warm paper light or calm dark.',
  'settings.light': 'Light',
  'settings.dark': 'Dark',
  'settings.language': 'Language',
  'settings.languageHint': 'Applied immediately across the whole app.',
  'settings.configuration': 'Configuration',
  'settings.configFile': 'Config file',
  'settings.configFileHint': 'Shared with the Cove CLI. Profiles and directory bindings are stored here.',
  'settings.workspace': 'Current directory',
  'settings.workspaceHint': 'The directory whose profile is resolved on the Overview page.',
  'settings.copyConfigPath': 'Copy config file path',
  'settings.copyWorkspace': 'Copy current directory path',

  'product.claudeCode.blurb': 'Anthropic terminal agent',
  'product.codex.blurb': 'OpenAI coding agent',
  'product.opencode.blurb': 'Open-source coding agent',
  'product.qoder.blurb': 'Agentic IDE',
  'product.antigravity.blurb': 'Agent-first IDE',

  'overview.eyebrow': 'WORKSPACE',
  'overview.title': 'Overview',
  'overview.lede': 'Each directory carries its own profile into every agent.',
  'overview.currentProfile': 'CURRENT PROFILE',
  'overview.bound': 'bound',
  'overview.provider': 'PROVIDER',
  'overview.mcpServers': 'MCP SERVERS',
  'overview.skills': 'SKILLS',
  'overview.model': 'MODEL',
  'overview.defaultProvider': 'default',
  'overview.noProfileTitle': 'No profile is bound to this directory.',
  'overview.noProfileHintPrefix': 'Choose a profile for this directory, or run',
  'overview.noProfileHintSuffix': '.',
  'overview.noProfileHintEmpty': 'Create a profile first, then bind this directory to it.',
  'overview.bindDirectory': 'Bind directory',
  'overview.createProfile': 'Create a profile',
  'overview.products': 'Products',
  'overview.nativeConfigs': 'Native configs',
  'overview.bindings': 'Bindings',
  'overview.directories.one': '{count} DIRECTORY',
  'overview.directories.other': '{count} DIRECTORIES',
  'overview.thisDirectory': 'this directory',
  'overview.unbindTitle': 'Unbind directory',
  'overview.unbindAria': 'Unbind {path}',
  'overview.unbind': 'Unbind',
  'overview.unbinding': 'Unbinding…',
  'overview.unbindConfirmTitle': 'Unbind directory?',
  'overview.unbindConfirmMessage': '{path} will no longer resolve profile “{profile}”.',
  'overview.unbindConfirmDetail':
    'Files already written by previous applies are not changed. You can bind the directory again at any time.',
  'overview.unbound': 'Unbound {path}',
  'overview.noBindings': 'No directories bound yet.',
  'overview.health': 'Health',
  'overview.checking': 'CHECKING',
  'overview.issues.one': '{count} ISSUE',
  'overview.issues.other': '{count} ISSUES',
  'overview.healthChecking': 'Checking config and local tools…',
  'overview.healthOk': 'No issues detected.',
  'overview.severityError': 'error',
  'overview.severityWarning': 'warning',

  'profiles.eyebrow': 'CONFIGURATION',
  'profiles.title': 'Profiles',
  'profiles.lede': 'A profile bundles one provider, its MCP servers, and its skills.',
  'profiles.total': '{count} total',
  'profiles.new': 'New profile',
  'profiles.emptyTitle': 'No profiles yet',
  'profiles.emptyBody':
    'A profile bundles a provider, MCP servers, and skills, so every directory can switch setup in one step.',
  'profiles.tablist': 'Profiles',
  'profiles.defaultProvider': 'default provider',
  'profiles.meta.one': '{mcp} MCP · {skills} skill',
  'profiles.meta.other': '{mcp} MCP · {skills} skills',
  'profiles.usedHere': 'used in this directory',
  'profiles.eyebrowDetail': 'PROFILE',
  'profiles.edit': 'Edit',
  'profiles.provider': 'Provider',
  'profiles.endpoint': 'ENDPOINT',
  'profiles.baseUrl': 'Base URL',
  'profiles.apiKey': 'API key',
  'profiles.model': 'Model',
  'profiles.noProvider': 'No provider override. Each product uses its own default.',
  'profiles.mcpServers': 'MCP servers',
  'profiles.attached.one': '{count} ATTACHED',
  'profiles.attached.other': '{count} ATTACHED',
  'profiles.noMcp': 'No MCP servers in this profile.',
  'profiles.skills': 'Skills',
  'profiles.noSkills': 'No skills selected.',
  'profiles.boundDirs': 'Bound directories',
  'profiles.noBoundDirs': 'Not bound to any directory yet.',
  'profiles.saved': 'Saved profile “{name}”',
  'profiles.created': 'Created profile “{name}”',

  'editor.newTitle': 'New profile',
  'editor.editTitle': 'Edit profile',
  'editor.editSubtitle': 'Changes apply everywhere this profile is bound.',
  'editor.newSubtitle': 'Provider, MCP servers and skills travel together.',
  'editor.nameLabel': 'Profile name',
  'editor.namePlaceholder': 'work',
  'editor.provider': 'Provider',
  'editor.overrideEndpoint': 'Override default endpoint',
  'editor.baseUrl': 'Base URL',
  'editor.apiKeyEnv': 'API key env',
  'editor.model': 'Model',
  'editor.optional': 'optional',
  'editor.apiKeyHint':
    'Name of the environment variable that holds the key. Secrets are never written to config.',
  'editor.defaultProviderHint': "This profile keeps each product's default provider.",
  'editor.mcpServers': 'MCP servers',
  'editor.serverN': 'Server {n}',
  'editor.transportAria': 'Server {n} transport',
  'editor.removeServer': 'Remove server',
  'editor.removeServerAria': 'Remove server {n}',
  'editor.fieldName': 'Name',
  'editor.fieldUrl': 'URL',
  'editor.fieldCommand': 'Command',
  'editor.fieldArgs': 'Arguments',
  'editor.fieldEnv': 'Environment',
  'editor.namePlaceholderShort': 'name',
  'editor.argsPlaceholder': 'space separated',
  'editor.envPlaceholder': 'KEY=VALUE per line',
  'editor.addServer': 'Add server',
  'editor.skills': 'Skills',
  'editor.skillPlaceholderEmpty': 'Type a skill name',
  'editor.skillPlaceholderAdd': 'Add skill…',
  'editor.addSkillAria': 'Add skill',
  'editor.removeSkillAria': 'Remove {skill}',
  'editor.skillsHint': 'Press Enter or comma to add a skill. Backspace removes the last one.',
  'editor.delete': 'Delete profile',
  'editor.save': 'Save changes',
  'editor.create': 'Create profile',
  'editor.saving': 'Saving…',
  'editor.deleting': 'Deleting…',
  'editor.discardTitle': 'Discard unsaved changes?',
  'editor.discardLead': 'Your edits to “{name}” have not been saved.',
  'editor.discardDetail': 'Discarding keeps the profile exactly as it was before you opened this dialog.',
  'editor.keepEditing': 'Keep editing',
  'editor.discard': 'Discard changes',
  'editor.deleteTitle': 'Delete profile?',
  'editor.deleteLead': 'Delete the profile “{name}”?',
  'editor.boundWarning.one':
    'It is still bound to {count} directory. Unbind it from Overview first, then delete the profile.',
  'editor.boundWarning.other':
    'It is still bound to {count} directories. Unbind it from Overview first, then delete the profile.',
  'editor.deleteDetail':
    'This removes the profile from config.toml. Files already written to projects are not changed.',
  'editor.keepProfile': 'Keep profile',
  'editor.unbindFirst': 'Unbind the directory first',
  'editor.deleted': 'Deleted profile “{name}”',
  'editor.errName': 'Profile name is required.',
  'editor.errBaseUrl': 'Base URL is required when overriding the endpoint.',
  'editor.errApiKeyEnv': 'API key environment variable name is required.',
  'editor.fixErrors': 'Fix {count} highlighted fields before saving.',
  'editor.errEnvLine': 'Invalid env line "{line}" (expected KEY=VALUE)',
  'editor.errServerName': 'MCP server {label} needs a name',
  'editor.errServerUrl': 'MCP server `{label}` needs a URL',
  'editor.errServerCommand': 'MCP server `{label}` needs a command',
  'editor.thisProfile': 'this profile',

  'products.eyebrow': 'ADAPTERS',
  'products.title': 'Products',
  'products.lede': 'Where each agent keeps its native configuration, and how Cove reaches it.',
  'products.count': '{products} products · {editions} editions',
  'products.tablist': 'Products',
  'products.editionGroup': 'Edition',
  'products.detailEyebrow': 'PRODUCT',
  'products.launch': 'Launch',
  'products.userConfig': 'User config',
  'products.projectMcp': 'Project MCP',
  'products.projectSettings': 'Project settings',
  'products.projectSkills': 'Project skills',
  'products.notWritten': 'Not written by Cove',
  'products.openManually': 'Open from the desktop app',
  'products.projectNotePrefix': 'Project paths are relative to',
  'products.projectNoteSuffix': '.',
  'products.verifiedAgainst': 'VERIFIED AGAINST',
  'products.writePrefix': 'Write profile',
  'products.writeMid': "into this product's native files for",
  'products.writeSuffix': '.',
  'products.unboundPrefix': 'No profile is bound to',
  'products.unboundSuffix': '. Bind a directory to enable Apply and Launch.',
  'products.launching': 'Launching…',
  'products.launchTitle': 'Open {command} in a new terminal',
  'products.launchTitleManual': 'Open this app manually',
  'products.apply': 'Apply to project',
  'products.applying': 'Applying…',
  'products.bindDirectory': 'Bind directory',
  'products.launched': 'launched {command} in a new terminal',
  'products.nothingToWrite': 'Nothing to write for this profile.',
  'products.wrote': 'wrote {file}',
  'products.warning': 'warning: {message}',
  'products.snapshots.one': '{count} saved snapshot for',
  'products.snapshots.other': '{count} saved snapshots for',
  'products.last': '. Last:',
  'products.undo': 'Undo last apply',
  'products.restoring': 'Restoring…',
  'products.undoConfirmTitle': 'Undo last apply?',
  'products.undoConfirmMessage': 'Restore snapshot {id} for profile “{profile}” ({product} {edition})?',
  'products.undoConfirmDetail':
    'Files written by that apply will be restored or removed. The snapshot is consumed and cannot be reused.',
  'products.rolledBack': 'rolled back snapshot {id} (profile {profile})',
  'products.restored': 'restored {file}',
  'products.removed': 'removed {file}',

  'bind.title': 'Bind directory',
  'bind.subtitle': 'The deepest matching directory wins.',
  'bind.directory': 'Directory',
  'bind.directoryPlaceholder': 'D:\\work\\project',
  'bind.directoryHint': 'Absolute path. A deeper binding takes precedence over its parent.',
  'bind.profile': 'Profile',
  'bind.empty': 'Create a profile first, then bind a directory to it.',
  'bind.submit': 'Bind directory',
  'bind.binding': 'Binding…',
  'bind.errorRequired': 'Directory path is required.',
  'bind.success': 'Bound directory to profile “{profile}”',
  'bind.discardTitle': 'Discard changes?',
  'bind.discardLead': 'This directory has not been bound yet.',
  'bind.keepEditing': 'Keep editing',
  'bind.discard': 'Discard changes',

  'copy.command': 'Copy command',
  'copy.userConfig': 'Copy user config path',
  'copy.projectMcp': 'Copy project MCP path',
  'copy.projectSettings': 'Copy project settings path',
  'copy.projectSkills': 'Copy project skills path',
} as const;

export type MessageKey = keyof typeof en;

const zh: Record<MessageKey, string> = {
  'titlebar.minimize': '最小化',
  'titlebar.maximize': '最大化',
  'titlebar.restore': '还原',
  'titlebar.close': '关闭',

  'app.loadError': '无法加载工作区',
  'app.retry': '重试',
  'app.loading': '正在加载工作区',

  'nav.primary': '主导航',
  'nav.overview': '概览',
  'nav.profiles': 'Profile',
  'nav.products': '产品',
  'nav.settings': '设置',

  'common.cancel': '取消',
  'common.close': '关闭',
  'common.working': '处理中…',
  'common.copy': '复制',
  'common.copied': '已复制到剪贴板',
  'common.copyFailed': '无法复制到剪贴板',
  'common.dismiss': '关闭通知',
  'common.done': '完成',

  'settings.title': '设置',
  'settings.subtitle': '外观、语言和配置。',
  'settings.appearance': '外观',
  'settings.theme': '主题',
  'settings.themeHint': '在暖色浅色与沉静深色之间切换。',
  'settings.light': '浅色',
  'settings.dark': '深色',
  'settings.language': '语言',
  'settings.languageHint': '立即应用到整个界面。',
  'settings.configuration': '配置',
  'settings.configFile': '配置文件',
  'settings.configFileHint': '与 Cove CLI 共用，Profile 和目录绑定都保存在这里。',
  'settings.workspace': '当前目录',
  'settings.workspaceHint': '概览页依据此目录解析当前生效的 Profile。',
  'settings.copyConfigPath': '复制配置文件路径',
  'settings.copyWorkspace': '复制当前目录路径',

  'product.claudeCode.blurb': 'Anthropic 终端智能体',
  'product.codex.blurb': 'OpenAI 编程智能体',
  'product.opencode.blurb': '开源编程智能体',
  'product.qoder.blurb': '智能体 IDE',
  'product.antigravity.blurb': '智能体优先的 IDE',

  'overview.eyebrow': '工作区',
  'overview.title': '概览',
  'overview.lede': '每个目录都带着自己的 Profile 进入各个智能体。',
  'overview.currentProfile': '当前 PROFILE',
  'overview.bound': '已绑定',
  'overview.provider': 'PROVIDER',
  'overview.mcpServers': 'MCP 服务器',
  'overview.skills': 'SKILLS',
  'overview.model': '模型',
  'overview.defaultProvider': '默认',
  'overview.noProfileTitle': '当前目录还没有绑定 Profile。',
  'overview.noProfileHintPrefix': '为当前目录选择一个 Profile，或运行',
  'overview.noProfileHintSuffix': '。',
  'overview.noProfileHintEmpty': '请先创建 Profile，再把它绑定到当前目录。',
  'overview.bindDirectory': '绑定目录',
  'overview.createProfile': '创建 Profile',
  'overview.products': '产品',
  'overview.nativeConfigs': '原生配置',
  'overview.bindings': '目录绑定',
  'overview.directories.one': '{count} 个目录',
  'overview.directories.other': '{count} 个目录',
  'overview.thisDirectory': '当前目录',
  'overview.unbindTitle': '解绑目录',
  'overview.unbindAria': '解绑 {path}',
  'overview.unbind': '解绑',
  'overview.unbinding': '正在解绑…',
  'overview.unbindConfirmTitle': '解绑目录？',
  'overview.unbindConfirmMessage': '{path} 将不再解析到 Profile“{profile}”。',
  'overview.unbindConfirmDetail': '之前应用写入的文件不会被修改，你可以随时重新绑定该目录。',
  'overview.unbound': '已解绑 {path}',
  'overview.noBindings': '还没有绑定任何目录。',
  'overview.health': '健康检查',
  'overview.checking': '检查中',
  'overview.issues.one': '{count} 个问题',
  'overview.issues.other': '{count} 个问题',
  'overview.healthChecking': '正在检查配置和本地工具…',
  'overview.healthOk': '未发现问题。',
  'overview.severityError': '错误',
  'overview.severityWarning': '警告',

  'profiles.eyebrow': '配置',
  'profiles.title': 'Profile',
  'profiles.lede': '一个 Profile 组合了 Provider、MCP 服务器和 Skills。',
  'profiles.total': '共 {count} 个',
  'profiles.new': '新建 Profile',
  'profiles.emptyTitle': '还没有 Profile',
  'profiles.emptyBody':
    'Profile 把 Provider、MCP 服务器和 Skills 打包在一起，让每个目录都能一步切换配置。',
  'profiles.tablist': 'Profile',
  'profiles.defaultProvider': '默认 Provider',
  'profiles.meta.one': '{mcp} MCP · {skills} Skills',
  'profiles.meta.other': '{mcp} MCP · {skills} Skills',
  'profiles.usedHere': '当前目录正在使用',
  'profiles.eyebrowDetail': 'PROFILE',
  'profiles.edit': '编辑',
  'profiles.provider': 'Provider',
  'profiles.endpoint': '端点',
  'profiles.baseUrl': 'Base URL',
  'profiles.apiKey': 'API key',
  'profiles.model': '模型',
  'profiles.noProvider': '没有覆盖 Provider，各产品使用自己的默认配置。',
  'profiles.mcpServers': 'MCP 服务器',
  'profiles.attached.one': '{count} 个',
  'profiles.attached.other': '{count} 个',
  'profiles.noMcp': '这个 Profile 没有 MCP 服务器。',
  'profiles.skills': 'Skills',
  'profiles.noSkills': '还没有选择 Skills。',
  'profiles.boundDirs': '已绑定目录',
  'profiles.noBoundDirs': '还没有绑定任何目录。',
  'profiles.saved': '已保存 Profile“{name}”',
  'profiles.created': '已创建 Profile“{name}”',

  'editor.newTitle': '新建 Profile',
  'editor.editTitle': '编辑 Profile',
  'editor.editSubtitle': '修改会应用到所有绑定该 Profile 的目录。',
  'editor.newSubtitle': 'Provider、MCP 服务器和 Skills 会一起生效。',
  'editor.nameLabel': 'Profile 名称',
  'editor.namePlaceholder': 'work',
  'editor.provider': 'Provider',
  'editor.overrideEndpoint': '覆盖默认端点',
  'editor.baseUrl': 'Base URL',
  'editor.apiKeyEnv': 'API key 环境变量',
  'editor.model': '模型',
  'editor.optional': '可选',
  'editor.apiKeyHint': '保存密钥的环境变量名。密钥不会写入配置。',
  'editor.defaultProviderHint': '此 Profile 沿用各产品默认的 Provider。',
  'editor.mcpServers': 'MCP 服务器',
  'editor.serverN': '服务器 {n}',
  'editor.transportAria': '服务器 {n} 传输方式',
  'editor.removeServer': '移除服务器',
  'editor.removeServerAria': '移除服务器 {n}',
  'editor.fieldName': '名称',
  'editor.fieldUrl': 'URL',
  'editor.fieldCommand': '命令',
  'editor.fieldArgs': '参数',
  'editor.fieldEnv': '环境变量',
  'editor.namePlaceholderShort': '名称',
  'editor.argsPlaceholder': '以空格分隔',
  'editor.envPlaceholder': '每行一个 KEY=VALUE',
  'editor.addServer': '添加服务器',
  'editor.skills': 'Skills',
  'editor.skillPlaceholderEmpty': '输入 Skill 名称',
  'editor.skillPlaceholderAdd': '添加 Skill…',
  'editor.addSkillAria': '添加 Skill',
  'editor.removeSkillAria': '移除 {skill}',
  'editor.skillsHint': '按 Enter 或逗号添加 Skill；输入框为空时按 Backspace 移除最后一个。',
  'editor.delete': '删除 Profile',
  'editor.save': '保存修改',
  'editor.create': '创建 Profile',
  'editor.saving': '正在保存…',
  'editor.deleting': '正在删除…',
  'editor.discardTitle': '放弃未保存的修改？',
  'editor.discardLead': '对“{name}”的修改尚未保存。',
  'editor.discardDetail': '放弃后会恢复为你打开此对话框之前的状态。',
  'editor.keepEditing': '继续编辑',
  'editor.discard': '放弃修改',
  'editor.deleteTitle': '删除 Profile？',
  'editor.deleteLead': '删除 Profile“{name}”？',
  'editor.boundWarning.one': '它仍绑定着 {count} 个目录。请先在概览中解绑，再删除该 Profile。',
  'editor.boundWarning.other': '它仍绑定着 {count} 个目录。请先在概览中解绑，再删除该 Profile。',
  'editor.deleteDetail': '这会从 config.toml 中移除该 Profile，不会修改已经写入项目的文件。',
  'editor.keepProfile': '保留 Profile',
  'editor.unbindFirst': '请先解绑目录',
  'editor.deleted': '已删除 Profile“{name}”',
  'editor.errName': '请填写 Profile 名称。',
  'editor.errBaseUrl': '覆盖端点时必须填写 Base URL。',
  'editor.errApiKeyEnv': '必须填写 API key 环境变量名。',
  'editor.fixErrors': '请先修正 {count} 个有问题的字段。',
  'editor.errEnvLine': '环境变量行“{line}”格式无效（应为 KEY=VALUE）',
  'editor.errServerName': 'MCP 服务器 {label} 需要填写名称',
  'editor.errServerUrl': 'MCP 服务器 `{label}` 需要填写 URL',
  'editor.errServerCommand': 'MCP 服务器 `{label}` 需要填写启动命令',
  'editor.thisProfile': '此 Profile',

  'products.eyebrow': '适配器',
  'products.title': '产品',
  'products.lede': '各智能体保存原生配置的位置，以及 Cove 如何读写它们。',
  'products.count': '{products} 个产品 · {editions} 个版本',
  'products.tablist': '产品',
  'products.editionGroup': '版本',
  'products.detailEyebrow': '产品',
  'products.launch': '启动',
  'products.userConfig': '用户配置',
  'products.projectMcp': '项目 MCP',
  'products.projectSettings': '项目设置',
  'products.projectSkills': '项目 Skills',
  'products.notWritten': 'Cove 不会写入',
  'products.openManually': '从桌面应用打开',
  'products.projectNotePrefix': '项目路径相对于',
  'products.projectNoteSuffix': '。',
  'products.verifiedAgainst': '核实来源',
  'products.writePrefix': '将 Profile',
  'products.writeMid': '写入该产品在',
  'products.writeSuffix': '的原生文件。',
  'products.unboundPrefix': '当前目录',
  'products.unboundSuffix': '还没有绑定 Profile。绑定一个目录后即可应用配置和启动。',
  'products.launching': '正在启动…',
  'products.launchTitle': '在新终端中打开 {command}',
  'products.launchTitleManual': '请手动打开此应用',
  'products.apply': '应用到项目',
  'products.applying': '正在应用…',
  'products.bindDirectory': '绑定目录',
  'products.launched': '已在新终端中启动 {command}',
  'products.nothingToWrite': '该 Profile 没有需要写入的内容。',
  'products.wrote': '写入 {file}',
  'products.warning': '警告：{message}',
  'products.snapshots.one': '{count} 个已保存快照，适用于',
  'products.snapshots.other': '{count} 个已保存快照，适用于',
  'products.last': '。最近：',
  'products.undo': '撤销上次应用',
  'products.restoring': '正在恢复…',
  'products.undoConfirmTitle': '撤销上次应用？',
  'products.undoConfirmMessage': '回滚快照 {id}（Profile“{profile}” · {product} {edition}）？',
  'products.undoConfirmDetail': '上次应用写入的文件会被恢复或移除。该快照会被消耗，无法再次使用。',
  'products.rolledBack': '已回滚快照 {id}（Profile {profile}）',
  'products.restored': '已恢复 {file}',
  'products.removed': '已删除 {file}',

  'bind.title': '绑定目录',
  'bind.subtitle': '匹配最深的目录生效。',
  'bind.directory': '目录',
  'bind.directoryPlaceholder': 'D:\\work\\project',
  'bind.directoryHint': '绝对路径。更深的绑定会覆盖其父目录。',
  'bind.profile': 'Profile',
  'bind.empty': '请先创建 Profile，再绑定目录。',
  'bind.submit': '绑定目录',
  'bind.binding': '正在绑定…',
  'bind.errorRequired': '请填写目录路径。',
  'bind.success': '已将目录绑定到 Profile“{profile}”',
  'bind.discardTitle': '放弃未保存的修改？',
  'bind.discardLead': '这个目录还没有完成绑定。',
  'bind.keepEditing': '继续编辑',
  'bind.discard': '放弃修改',

  'copy.command': '复制命令',
  'copy.userConfig': '复制用户配置路径',
  'copy.projectMcp': '复制项目 MCP 路径',
  'copy.projectSettings': '复制项目设置路径',
  'copy.projectSkills': '复制项目 Skills 路径',
};

const dictionaries: Record<Locale, Record<string, string>> = { en, zh };

export type PluralBase =
  | 'overview.directories'
  | 'overview.issues'
  | 'profiles.meta'
  | 'profiles.attached'
  | 'editor.boundWarning'
  | 'products.snapshots';

function detectLocale(): Locale {
  try {
    const saved = localStorage.getItem(LOCALE_STORAGE_KEY);
    if (saved === 'en' || saved === 'zh') return saved;
  } catch {
    // Storage unavailable: fall through to system language.
  }
  if (typeof navigator !== 'undefined' && navigator.language.toLowerCase().startsWith('zh')) {
    return 'zh';
  }
  return 'en';
}

export const locale = $state<{ current: Locale }>({ current: detectLocale() });

function applyDocumentLang(next: Locale) {
  if (typeof document !== 'undefined') {
    document.documentElement.lang = next === 'zh' ? 'zh-CN' : 'en';
  }
}

applyDocumentLang(locale.current);

export function setLocale(next: Locale) {
  locale.current = next;
  applyDocumentLang(next);
  try {
    localStorage.setItem(LOCALE_STORAGE_KEY, next);
  } catch {
    // Ignore storage failures; the choice still lasts for this session.
  }
}

function format(template: string, vars?: Record<string, string | number>): string {
  if (!vars) return template;
  return template.replace(/\{(\w+)\}/g, (match, name: string) =>
    name in vars ? String(vars[name]) : match,
  );
}

function lookup(key: string): string {
  return dictionaries[locale.current][key] ?? dictionaries.en[key] ?? key;
}

/** Translate a message key, interpolating `{name}` placeholders. */
export function t(key: MessageKey, vars?: Record<string, string | number>): string {
  return format(lookup(key), vars);
}

/** Translate a key with `.one` / `.other` plural forms selected by `count`. */
export function tp(base: PluralBase, count: number, vars: Record<string, string | number> = {}): string {
  const suffix = count === 1 ? '.one' : '.other';
  return format(lookup(`${base}${suffix}`), { count, ...vars });
}

/** Short product description shown on cards and lists; localized, unlike the product name. */
export function productBlurb(id: string): string {
  switch (id) {
    case 'claude-code':
      return t('product.claudeCode.blurb');
    case 'codex':
      return t('product.codex.blurb');
    case 'opencode':
      return t('product.opencode.blurb');
    case 'qoder':
      return t('product.qoder.blurb');
    case 'antigravity':
      return t('product.antigravity.blurb');
    default:
      return '';
  }
}
