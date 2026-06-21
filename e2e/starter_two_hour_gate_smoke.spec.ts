import { expect, type Page, test } from '@playwright/test';

const productRoutes = [
  '/operations',
  '/search',
  '/dashboard',
  '/loads',
  '/tasks',
  '/load-boards',
  '/tracking',
  '/ltl-orders',
  '/edi',
  '/documents',
  '/document-templates',
  '/customers',
  '/shippers',
  '/assets',
  '/carriers',
  '/locations',
  '/rates',
  '/reporting',
  '/accounting',
  '/factoring',
  '/carrier-payments',
  '/ifta',
  '/fuel',
  '/settings',
  '/integrations',
  '/compliance',
  '/audit',
  '/search-quality',
  '/help',
  '/messages',
  '/contact-log',
];

test.describe('Unified Saber TMS shell browser smoke', () => {
  for (const viewport of [
    { name: 'desktop', width: 1440, height: 960 },
    { name: 'tablet', width: 900, height: 1180 },
    { name: 'mobile', width: 390, height: 844 },
  ]) {
    test(`keeps the customer TMS shell polished and wired on ${viewport.name}`, async ({ page }) => {
      await installUnifiedTmsApiMocks(page);
      await page.setViewportSize({ width: viewport.width, height: viewport.height });

      await page.goto('/tms');

      await expect(page.locator('main.app-shell')).toBeVisible();
      await expect(page.getByLabel('Saber TMS product navigation')).toBeVisible();
      await expect(page.locator('.top-command')).toBeVisible();
      await expect(page.getByLabel('Saber TMS').getByText('SABER TMS')).toBeVisible();
      const topActions = page.locator('.top-command .top-actions');
      await expect(topActions.getByRole('button', { name: 'Refresh', exact: true })).toBeVisible();
      await expect(topActions.getByRole('button', { name: 'New Load', exact: true })).toBeVisible();

      for (const route of productRoutes) {
        await expect(page.locator(`.side-nav a[href="${route}"]`), `missing product route ${route}`).toHaveCount(1);
      }

      await expect(page.locator('.side-nav a[href="/saber-admin/feature-library"]')).toHaveCount(0);
      await expect(page.locator('.side-nav a[href="/saber-admin"]')).toHaveCount(0);
      await expectNoOverlappingTmsControls(page);

      await page.locator('.side-nav a[href="/loads"]').click();
      await expect(page).toHaveURL(/\/loads$/);
      await expect(page.locator('main.app-shell')).toBeVisible();
      await expectNoOverlappingTmsControls(page);

      await topActions.getByRole('button', { name: 'New Load', exact: true }).click();
      await expect(page).toHaveURL(/\/loads\/new$/);
      await expect(page.locator('main.app-shell')).toBeVisible();
      await expectNoOverlappingTmsControls(page);

      const reload = page.waitForLoadState('domcontentloaded');
      await topActions.getByRole('button', { name: 'Refresh', exact: true }).click();
      await reload;
      await expect(page.locator('main.app-shell')).toBeVisible();
      await expectNoOverlappingTmsControls(page);

      await expectForbiddenCustomerInternalsToBeHidden(page);
    });
  }
});

async function installUnifiedTmsApiMocks(page: Page) {
  await page.route('**/api/**', async (route) => {
    await route.fulfill({
      contentType: 'application/json',
      body: JSON.stringify({
        source: 'unified_tms_smoke',
        records: [],
        rows: [],
        loads: [],
        tasks: [],
        results: [],
        next_cursor: null,
      }),
    });
  });

  await page.route('**/api/auth/session', async (route) => {
    await route.fulfill({
      contentType: 'application/json',
      body: JSON.stringify({
        authenticated: true,
        user: {
          id: 'customer-user-1',
          email: 'customer@saber.test',
          display_name: 'Customer Broker',
          company_name: 'Saber Tech Internal',
          permissions: [],
        },
      }),
    });
  });

  await page.route('**/api/search**', async (route) => {
    await route.fulfill({
      contentType: 'application/json',
      body: JSON.stringify({
        results: [],
        next_cursor: null,
      }),
    });
  });
}

async function expectNoOverlappingTmsControls(page: Page) {
  const badControls = await page
    .locator('.side-nav a, .top-command button, .top-command input')
    .evaluateAll((elements) => {
      const viewportWidth = window.innerWidth;
      return elements
        .map((element) => {
          const rect = element.getBoundingClientRect();
          const style = window.getComputedStyle(element);
          return {
            text: (element.textContent || element.getAttribute('aria-label') || '').trim(),
            width: rect.width,
            height: rect.height,
            left: rect.left,
            right: rect.right,
            visible: style.visibility !== 'hidden' && style.display !== 'none',
            intersectsViewport: rect.right > 0 && rect.left < viewportWidth,
          };
        })
        .filter((item) => item.visible && item.intersectsViewport)
        .filter((item) => item.width < 24 || item.height < 24 || item.left < -1 || item.right > viewportWidth + 1)
        .map((item) => item.text);
    });

  expect(badControls, 'Visible TMS controls should be tappable and inside the viewport').toEqual([]);
}

async function expectForbiddenCustomerInternalsToBeHidden(page: Page) {
  const bodyText = await page.locator('body').innerText();
  const forbiddenCopy = [
    'raw STLoads',
    'provider payload',
    'webhook internals',
    'SQL',
    'stack trace',
    'Feature Library',
    'Stripe secret',
    'price id',
    'IBM',
    'Docker',
    'deploy',
    'git push',
    'https://stloads-rust-frontend.28hm0zrfwqqw.us-south.codeengine.appdomain.cloud/',
  ];

  for (const forbidden of forbiddenCopy) {
    expect(bodyText).not.toContain(forbidden);
  }
}
