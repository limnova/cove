import { test, expect } from '@playwright/test';

test.describe('Cove browser demo workspace', () => {
  test('edits the bound profile inline, applies to project and undoes', async ({ page }) => {
    await page.goto('/');
    await expect(page.getByRole('heading', { name: 'Claude Code' })).toBeVisible();

    // The demo directory is bound to the "work" profile; edit it through the form.
    const model = page.getByLabel('Model');
    await expect(model).toHaveValue('claude-sonnet-5-5');
    await model.fill('claude-sonnet-5-6');
    await page.getByRole('button', { name: 'Save configuration' }).click();
    await expect(page.getByText('Saved configuration for “work”')).toBeVisible();
    await expect(page.getByRole('button', { name: 'Save configuration' })).toHaveCount(0);
    await expect(page.getByRole('button', { name: 'Apply to project' })).toBeEnabled();

    // Apply to a product, then undo the apply.
    await page.getByRole('button', { name: 'Apply to project' }).click();
    await expect(page.getByText('wrote .mcp.json')).toBeVisible();
    await expect(page.getByText(/saved snapshot for/)).toBeVisible();

    await page.getByRole('button', { name: 'Undo last apply' }).click();
    const undoDialog = page.getByRole('dialog', { name: 'Undo last apply?' });
    await expect(undoDialog).toBeVisible();
    await expect(undoDialog.getByRole('button', { name: 'Cancel' })).toBeFocused();
    await undoDialog.getByRole('button', { name: 'Undo last apply' }).click();
    await expect(page.getByText(/rolled back snapshot/)).toBeVisible();
    await expect(page.getByRole('button', { name: 'Undo last apply' })).toHaveCount(0);
  });

  test('launch applies the profile and reports the terminal launch', async ({ page }) => {
    await page.goto('/#products');
    await expect(page.getByRole('heading', { name: 'Claude Code' })).toBeVisible();

    await page.getByRole('button', { name: 'Apply & launch' }).click();

    await expect(page.getByText(/launched .* in a new terminal/)).toBeVisible();
    await expect(page.getByText(/wrote \.mcp\.json/)).toBeVisible();
  });

  test('tool and edition controls deep-link and history works', async ({ page }) => {
    await page.goto('/');
    await expect(page.getByRole('heading', { name: 'Claude Code' })).toBeVisible();

    await page.getByRole('button', { name: 'Codex', exact: true }).click();
    await expect(page).toHaveURL(/#products\/codex\/cli$/);
    await expect(page.getByRole('heading', { name: 'Codex' })).toBeVisible();

    await page.getByRole('button', { name: 'Codex · Desktop' }).click();
    await expect(page).toHaveURL(/#products\/codex\/app$/);
    await expect(page.getByRole('heading', { name: 'Codex' })).toBeVisible();
    await expect(page.getByText('Desktop', { exact: true }).first()).toBeVisible();

    await page.goBack();
    await expect(page).toHaveURL(/#products\/codex\/cli$/);
    await page.getByText('Native config locations').click();
    await page.getByRole('button', { name: 'Copy user config path' }).focus();
    await page.keyboard.press('Escape');
    await expect(page.getByRole('dialog')).toHaveCount(0);
    await page.goBack();
    await expect(page.getByRole('heading', { name: 'Claude Code' })).toBeVisible();
    await expect(page.locator('main')).toBeFocused();
  });

  test('tool config form validates inline and focuses the first invalid field', async ({ page }) => {
    await page.goto('/');
    await page.getByLabel('Base URL').fill('');
    await page.getByLabel('API key env').fill('');
    await page.getByRole('button', { name: 'Save configuration' }).click();

    await expect(page.getByLabel('Base URL')).toBeFocused();
    await expect(page.getByLabel('Base URL')).toHaveAttribute('aria-invalid', 'true');
    await expect(page.locator('#provider-base-url-error')).toHaveText('Base URL is required when overriding the endpoint.');
    await expect(page.locator('#provider-api-key-error')).toHaveText('API key environment variable name is required.');
    await expect(page.getByText('Fix 2 highlighted fields before saving.')).toBeVisible();
  });

  test('settings dialog hosts theme, language and configuration', async ({ page }) => {
    await page.goto('/');
    await expect(page.getByRole('heading', { name: 'Claude Code' })).toBeVisible();

    await page.getByRole('button', { name: 'Settings', exact: true }).click();
    const dialog = page.getByRole('dialog', { name: 'Settings' });
    await expect(dialog).toBeVisible();
    await expect(dialog.getByRole('group', { name: 'Theme' }).locator('button[aria-pressed="true"]')).toBeFocused();
    await expect(dialog.getByRole('button', { name: 'Copy config file path' })).toBeVisible();
    await expect(dialog.getByRole('button', { name: 'Copy current directory path' })).toBeVisible();

    // Theme applies immediately.
    await dialog.getByRole('group', { name: 'Theme' }).getByRole('button', { name: 'Dark' }).click();
    await expect(page.locator('html')).toHaveAttribute('data-theme', 'dark');

    // Language applies immediately, including the open dialog.
    await dialog.getByRole('group', { name: 'Language' }).getByRole('button', { name: '中文' }).click();
    const zhDialog = page.getByRole('dialog', { name: '设置' });
    await expect(zhDialog).toBeVisible();
    await expect(zhDialog.getByRole('heading', { name: '外观' })).toBeVisible();
    await expect(zhDialog.getByRole('heading', { name: '配置' })).toBeVisible();
    await zhDialog.getByRole('button', { name: '完成' }).click();
    await expect(page.getByRole('dialog')).toHaveCount(0);
    await expect(page.getByRole('heading', { name: '配置', exact: true })).toBeVisible();
    await expect(page.getByRole('heading', { name: 'Claude Code' })).toBeVisible();
    await expect(page.locator('html')).toHaveAttribute('lang', 'zh-CN');
    await expect(page.getByRole('button', { name: '设置', exact: true })).toBeVisible();

    // Both choices survive a reload.
    await page.reload();
    await expect(page.getByRole('heading', { name: '配置', exact: true })).toBeVisible();
    await expect(page.locator('html')).toHaveAttribute('data-theme', 'dark');
    await expect(page.locator('html')).toHaveAttribute('lang', 'zh-CN');

    await page.getByRole('button', { name: '设置', exact: true }).click();
    const zhAgain = page.getByRole('dialog', { name: '设置' });
    await zhAgain.getByRole('group', { name: '语言' }).getByRole('button', { name: 'EN' }).click();
    const enDialog = page.getByRole('dialog', { name: 'Settings' });
    await expect(enDialog).toBeVisible();
    await expect(page.getByRole('main').getByRole('heading', { name: 'Configuration' })).toBeVisible();
    await expect(page.locator('html')).toHaveAttribute('lang', 'en');
    await enDialog.getByRole('button', { name: 'Done' }).click();
    await expect(page.getByRole('dialog')).toHaveCount(0);
  });

  test('narrow viewport keeps navigation reachable without horizontal overflow', async ({ page }) => {
    await page.setViewportSize({ width: 375, height: 800 });
    await page.goto('/');
    await expect(page.getByRole('heading', { name: 'Claude Code' })).toBeVisible();
    expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(375);
    await expect(page.getByRole('button', { name: 'Claude Code · CLI' })).toBeVisible();
    await page.getByRole('combobox', { name: 'Tools' }).selectOption('opencode');
    await page.getByRole('button', { name: 'OpenCode · Desktop' }).click();
    await expect(page.getByRole('button', { name: 'Launch', exact: true })).toBeDisabled();
    await expect(page.getByRole('button', { name: 'Apply to project' })).toBeInViewport();
    await page.getByRole('button', { name: 'Add server' }).click();
    await expect(page.getByRole('button', { name: 'Save configuration' })).toBeInViewport();
    expect(await page.locator('main').evaluate((e) => e.scrollWidth - e.clientWidth)).toBe(0);
    await page.getByRole('button', { name: 'Settings', exact: true }).click();
    await expect(page.getByRole('dialog', { name: 'Settings' })).toBeVisible();
  });

  test('preserves unsaved changes across tools and history and guards project actions', async ({ page }) => {
    await page.goto('/');
    const model = page.getByLabel('Model');
    await model.fill('new-model');
    await page.getByRole('button', { name: 'Codex', exact: true }).click();
    await page.getByRole('button', { name: 'Codex · Desktop' }).click();
    await expect(model).toHaveValue('new-model');
    await expect(page.getByRole('button', { name: 'Apply to project' })).toHaveCount(0);
    await expect(page.getByRole('button', { name: 'Apply & launch' })).toHaveCount(0);
    await expect(page.getByRole('combobox', { name: 'Switch profile' })).toBeDisabled();
    await page.goBack();
    await expect(model).toHaveValue('new-model');
    await page.getByRole('button', { name: 'Discard' }).click();
    await expect(page.getByRole('button', { name: 'Cancel' })).toBeFocused();
    await page.keyboard.press('Escape');
    await expect(page.getByRole('dialog')).toHaveCount(0);
    await expect(page.getByRole('button', { name: 'Discard' })).toBeFocused();
    await expect(model).toHaveValue('new-model');
    await page.getByRole('button', { name: 'Discard' }).click();
    await page.getByRole('dialog').getByRole('button', { name: 'Discard' }).click();
    await expect(model).toHaveValue('claude-sonnet-5-5');
    await page.getByRole('button', { name: 'Apply to project' }).click();
    await expect(page.getByText('wrote .codex/config.toml')).toHaveCount(1);
  });

  test('switches the bound profile only on confirmation and applies the selected profile', async ({ page }) => {
    await page.goto('/');
    const picker = page.getByRole('combobox', { name: 'Switch profile' });
    await picker.selectOption('personal');
    await page.getByRole('button', { name: 'Cancel' }).click();
    await expect(picker).toHaveValue('work');
    await picker.selectOption('personal');
    await page.getByRole('dialog').getByRole('button', { name: 'Switch profile' }).click();
    await expect(page.getByLabel('Model')).toHaveValue('gpt-6.3-astra');
    await expect(picker).toHaveValue('personal');
    await page.getByRole('button', { name: 'Apply to project' }).click();
    await expect(page.getByText(/saved snapshot for/)).toContainText('personal');
    await expect(page.getByText('wrote .claude/skills')).toHaveCount(0);
  });

  test('creates a profile, commits a pending skill with Ctrl+S and restores it after switching', async ({ page }) => {
    await page.goto('/');
    const picker = page.getByRole('combobox', { name: 'Switch profile' });
    await picker.selectOption({ label: '+ New profile' });
    await expect(page.getByLabel('Profile name')).toBeFocused();
    await page.getByLabel('Profile name').fill('frontend');
    await page.getByLabel('Add skill').fill('design');
    await page.keyboard.press('Control+s');
    await expect(picker).toHaveValue('frontend');
    await expect(page.getByRole('button', { name: 'Remove design' })).toBeVisible();
    await expect(page.getByLabel('Model')).toHaveCount(0);
    for (const profile of ['personal', 'frontend']) {
      await picker.selectOption(profile);
      await page.getByRole('dialog').getByRole('button', { name: 'Switch profile' }).click();
    }
    await expect(page.getByRole('button', { name: 'Remove design' })).toBeVisible();
  });

  test('expands invalid servers, supports transport changes and confirms removal', async ({ page }) => {
    await page.goto('/');
    await page.getByRole('button', { name: 'Add server' }).click();
    const name = page.getByRole('textbox', { name: 'Name', exact: true });
    await expect(name).toBeFocused();
    await page.getByRole('button', { name: /Server 3.*stdio/ }).click();
    await page.getByRole('button', { name: 'Save configuration' }).click();
    await expect(name).toBeFocused();
    await name.fill('docs');
    await page.getByRole('button', { name: 'remote', exact: true }).click();
    await page.getByRole('textbox', { name: 'URL', exact: true }).fill('https://docs.example.com/mcp');
    await page.getByRole('button', { name: 'Save configuration' }).click();
    const docs = page.getByRole('button', { name: /docs.*remote/ });
    await expect(docs).toHaveAttribute('aria-expanded', 'false');
    await docs.click();
    await page.getByRole('button', { name: 'Remove server 3' }).click();
    await page.getByRole('dialog').getByRole('button', { name: 'Remove server' }).click();
    await expect(docs).toHaveCount(0);
    await expect(page.getByRole('button', { name: 'Save configuration' })).toBeEnabled();
  });

  test('isolates draft changes in a directory copy while preserving the original profile', async ({ page }) => {
    await page.goto('/');
    const model = page.getByLabel('Model');
    await model.fill('private-model');
    await page.getByRole('button', { name: '2 bindings' }).click();
    const scope = page.getByRole('dialog');
    await expect(scope.getByText('D:\\work', { exact: true })).toBeVisible();
    await expect(scope.getByText('Active binding')).toBeVisible();
    await scope.getByRole('button', { name: 'Use a copy here' }).click();
    await expect(scope).toHaveCount(0);
    const name = page.getByLabel('Profile name');
    await expect(name).toBeFocused();
    await name.fill('private');
    await page.getByRole('button', { name: 'Save configuration' }).click();
    const profiles = page.getByRole('combobox', { name: 'Switch profile' });
    await expect(profiles).toHaveValue('private');
    await expect(page.getByRole('button', { name: '1 binding' })).toBeVisible();
    await expect(model).toHaveValue('private-model');
    await expect(page.getByRole('button', { name: /tapd.*stdio/ })).toBeVisible();
    await expect(page.getByRole('button', { name: 'Remove code-review' })).toBeVisible();
    await profiles.selectOption('work');
    await page.getByRole('dialog').getByRole('button', { name: 'Switch profile' }).click();
    await expect(model).toHaveValue('claude-sonnet-5-5');
  });

  test('keeps edits when cancelling Save as and previews which targets are configured', async ({ page }) => {
    await page.goto('/');
    const targets = page.getByRole('group', { name: 'Provider', exact: true });
    await expect(targets.getByText('./.claude/settings.local.json')).toBeVisible();
    await page.getByRole('button', { name: 'OpenCode', exact: true }).click();
    await expect(targets.getByText('Configure in the tool')).toBeVisible();
    await page.getByRole('checkbox', { name: 'Custom endpoint' }).uncheck();
    await expect(targets.getByText('Not configured')).toBeVisible();
    await page.getByRole('button', { name: 'Save as…' }).click();
    await page.getByLabel('Profile name').fill('personal');
    await page.getByRole('button', { name: 'Save configuration' }).click();
    await expect(page.getByRole('alert')).toContainText('already exists');
    await page.getByRole('button', { name: 'Cancel' }).click();
    await expect(page.getByRole('alert')).toHaveCount(0);
    await expect(page.getByRole('button', { name: 'Discard' })).toBeVisible();
    await expect(page.getByRole('checkbox', { name: 'Custom endpoint' })).not.toBeChecked();
  });

  test('shows per-project snapshots across tools and restores only the latest', async ({ page }) => {
    await page.goto('/');
    const apply = page.getByRole('button', { name: 'Apply to project' });
    await apply.click();
    await page.getByRole('button', { name: 'Codex', exact: true }).click();
    await apply.click();
    await page.getByRole('button', { name: /Project snapshots.*2/ }).click();
    const history = page.getByRole('dialog', { name: 'Project snapshots' });
    await expect(history.locator('details')).toHaveCount(2);
    await expect(history.locator('details').first()).toContainText('Codex');
    await expect(history.getByText('.codex/config.toml', { exact: true })).toBeVisible();
    await history.getByRole('button', { name: 'Undo last apply' }).click();
    const undo = page.getByRole('dialog', { name: 'Undo last apply?' });
    await expect(undo.getByRole('button', { name: 'Cancel' })).toBeFocused();
    await undo.getByRole('button', { name: 'Undo last apply' }).click();
    await expect(page.getByText('restored .codex/config.toml')).toBeVisible();
    await expect(page.getByRole('button', { name: /Project snapshots.*1/ })).toBeVisible();
  });

  test('desktop tools stay beside the editor and the action bar remains visible', async ({ page }) => {
    await page.setViewportSize({ width: 900, height: 562 });
    await page.goto('/');
    const nav = page.getByRole('navigation');
    const editor = page.getByRole('main');
    await expect(nav.getByRole('button', { name: 'Claude Code', exact: true })).toBeVisible();
    const left = (await nav.boundingBox())!;
    const right = (await editor.boundingBox())!;
    expect(left.x + left.width).toBeLessThanOrEqual(right.x);
    await page.getByRole('button', { name: 'Add server' }).click();
    await expect(page.getByRole('button', { name: 'Save configuration' })).toBeInViewport();
    await expect(nav.getByRole('button', { name: 'Antigravity' })).toBeInViewport();
    expect(await editor.evaluate((el) => el.scrollWidth - el.clientWidth)).toBe(0);
  });

  test('compact sidebar keeps the active edition and unsaved draft accessible', async ({ page }) => {
    await page.goto('/');
    const toggle = page.getByRole('button', { name: 'Toggle sidebar' });
    const nav = page.getByRole('navigation');
    await page.getByLabel('Model').fill('draft-model');
    await toggle.click();
    await expect(toggle).toHaveAttribute('aria-expanded', 'false');
    await nav.getByRole('button', { name: 'Claude Code · Desktop' }).click();
    await nav.getByRole('button', { name: 'Codex', exact: true }).click();
    await expect(nav.getByRole('button', { name: 'Codex · Desktop' })).toHaveAttribute('aria-pressed', 'true');
    await expect(page).toHaveURL(/#products\/codex\/app$/);
    await toggle.click();
    await expect(toggle).toHaveAttribute('aria-expanded', 'true');
    await expect(nav.getByText('Desktop', { exact: true })).toBeVisible();
    await expect(page.getByLabel('Model')).toHaveValue('draft-model');
  });

  test('reduced motion makes view transitions immediate', async ({ browser }) => {
    const context = await browser.newContext({ reducedMotion: 'reduce' });
    const page = await context.newPage();
    await page.goto('/');
    await expect(page.getByRole('heading', { name: 'Claude Code' })).toBeVisible();
    await page.getByRole('button', { name: 'Claude Code · Desktop' }).click();
    const style = await page.locator('main > div').evaluate((element) => {
      const computed = getComputedStyle(element);
      return { opacity: computed.opacity, transform: computed.transform };
    });
    expect(style).toEqual({ opacity: '1', transform: 'none' });
    await context.close();
  });
});
