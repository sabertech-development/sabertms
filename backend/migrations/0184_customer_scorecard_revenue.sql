-- Customer scorecard revenue visibility.
--
-- Adds permission-gated revenue storage for customer performance dashboards.
-- Revenue values are financial and must be redacted with margin fields unless
-- the operator has customer rate-field permission.

alter table customer_scorecards
    add column if not exists revenue_amount numeric;

create index if not exists customer_scorecards_revenue_amount_idx
    on customer_scorecards(company_name, customer_id)
    where revenue_amount is not null;
