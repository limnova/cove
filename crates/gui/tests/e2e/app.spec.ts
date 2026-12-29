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
