import { test, expect } from '@playwright/test';

test.describe('Cove browser demo workspace', () => {
  test('creates a profile, binds a directory, applies and undoes', async ({ page }) => {
    await page.goto('/');
    await expect(page.getByRole('heading', { name: 'Overview' })).toBeVisible();

    // Create a profile in the demo workspace.
    await page.getByRole('button', { name: 'Profiles' }).click();
    await expect(page.getByRole('heading', { name: 'Profiles' })).toBeVisible();
    await page.getByRole('button', { name: 'New profile' }).click();
    await page.getByPlaceholder('work').fill('qa-profile');
    const dialog = page.getByRole('dialog');
    await dialog.getByRole('checkbox').check();
    await dialog.getByPlaceholder('https://api.example.com').fill('https://qa.example.com');
    await dialog.getByPlaceholder('ANTHROPIC_API_KEY').fill('QA_API_KEY');
    await dialog.getByRole('button', { name: 'Create profile' }).click();

    await expect(page.getByRole('tab', { name: /qa-profile/ })).toBeVisible();
    await expect(page.getByRole('heading', { name: 'qa-profile' })).toBeVisible();

    // Bind a directory to the new profile.
    await page.getByRole('button', { name: 'Overview' }).click();
    await page.getByRole('button', { name: 'Bind directory' }).click();
    const bindDialog = page.getByRole('dialog');
    await bindDialog.getByPlaceholder('D:\\work\\project').fill('D:\\qa\\project');
    await bindDialog.getByRole('combobox').selectOption('qa-profile');
    await bindDialog.getByRole('button', { name: 'Bind directory' }).click();
    await expect(page.getByText('D:\\qa\\project')).toBeVisible();

    // Apply to a product, then undo the apply.
    await page.getByRole('button', { name: 'Products' }).click();
    await expect(page.getByRole('heading', { name: 'Products' })).toBeVisible();
    await page.getByRole('button', { name: 'Apply to project' }).click();
    await expect(page.getByText('wrote .mcp.json')).toBeVisible();
    await expect(page.getByText(/saved snapshot for/)).toBeVisible();

    await page.getByRole('button', { name: 'Undo last apply' }).click();
    await expect(page.getByText(/rolled back snapshot/)).toBeVisible();
    await expect(page.getByRole('button', { name: 'Undo last apply' })).toHaveCount(0);
  });

  test('launch applies the profile and reports the terminal launch', async ({ page }) => {
    await page.goto('/#products');
    await expect(page.getByRole('heading', { name: 'Products' })).toBeVisible();

    await page.getByRole('button', { name: 'Launch' }).click();

    await expect(page.getByText(/launched .* in a new terminal/)).toBeVisible();
    await expect(page.getByText(/wrote \.mcp\.json/)).toBeVisible();
  });
});

test('product tiles deep-link into the matching product and history works', async ({ page }) => {
  await page.goto('/');
  await page.getByRole('button', { name: /Codex/ }).click();
  await expect(page).toHaveURL(/#products\/codex$/);
  await expect(page.getByRole('heading', { name: 'Codex' })).toBeVisible();

  await page.goBack();
  await expect(page.getByRole('heading', { name: 'Overview' })).toBeVisible();
  await page.goForward();
  await expect(page.getByRole('heading', { name: 'Codex' })).toBeVisible();
});

test('unbinding a directory requires confirmation', async ({ page }) => {
  await page.goto('/');
  await page.getByRole('button', { name: 'Unbind D:\\work' }).click();
  const dialog = page.getByRole('dialog', { name: 'Unbind directory?' });
  await expect(dialog).toBeVisible();
  await expect(dialog.getByRole('button', { name: 'Cancel' })).toBeFocused();
  await dialog.getByRole('button', { name: 'Cancel' }).click();
  await expect(page.getByText('D:\\work', { exact: true })).toBeVisible();

  await page.getByRole('button', { name: 'Unbind D:\\work' }).click();
  await dialog.getByRole('button', { name: 'Unbind', exact: true }).click();
  await expect(page.getByText('D:\\work', { exact: true })).toHaveCount(0);
});

test('profile tabs support arrow-key navigation', async ({ page }) => {
  await page.goto('/#profiles');
  await page.getByRole('tab', { name: /work/ }).focus();
  await page.keyboard.press('ArrowDown');
  const personal = page.getByRole('tab', { name: /personal/ });
  await expect(personal).toBeFocused();
  await expect(personal).toHaveAttribute('aria-selected', 'true');
  await expect(page.getByRole('heading', { name: 'personal' })).toBeVisible();
});

test('profile editor guards unsaved changes and confirms deletion', async ({ page }) => {
  await page.goto('/#profiles');
  await page.getByRole('button', { name: 'Edit' }).click();
  let dialog = page.getByRole('dialog');
  const nameInput = dialog.getByLabel('Profile name');
  await expect(nameInput).toBeFocused();

  await nameInput.fill('work-renamed');
  await page.keyboard.press('Escape');
  await expect(dialog.getByRole('heading', { name: 'Discard unsaved changes?' })).toBeVisible();
  await dialog.getByRole('button', { name: 'Keep editing' }).click();
  await expect(nameInput).toHaveValue('work-renamed');

  await dialog.getByRole('button', { name: 'Cancel' }).click();
  await dialog.getByRole('button', { name: 'Discard changes' }).click();
  await expect(dialog).toHaveCount(0);

  // A profile that is still bound cannot be deleted; the dialog explains why.
  await page.getByRole('button', { name: 'Edit' }).click();
  dialog = page.getByRole('dialog');
  await dialog.getByRole('button', { name: 'Delete profile' }).click();
  await expect(dialog.getByRole('heading', { name: 'Delete profile?' })).toBeVisible();
  await expect(dialog.getByRole('button', { name: 'Delete profile' })).toBeDisabled();
  await dialog.getByRole('button', { name: 'Keep profile' }).click();
  await dialog.getByRole('button', { name: 'Cancel' }).click();
  await expect(dialog).toHaveCount(0);

  // Create an unbound profile, then delete it through the confirmation step.
  await page.getByRole('button', { name: 'New profile' }).click();
  dialog = page.getByRole('dialog');
  await dialog.getByLabel('Profile name').fill('temp-profile');
  await dialog.getByRole('button', { name: 'Create profile' }).click();
  await expect(dialog).toHaveCount(0);
  await expect(page.getByRole('heading', { name: 'temp-profile' })).toBeVisible();

  await page.getByRole('button', { name: 'Edit' }).click();
  dialog = page.getByRole('dialog');
  await dialog.getByRole('button', { name: 'Delete profile' }).click();
  await dialog.getByRole('button', { name: 'Delete profile' }).click();
  await expect(dialog).toHaveCount(0);
  await expect(page.getByRole('tab', { name: /temp-profile/ })).toHaveCount(0);
});
