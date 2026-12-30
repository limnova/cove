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
  'nav.products': 'Products',
  'nav.tools': 'Tools',
  'nav.sidebar': 'Toggle sidebar',
  'nav.settings': 'Settings',
  'edition.title': 'Edition',
  'edition.cli': 'CLI',
  'edition.app': 'Desktop',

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
  'settings.themeHint': 'Choose a light or dark workspace.',
  'settings.light': 'Light',
  'settings.dark': 'Dark',
  'settings.language': 'Language',
  'settings.languageHint': 'Applied immediately across the whole app.',
  'settings.configuration': 'Configuration',
  'settings.configFile': 'Config file',
  'settings.configFileHint': 'Shared with the Cove CLI. Profiles and directory bindings are stored here.',
  'settings.workspace': 'Current directory',
  'settings.workspaceHint': 'The directory whose profile is edited and applied on each tool page.',
  'settings.copyConfigPath': 'Copy config file path',
  'settings.copyWorkspace': 'Copy current directory path',

  'product.claudeCode.blurb': 'Anthropic terminal agent',
  'product.codex.blurb': 'OpenAI coding agent',
  'product.opencode.blurb': 'Open-source coding agent',
  'product.qoder.blurb': 'Agentic IDE',
  'product.antigravity.blurb': 'Agent-first IDE',

  'config.title': 'Configuration',
  'config.dirs.one': '{count} binding',
  'config.dirs.other': '{count} bindings',
  'config.scope': 'Directories using “{name}”',
  'config.scopeHint': 'Saving updates the shared profile. Each directory uses it until a more specific binding takes precedence.',
  'config.copyHint': 'Save a copy for this directory. The original profile stays unchanged.',
  'config.saveAs': 'Save as…',
  'config.copyAction': 'Use a copy here',
  'config.bound': 'Active binding',
  'target.empty': 'Not configured',
  'target.unsupported': 'Configure in the tool',
  'target.history': 'Project snapshots',
  'target.backup': 'Automatic snapshot before writing',
  'target.none': 'No snapshots for this project yet.',
  'target.failed': 'Could not load snapshots',
  'target.latest': 'Latest',
  'target.inherited': 'Inherited from {path}',
  'target.report': 'Operation details',
  'config.select': 'Switch profile',
  'config.new': 'New profile',
  'config.switchTitle': 'Switch to “{name}”?',
  'config.switchHint': 'This changes the profile for {dir} across all tools. Project files stay unchanged until you apply or launch.',
  'config.switch': 'Switch profile',
  'config.bindingFailed': 'Created “{name}”, but could not bind this directory. {error}',
  'config.switched': 'Switched to “{name}”',
  'config.discard': 'Discard',
  'config.discardTitle': 'Discard changes?',
  'config.discardHint': 'Your unsaved changes to this profile will be lost.',
  'editor.noServers': 'No MCP servers in this profile.',
  'editor.removeConfirm': 'Remove “{name}” from this profile? Save the profile to keep this change.',
  'config.savedState': 'Saved',
  'config.unsaved': 'Unsaved changes',
  'config.newHint': 'Saving creates this profile and binds it to the current directory.',
  'config.sharedHint': 'Saving changes “{name}” for all tools and directories that use it.',
  'config.save': 'Save configuration',
  'config.saving': 'Saving…',
  'config.created': 'Created profile “{name}” and bound this directory',
  'config.saved': 'Saved configuration for “{name}”',

  'editor.nameLabel': 'Profile name',
  'editor.namePlaceholder': 'work',
  'editor.provider': 'Provider',
  'editor.overrideEndpoint': 'Custom endpoint',
  'editor.baseUrl': 'Base URL',
  'editor.apiKeyEnv': 'API key env',
  'editor.model': 'Model',
  'editor.optional': 'optional',
  'editor.apiKeyHint':
    'Enter the environment variable name, never the key itself.',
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
  'editor.errName': 'Profile name is required.',
  'editor.errBaseUrl': 'Base URL is required when overriding the endpoint.',
  'editor.errApiKeyEnv': 'API key environment variable name is required.',
  'editor.fixErrors': 'Fix {count} highlighted fields before saving.',
  'editor.errEnvLine': 'Invalid env line "{line}" (expected KEY=VALUE)',
  'editor.errServerName': 'MCP server {label} needs a name',
  'editor.errServerUrl': 'MCP server `{label}` needs a URL',
  'editor.errServerCommand': 'MCP server `{label}` needs a command',

  'products.launch': 'Launch',
  'products.applyLaunch': 'Apply & launch',
  'products.userConfig': 'User config',
  'products.projectMcp': 'Project MCP',
  'products.projectSettings': 'Project settings',
  'products.projectSkills': 'Project skills',
  'products.notWritten': 'Not written by Cove',
  'products.openManually': 'Open from the desktop app',
  'products.nativePaths': 'Native config locations',
  'products.projectNotePrefix': 'Project paths are relative to',
  'products.projectNoteSuffix': '.',
  'products.verifiedAgainst': 'VERIFIED AGAINST',
  'products.launching': 'Launching…',
  'products.launchTitle': 'Apply and open {command} in a new terminal',
  'products.launchTitleManual': 'After applying, open the app manually.',
  'products.apply': 'Apply to project',
  'products.applying': 'Applying…',
  'products.launched': 'launched {command} in a new terminal',
  'products.nothingToWrite': 'Nothing to write for this profile.',
  'products.wrote': 'wrote {file}',
  'products.warning': 'warning: {message}',
  'products.snapshots.one': '{count} saved snapshot for',
  'products.snapshots.other': '{count} saved snapshots for',
  'products.last': ' · Last used',
  'products.undo': 'Undo last apply',
  'products.restoring': 'Restoring…',
  'products.undoConfirmTitle': 'Undo last apply?',
  'products.undoConfirmMessage': 'Restore snapshot {id} for profile “{profile}” ({product} {edition})?',
  'products.undoConfirmDetail':
    'Files written by that apply will be restored or removed. The snapshot is consumed and cannot be reused.',
  'products.rolledBack': 'rolled back snapshot {id} (profile {profile})',
  'products.restored': 'restored {file}',
  'products.removed': 'removed {file}',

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
  'nav.products': '产品',
  'nav.tools': '工具',
  'nav.sidebar': '切换侧栏',
  'nav.settings': '设置',
  'edition.cli': 'CLI',
  'edition.title': '版本',
  'edition.app': '桌面端',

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
  'settings.themeHint': '选择浅色或深色工作区。',
  'settings.light': '浅色',
  'settings.dark': '深色',
  'settings.language': '语言',
  'settings.languageHint': '立即应用到整个界面。',
  'settings.configuration': '配置',
  'settings.configFile': '配置文件',
  'settings.configFileHint': '与 Cove CLI 共用，Profile 和目录绑定都保存在这里。',
  'settings.workspace': '当前目录',
  'settings.workspaceHint': '每个工具页面编辑并应用的就是绑定到此目录的 Profile。',
  'settings.copyConfigPath': '复制配置文件路径',
  'settings.copyWorkspace': '复制当前目录路径',

  'product.claudeCode.blurb': 'Anthropic 终端智能体',
  'product.codex.blurb': 'OpenAI 编程智能体',
  'product.opencode.blurb': '开源编程智能体',
  'product.qoder.blurb': '智能体 IDE',
  'product.antigravity.blurb': '智能体优先的 IDE',

  'config.title': '配置',
  'config.dirs.one': '{count} 个绑定目录',
  'config.dirs.other': '{count} 个绑定目录',
  'config.scope': '使用“{name}”的目录',
  'config.scopeHint': '保存会更新这些目录共享的配置。子目录有独立绑定时，优先使用自己的配置。',
  'config.copyHint': '另存后，当前目录将使用新配置，原配置保持不变。',
  'config.saveAs': '另存为…',
  'config.copyAction': '为当前目录创建副本',
  'config.bound': '当前生效',
  'target.empty': '未配置',
  'target.unsupported': '需在工具内配置',
  'target.history': '项目快照',
  'target.backup': '写入前自动创建快照',
  'target.none': '当前项目还没有快照。',
  'target.failed': '无法加载快照',
  'target.latest': '最近一次',
  'target.inherited': '继承自 {path}',
  'target.report': '操作详情',
  'config.select': '切换配置',
  'config.new': '新建配置',
  'config.switchTitle': '切换到“{name}”？',
  'config.switchHint': '这会更改 {dir} 下所有工具使用的配置。应用或启动后才会写入项目文件。',
  'config.switch': '切换配置',
  'config.bindingFailed': '已创建“{name}”，但绑定目录失败。{error}',
  'config.switched': '已切换到“{name}”',
  'config.discard': '放弃更改',
  'config.discardTitle': '放弃更改？',
  'config.discardHint': '本次未保存的修改将丢失。',
  'editor.noServers': '这套配置还没有 MCP 服务器。',
  'editor.removeConfirm': '从这套配置中移除“{name}”？保存配置后生效。',
  'config.savedState': '已保存',
  'config.unsaved': '未保存',
  'config.newHint': '保存后会创建这套配置，并将当前目录绑定到它。',
  'config.sharedHint': '保存会影响使用“{name}”的所有目录和工具。',
  'config.save': '保存配置',
  'config.saving': '保存中…',
  'config.created': '已创建配置“{name}”并绑定当前目录',
  'config.saved': '已保存配置“{name}”',

  'editor.nameLabel': '配置名称',
  'editor.namePlaceholder': 'work',
  'editor.provider': '模型服务',
  'editor.overrideEndpoint': '自定义端点',
  'editor.baseUrl': 'Base URL',
  'editor.apiKeyEnv': 'API 密钥环境变量',
  'editor.model': '模型',
  'editor.optional': '可选',
  'editor.apiKeyHint': '只填写环境变量名，请勿输入密钥。',
  'editor.defaultProviderHint': '沿用工具默认的服务提供商。',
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
  'editor.skillsHint': '按 Enter 或逗号添加，按退格键移除最后一项。',
  'editor.errName': '请填写配置名称。',
  'editor.errBaseUrl': '覆盖端点时必须填写 Base URL。',
  'editor.errApiKeyEnv': '必须填写 API key 环境变量名。',
  'editor.fixErrors': '请先修正 {count} 个有问题的字段。',
  'editor.errEnvLine': '环境变量行“{line}”格式无效（应为 KEY=VALUE）',
  'editor.errServerName': 'MCP 服务器 {label} 需要填写名称',
  'editor.errServerUrl': 'MCP 服务器 `{label}` 需要填写 URL',
  'editor.errServerCommand': 'MCP 服务器 `{label}` 需要填写启动命令',

  'products.launch': '启动',
  'products.applyLaunch': '应用并启动',
  'products.userConfig': '用户配置',
  'products.projectMcp': '项目 MCP',
  'products.projectSettings': '项目设置',
  'products.projectSkills': '项目 Skills',
  'products.notWritten': 'Cove 不会写入',
  'products.openManually': '从桌面应用打开',
  'products.nativePaths': '原生配置位置',
  'products.projectNotePrefix': '项目路径相对于',
  'products.projectNoteSuffix': '。',
  'products.verifiedAgainst': '核实来源',
  'products.launching': '正在启动…',
  'products.launchTitle': '应用配置并在新终端中打开 {command}',
  'products.launchTitleManual': '应用配置后请手动打开桌面端',
  'products.apply': '应用到项目',
  'products.applying': '正在应用…',
  'products.launched': '已在新终端中启动 {command}',
  'products.nothingToWrite': '该 Profile 没有需要写入的内容。',
  'products.wrote': '写入 {file}',
  'products.warning': '警告：{message}',
  'products.snapshots.one': '共 {count} 份快照 ·',
  'products.snapshots.other': '共 {count} 份快照 ·',
  'products.last': ' · 最近使用',
  'products.undo': '撤销上次应用',
  'products.restoring': '正在恢复…',
  'products.undoConfirmTitle': '撤销上次应用？',
  'products.undoConfirmMessage': '回滚快照 {id}（Profile“{profile}” · {product} {edition}）？',
  'products.undoConfirmDetail': '上次应用写入的文件会被恢复或移除。该快照会被消耗，无法再次使用。',
  'products.rolledBack': '已回滚快照 {id}（Profile {profile}）',
  'products.restored': '已恢复 {file}',
  'products.removed': '已删除 {file}',

  'copy.command': '复制命令',
  'copy.userConfig': '复制用户配置路径',
  'copy.projectMcp': '复制项目 MCP 路径',
  'copy.projectSettings': '复制项目设置路径',
  'copy.projectSkills': '复制项目 Skills 路径',
};

const dictionaries: Record<Locale, Record<string, string>> = { en, zh };

export type PluralBase = 'products.snapshots' | 'config.dirs';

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
