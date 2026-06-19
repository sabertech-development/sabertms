import { expect, type Page, test } from '@playwright/test';

const supportEmail = 'development@sabertechlogistics.com';

test.describe('Saber Launch Starter v1 two-hour production gate', () => {
  test('keeps /tms customer safe while surfacing blocker panels and verified Starter paths', async ({ page }) => {
    await installStarterGateApiMocks(page);

    await page.goto('/tms');

    await expect(page.locator('main[aria-label="Saber Launch Starter v1"]')).toBeVisible();
    await expect(page.getByRole('heading', { name: 'Build Load / New Load' })).toBeVisible();
    await expect(page.getByText('Saber Launch Starter v1')).toBeVisible();

    await page.getByRole('button', { name: /^Plan\b/ }).click();
    await expect(page.getByText('7 day free trial')).toBeVisible();
    await expect(page.getByText('Saber Launch', { exact: true })).toBeVisible();

    await page.getByRole('button', { name: /^Settings\b/ }).click();
    await expect(page.getByRole('group', { name: 'Broker validation' })).toBeVisible();
    await expect(page.getByText('Action required')).toBeVisible();
    await expect(page.getByLabel('BOC-3 filing confirmed')).toBeVisible();

    await page.getByRole('button', { name: /^Loads\b/ }).click();
    await expect(page.getByLabel('Created Saber Launch loads')).toBeVisible();
    await expect(page.getByText('Read-only lifecycle', { exact: true })).toBeVisible();
    await expect(page.locator('strong').filter({ hasText: 'No statuses yet' })).toBeVisible();

    await page.getByRole('button', { name: /^Tracking\b/ }).click();
    await expect(page.getByRole('region', { name: 'Starter Tracking Lite' })).toBeVisible();
    await expect(page.getByLabel('Starter Tracking Lite updates').getByText('In progress')).toBeVisible();
    await expect(page.getByText('Today 17:00')).toBeVisible();
    await expect(page.getByText('Driver checked in at pickup.')).toBeVisible();
    await expect(page.getByText('Watch ETA and check-call updates.')).toBeVisible();

    await page.getByRole('button', { name: /^Push\b/ }).click();
    await expect(page.locator('em').filter({ hasText: 'Ready to post' })).toBeVisible();
    await expect(page.getByText('BID-SAB-1001')).toBeVisible();
    await expect(page.getByText('Starter Broker (starter@saber.test)')).toBeVisible();
    const pushRequestPromise = page.waitForRequest((request) =>
      request.url().includes('/api/starter-tms/stloads/push') && request.method() === 'POST',
    );
    await page.getByRole('button', { name: 'Push to STLoads' }).click();
    const pushRequest = await pushRequestPromise;
    expect(pushRequest.headers()['x-sabertms-csrf']).toBe('starter-tms.v1');
    expect(pushRequest.headers()['idempotency-key']).toBeTruthy();
    await expect(page.locator('.starter-draft-notice-success', { hasText: 'Queue to STLoads' })).toBeVisible();
    await expect(page.getByText(supportEmail)).toBeVisible();

    await page.getByRole('button', { name: /^Follow-ups\b/ }).click();
    await expect(page.getByText('No customer task queue is enabled')).toBeVisible();
    await expect(page.getByText('Support-managed for Starter v1')).toBeVisible();

    await page.getByRole('button', { name: /^Build section\b/ }).click();
    await page.getByRole('button', { name: /^Docs step\b/ }).click();
    await expect(page.getByText(/Checklist only: required paperwork is checklist, packet, and retention only/i)).toBeVisible();

    await expectForbiddenCustomerInternalsToBeHidden(page);
  });
});

async function installStarterGateApiMocks(page: Page) {
  await page.route('**/api/auth/session', async (route) => {
    await route.fulfill({
      contentType: 'application/json',
      body: JSON.stringify({
        authenticated: true,
        user: {
          id: 'starter-user-1',
          email: 'starter@saber.test',
          display_name: 'Starter Broker',
          company_name: 'Starter Co.',
          permissions: [],
        },
      }),
    });
  });

  await page.route('**/api/starter-tms/entitlement', async (route) => {
    await route.fulfill({
      contentType: 'application/json',
      body: JSON.stringify({
        allowed: true,
        state: 'trialing',
        plan: 'saber_launch',
        trial_days_remaining: 6,
      }),
    });
  });

  await page.route('**/api/starter-tms/home-summary', async (route) => {
    await route.fulfill({
      contentType: 'application/json',
      body: JSON.stringify({
        source: 'starter_tms',
        customer_route: '/tms',
        empty: true,
        draft_count: 0,
        draft_state: 'none',
        created_load_count: 0,
        recent_loads: [],
        open_actions: [],
        account: { model: 'single_user', label: 'Starter Broker', state: 'active' },
        billing: { state: 'ready', label: 'Trial active', detail: '7 day free trial', available: true },
        mileage: { state: 'ready', label: 'Mileage estimates', detail: 'Available', available: true },
        documents: { state: 'checklist_only', label: 'Checklist packet', detail: 'Retention only', available: true },
        audit_evidence: 'starter_gate_home_summary',
      }),
    });
  });

  await page.route('**/api/starter-tms/load-summary', async (route) => {
    await route.fulfill({
      contentType: 'application/json',
      body: JSON.stringify({
        source: 'starter_tms',
        customer_route: '/tms',
        empty: true,
        loads: [],
      }),
    });
  });

  await page.route('**/api/starter-tms/load-statuses', async (route) => {
    await route.fulfill({
      contentType: 'application/json',
      body: JSON.stringify({
        source: 'starter_tms',
        customer_route: '/tms',
        mutation_allowed: false,
        mutation_state: 'read_only_deferred',
        empty: true,
        statuses: [],
      }),
    });
  });

  await page.route('**/api/starter-tms/tracking', async (route) => {
    await route.fulfill({
      contentType: 'application/json',
      body: JSON.stringify({
        source: 'starter_tms',
        customer_route: '/tms',
        empty: false,
        tracking: [
          {
            load_id: '00000000-0000-0000-0000-000000001001',
            load_number: 'SAB-1001',
            customer_reference: 'REF-1001',
            lifecycle_label: 'In progress',
            eta: 'Today 17:00',
            check_call_note: 'Driver checked in at pickup.',
            customer_safe_next_action: 'Watch ETA and check-call updates.',
            evidence_state: 'complete',
            audit_evidence: 'company_scoped_starter_tracking_lite_snapshot',
          },
        ],
        stable_errors: [],
        audit_evidence: 'company_scoped_starter_tracking_lite_snapshot',
      }),
    });
  });

  await page.route('**/api/starter-tms/settings', async (route) => {
    await route.fulfill({
      contentType: 'application/json',
      body: JSON.stringify({
        source: 'starter_tms',
        customer_route: '/tms',
        account: {
          display_name: 'Starter Broker',
          email: 'starter@saber.test',
          phone: '555-0100',
          password_management_state: 'not_enabled',
        },
        company: {
          company_display_name: 'Starter Co.',
          primary_contact_name: 'Starter Broker',
          primary_contact_email: 'starter@saber.test',
          primary_contact_phone: '555-0100',
          billing_contact_name: 'Starter Billing',
          billing_contact_email: 'billing@saber.test',
          billing_contact_phone: '555-0101',
        },
        broker_compliance: {
          legal_business_name: null,
          mc_number: null,
          dot_number: null,
          broker_authority_status: 'unconfirmed',
          boc3_filing_confirmed: false,
          fmcsa_profile_confirmed: false,
          kyc_certification_confirmed: false,
        },
        readiness: {
          can_create_load: false,
          state: 'blocked',
          blockers: ['Broker readiness required'],
          required_fields: ['BOC-3', 'FMCSA profile', 'KYC certification'],
        },
        notifications: {
          load_created_email: true,
          status_update_email: true,
          support_update_email: true,
        },
        session_controls: {
          sign_out_available: true,
          password_change_available: false,
          password_change_state: 'not_enabled',
        },
        billing: {
          billing_contact_placeholder: true,
          stripe_customer_visible: false,
          plan_identifier_visible: false,
        },
        write_enabled: true,
      }),
    });
  });

  await page.route('**/api/starter-tms/rates', async (route) => {
    await route.fulfill({
      contentType: 'application/json',
      body: JSON.stringify({
        source: 'starter_tms',
        customer_route: '/tms',
        configuration: {
          pricing_mode: 'per_mile',
          currency: 'USD',
          linehaul_rate_cents_per_mile: 250,
          minimum_charge_cents: 50000,
          fuel_surcharge_basis_points: 0,
          accessorial_policy: 'manual_review',
          quote_expiration_days: 7,
          rate_confirmation_required: true,
          customer_quote_terms: 'Rates are estimates until the broker confirms the load.',
        },
        write_enabled: true,
        audit_evidence: 'starter_gate_rates',
      }),
    });
  });

  await page.route('**/api/starter-tms/team', async (route) => {
    await route.fulfill({
      contentType: 'application/json',
      body: JSON.stringify({
        source: 'starter_tms',
        customer_route: '/tms',
        model: 'single_user',
        seat_limit: 1,
        active_user_count: 1,
        invite_enabled: false,
        invite_state: 'not_enabled',
        user: {
          display_name: 'Starter Broker',
          email: 'starter@saber.test',
          status: 'active',
          role_label: 'Account owner',
        },
        pending_invites: [],
        disabled_users: [],
        support_next_step: 'Use this account for Saber Launch access.',
        audit_evidence: 'session_company_scoped_single_user_access',
      }),
    });
  });

  await page.route('**/api/starter-tms/support', async (route) => {
    await route.fulfill({
      contentType: 'application/json',
      body: JSON.stringify({
        source: 'starter_tms',
        customer_route: '/tms',
        contact: {
          label: 'Saber Launch support',
          email: supportEmail,
          contact_method: 'email',
        },
        categories: [
          { key: 'load_question', label: 'Load question', load_reference_recommended: true },
          { key: 'posting_help', label: 'Posting help', load_reference_recommended: true },
        ],
        load_reference: {
          label: 'Load reference',
          hint: 'Load number, customer reference, or draft reference',
          required: false,
        },
        storage_state: 'contact_instructions_only',
        message_create_enabled: false,
        validation_state: 'local_contact_instructions',
        rate_limit_state: 'not_applicable',
        next_step: 'Email support with the selected category and load reference.',
        audit_evidence: 'session_company_scoped_support_instructions',
      }),
    });
  });

  await page.route('**/api/starter-tms/usage', async (route) => {
    await route.fulfill({
      contentType: 'application/json',
      body: JSON.stringify({
        source: 'starter_tms',
        customer_route: '/tms',
        plan: 'starter',
        entitlement_state: 'trialing',
        active_tier: 'saber_launch',
        plan_label: 'Saber Launch',
        admin_build_access: false,
        billing_available: true,
        upgrade_required: false,
        upgrade_route: 'POST /api/starter-tms/billing/checkout',
        trial: {
          status: 'active',
          days: 7,
          days_remaining: 6,
          upgrade_required: false,
        },
        tiers: [
          {
            code: 'saber_launch',
            label: 'Saber Launch',
            state: 'active',
            summary: '7 day free trial',
            active: true,
            enabled: true,
            checkout_enabled: true,
          },
        ],
        limits: [],
        policies: [],
        audit_evidence: 'company_scoped_starter_usage_snapshot',
      }),
    });
  });

  await page.route('**/api/starter-tms/document-retention', async (route) => {
    await route.fulfill({
      contentType: 'application/json',
      body: JSON.stringify({
        source: 'starter_tms',
        customer_route: '/tms',
        mode: 'checklist_only',
        retention: {
          retention_days: 90,
          retention_window: '90 days',
          retention_metadata_state: 'plan_policy_only',
          checklist_state: 'browser_local_until_load_created',
          scope: 'session_company_only',
        },
        uploads: {
          uploads_enabled: false,
          upload_state: 'not_enabled',
          file_records_created: false,
          document_upload_required: false,
          malware_scan_state: 'not_applicable_no_uploads',
          storage_state: 'no_stored_starter_files',
        },
        cleanup: {
          delete_enabled: false,
          restore_enabled: false,
          cleanup_job_enabled: false,
          cleanup_state: 'not_applicable_no_stored_files',
          legal_hold_state: 'not_applicable_no_stored_files',
          cross_company_scope: 'not_applicable',
        },
        stable_errors: [],
        audit_evidence: 'session_company_scoped_document_retention_policy',
      }),
    });
  });

  await page.route('**/api/starter-tms/stloads', async (route) => {
    await route.fulfill({
      contentType: 'application/json',
      body: JSON.stringify({
        source: 'starter_tms',
        customer_route: '/tms',
        target_state: 'configured',
        loads: [
          {
            load_id: '00000000-0000-0000-0000-000000001001',
            load_number: 'SAB-1001',
            customer_reference: 'REF-1001',
            posting_state: 'ready_to_post',
            posting_label: 'Ready to post',
            next_action: 'Push to STLoads',
            bid_number: 'BID-SAB-1001',
            broker_contact: {
              name: 'Starter Broker',
              email: 'starter@saber.test',
              phone: '555-0100',
            },
            actions: ['Push to STLoads', 'Queue to STLoads'],
            stable_errors: [],
          },
        ],
        stable_errors: [],
        audit_evidence: 'company_scoped_starter_stloads_snapshot',
      }),
    });
  });

  await page.route('**/api/starter-tms/stloads/push', async (route) => {
    await route.fulfill({
      status: 202,
      contentType: 'application/json',
      body: JSON.stringify({
        source: 'starter_tms',
        customer_route: '/tms',
        load_id: '00000000-0000-0000-0000-000000001001',
        status: 'queued',
        label: 'Queue to STLoads',
        message: 'Queue to STLoads',
        audit_evidence: 'company_scoped_starter_stloads_action',
      }),
    });
  });

  await page.route('**/api/starter-tms/observability/events', async (route) => {
    await route.fulfill({
      contentType: 'application/json',
      body: JSON.stringify({ state: 'accepted' }),
    });
  });
}

async function expectForbiddenCustomerInternalsToBeHidden(page: Page) {
  const bodyText = await page.locator('body').innerText();
  const forbiddenCopy = [
    'raw STLoads',
    'provider payload',
    'webhook',
    'SQL',
    'stack trace',
    'Feature Library',
    'margin',
    'cost',
    'IBM',
    'Docker',
    'deploy',
    'git push',
    'https://stloads-rust-frontend.28hm0zrfwqqw.us-south.codeengine.appdomain.cloud/',
  ];

  for (const forbidden of forbiddenCopy) {
    expect(bodyText).not.toContain(forbidden);
  }

  const forbiddenHrefs = [
    '/loads',
    '/load-boards',
    '/tracking',
    '/documents',
    '/tasks',
    '/dashboard',
  ];

  for (const href of forbiddenHrefs) {
    await expect(page.locator(`a[href="${href}"]`)).toHaveCount(0);
  }
}
