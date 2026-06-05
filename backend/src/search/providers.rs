use std::{future::Future, pin::Pin};

use chrono::{DateTime, Utc};
use sqlx::{FromRow, PgPool};
use tracing::{info_span, Instrument};
use uuid::Uuid;

use crate::{
    api::search_types::{
        MatchedField, SearchAction, SearchActivity, SearchActivityCount, SearchResult,
        SearchResultSource, SearchResultType, SearchScope,
    },
    search::query::SearchQuerySpec,
};

pub type SearchProviderFuture<'a> =
    Pin<Box<dyn Future<Output = Result<Vec<SearchResult>, sqlx::Error>> + Send + 'a>>;

pub trait SearchProvider: Send + Sync {
    fn name(&self) -> &'static str {
        provider_name(self.scope())
    }
    fn scope(&self) -> SearchScope;
    fn permission(&self) -> &'static str;
    fn includes_scope(&self, scope: SearchScope) -> bool;
    fn search<'a>(&'a self, db: &'a PgPool, query: &'a SearchQuerySpec)
        -> SearchProviderFuture<'a>;
}

pub fn provider_name(scope: SearchScope) -> &'static str {
    match scope {
        SearchScope::All => "all",
        SearchScope::Loads => "loads",
        SearchScope::Events => "events",
        SearchScope::Customers => "customers",
        SearchScope::Carriers => "carriers",
        SearchScope::Locations => "locations",
        SearchScope::Contacts => "contacts",
        SearchScope::Documents => "documents",
        SearchScope::Messages => "messages",
        SearchScope::Invoices => "invoices",
        SearchScope::Tasks => "tasks",
        SearchScope::Loadboard => "loadboard",
        SearchScope::Network => "network",
    }
}

pub fn registered_providers() -> Vec<Box<dyn SearchProvider>> {
    vec![
        Box::new(LoadSearchProvider),
        Box::new(EventSearchProvider),
        Box::new(CustomerSearchProvider),
        Box::new(CarrierSearchProvider),
        Box::new(LocationSearchProvider),
        Box::new(ContactSearchProvider),
        Box::new(DocumentSearchProvider),
        Box::new(MessageSearchProvider),
        Box::new(InvoiceSearchProvider),
        Box::new(TaskSearchProvider),
        Box::new(LoadboardSearchProvider),
    ]
}

macro_rules! boxed_query {
    ($body:expr) => {
        Box::pin(async move { $body.await })
    };
}

fn database_query_span(provider: &'static str, scope: SearchScope) -> tracing::Span {
    info_span!(
        "search.database_query",
        provider = provider,
        scope = provider_name(scope)
    )
}

fn normalized_pattern<'a>(term: &'a str, pattern: &'a str) -> Option<&'a str> {
    (!term.trim().is_empty()).then_some(pattern)
}

fn activity(
    last_touched_at: DateTime<Utc>,
    last_update_source: SearchResultSource,
    counts: impl IntoIterator<Item = (&'static str, usize)>,
) -> SearchActivity {
    SearchActivity {
        last_touched_at,
        last_update_source,
        counts: counts
            .into_iter()
            .filter(|(_, value)| *value > 0)
            .map(|(label, value)| SearchActivityCount {
                label: label.to_string(),
                value,
            })
            .collect(),
    }
}

#[derive(Debug, FromRow)]
pub(crate) struct LoadMatch {
    pub id: Uuid,
    pub load_number: String,
    pub status: String,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, FromRow)]
pub(crate) struct EventMatch {
    pub id: Uuid,
    pub load_id: Uuid,
    pub load_number: String,
    pub event_type: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, FromRow)]
pub(crate) struct CustomerMatch {
    pub id: Uuid,
    pub name: String,
    pub status: String,
    pub legal_name: Option<String>,
    pub dba_name: Option<String>,
    pub account_owner: Option<String>,
    pub external_ref: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub contact_name: Option<String>,
    pub location_city: Option<String>,
    pub location_state: Option<String>,
    pub external_identifier_match: Option<String>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, FromRow)]
pub(crate) struct CarrierMatch {
    pub id: Uuid,
    pub name: String,
    pub status: String,
    pub mc_number: Option<String>,
    pub dot_number: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub equipment_profile: Vec<String>,
    pub capacity_label: Option<String>,
    pub preferred_regions: Option<String>,
    pub recurring_capacity: Option<String>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, FromRow)]
pub(crate) struct LocationMatch {
    pub id: Uuid,
    pub name: String,
    pub city: Option<String>,
    pub state: Option<String>,
    pub postal_code: Option<String>,
    pub country: String,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, FromRow)]
pub(crate) struct ContactMatch {
    pub id: Uuid,
    pub entity_type: String,
    pub name: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub role: Option<String>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, FromRow)]
pub(crate) struct DocumentMatch {
    pub id: Uuid,
    pub file_name: String,
    pub document_type: String,
    pub status: String,
    pub entity_type: String,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, FromRow)]
pub(crate) struct MessageMatch {
    pub id: Uuid,
    pub subject: String,
    pub body_snippet: Option<String>,
    pub channel: String,
    pub status: String,
    pub entity_type: String,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, FromRow)]
pub(crate) struct InvoiceMatch {
    pub id: Uuid,
    pub invoice_number: String,
    pub status: String,
    pub total_amount: String,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, FromRow)]
pub(crate) struct TaskMatch {
    pub id: Uuid,
    pub title: String,
    pub status: String,
    pub entity_type: String,
    pub due_at: Option<DateTime<Utc>>,
    pub updated_at: DateTime<Utc>,
}

pub struct LoadSearchProvider;
pub struct EventSearchProvider;
pub struct CustomerSearchProvider;
pub struct CarrierSearchProvider;
pub struct LocationSearchProvider;
pub struct ContactSearchProvider;
pub struct DocumentSearchProvider;
pub struct MessageSearchProvider;
pub struct InvoiceSearchProvider;
pub struct TaskSearchProvider;
pub struct LoadboardSearchProvider;

impl SearchProvider for LoadSearchProvider {
    fn scope(&self) -> SearchScope {
        SearchScope::Loads
    }

    fn permission(&self) -> &'static str {
        "search.loads"
    }

    fn includes_scope(&self, scope: SearchScope) -> bool {
        scope.includes_loads()
    }

    fn search<'a>(
        &'a self,
        db: &'a PgPool,
        query: &'a SearchQuerySpec,
    ) -> SearchProviderFuture<'a> {
        boxed_query!(async move {
            sqlx::query_as::<_, LoadMatch>(
                r#"
                select id, load_number, status, updated_at
                from loads
                where (load_number ilike $1 escape '\'
                   or ($6::text is not null and regexp_replace(load_number, '[^[:alnum:]]', '', 'g') ilike $6 escape '\')
                  or status ilike $1 escape '\')
                  and ($2::text is null or status ilike $2 escape '\')
                  and ($3::timestamptz is null or updated_at >= $3)
                  and ($4::timestamptz is null or updated_at <= $4)
                  and ($7::text is null or company_name = $7)
                order by updated_at desc
                limit $5
                "#,
            )
            .bind(&query.pattern)
            .bind(&query.status_pattern)
            .bind(query.date_from)
            .bind(query.date_to)
            .bind(query.provider_limit())
            .bind(normalized_pattern(&query.compact_term, &query.compact_pattern))
            .bind(&query.company_name)
            .fetch_all(db)
            .instrument(database_query_span(self.name(), self.scope()))
            .await
            .map(|rows| rows.into_iter().map(load_result).collect())
        })
    }
}

impl SearchProvider for EventSearchProvider {
    fn scope(&self) -> SearchScope {
        SearchScope::Events
    }

    fn permission(&self) -> &'static str {
        "search.admin"
    }

    fn includes_scope(&self, scope: SearchScope) -> bool {
        scope.includes_events()
    }

    fn search<'a>(
        &'a self,
        db: &'a PgPool,
        query: &'a SearchQuerySpec,
    ) -> SearchProviderFuture<'a> {
        boxed_query!(async move {
            sqlx::query_as::<_, EventMatch>(
                r#"
                select load_events.id, load_events.load_id, loads.load_number,
                       load_events.event_type, load_events.created_at
                from load_events
                join loads on loads.id = load_events.load_id
                where (load_events.event_type ilike $1 escape '\'
                   or load_events.event_data::text ilike $1 escape '\'
                   or loads.load_number ilike $1 escape '\'
                  or ($6::text is not null and regexp_replace(loads.load_number, '[^[:alnum:]]', '', 'g') ilike $6 escape '\'))
                  and ($2::text is null or load_events.event_type ilike $2 escape '\')
                  and ($3::timestamptz is null or load_events.created_at >= $3)
                  and ($4::timestamptz is null or load_events.created_at <= $4)
                  and ($7::text is null or loads.company_name = $7)
                order by load_events.created_at desc
                limit $5
                "#,
            )
            .bind(&query.pattern)
            .bind(&query.status_pattern)
            .bind(query.date_from)
            .bind(query.date_to)
            .bind(query.provider_limit())
            .bind(normalized_pattern(&query.compact_term, &query.compact_pattern))
            .bind(&query.company_name)
            .fetch_all(db)
            .instrument(database_query_span(self.name(), self.scope()))
            .await
            .map(|rows| rows.into_iter().map(event_result).collect())
        })
    }
}

impl SearchProvider for CustomerSearchProvider {
    fn scope(&self) -> SearchScope {
        SearchScope::Customers
    }

    fn permission(&self) -> &'static str {
        "search.network"
    }

    fn includes_scope(&self, scope: SearchScope) -> bool {
        scope.includes_customers()
    }

    fn search<'a>(
        &'a self,
        db: &'a PgPool,
        query: &'a SearchQuerySpec,
    ) -> SearchProviderFuture<'a> {
        boxed_query!(async move {
            sqlx::query_as::<_, CustomerMatch>(
                r#"
                select id,
                       name,
                       status,
                       legal_name,
                       dba_name,
                       account_owner,
                       external_ref,
                       email,
                       phone,
                       (
                           select contact.name
                           from contacts contact
                           where contact.company_name = customers.company_name
                             and contact.entity_type = 'customer'
                             and contact.entity_id = customers.id
                             and contact.active
                           order by contact.updated_at desc, contact.id desc
                           limit 1
                       ) as contact_name,
                       (
                           select location.city
                           from locations location
                           where location.company_name = customers.company_name
                             and location.entity_type = 'customer'
                             and location.entity_id = customers.id
                           order by location.updated_at desc, location.id desc
                           limit 1
                       ) as location_city,
                       (
                           select location.state
                           from locations location
                           where location.company_name = customers.company_name
                             and location.entity_type = 'customer'
                             and location.entity_id = customers.id
                           order by location.updated_at desc, location.id desc
                           limit 1
                       ) as location_state,
                       case
                           when exists (
                               select 1
                               from customer_external_identifiers identifier
                               where identifier.company_name = customers.company_name
                                 and identifier.customer_id = customers.id
                                 and (
                                     identifier.identifier_value ilike $1 escape '\'
                                     or identifier.display_label ilike $1 escape '\'
                                     or identifier.identifier_type ilike $1 escape '\'
                                 )
                           ) then 'Matched external identifier'
                       end as external_identifier_match,
                       customers.updated_at
                from customers
                where (name ilike $1 escape '\'
                   or legal_name ilike $1 escape '\'
                   or dba_name ilike $1 escape '\'
                   or account_owner ilike $1 escape '\'
                   or status ilike $1 escape '\'
                   or external_ref ilike $1 escape '\'
                   or email ilike $1 escape '\'
                   or lower(trim(email)) ilike lower($1) escape '\'
                   or phone ilike $1 escape '\'
                   or ($6::text is not null and regexp_replace(coalesce(phone, ''), '[^0-9]', '', 'g') ilike $6 escape '\')
                   or exists (
                       select 1
                       from contacts contact
                       where contact.company_name = customers.company_name
                         and contact.entity_type = 'customer'
                         and contact.entity_id = customers.id
                         and contact.active
                         and (
                             contact.name ilike $1 escape '\'
                             or contact.email ilike $1 escape '\'
                             or lower(trim(contact.email)) ilike lower($1) escape '\'
                             or contact.phone ilike $1 escape '\'
                             or contact.role ilike $1 escape '\'
                             or ($6::text is not null and regexp_replace(coalesce(contact.phone, ''), '[^0-9]', '', 'g') ilike $6 escape '\')
                         )
                   )
                   or exists (
                       select 1
                       from locations location
                       where location.company_name = customers.company_name
                         and location.entity_type = 'customer'
                         and location.entity_id = customers.id
                         and (
                             location.name ilike $1 escape '\'
                             or location.city ilike $1 escape '\'
                             or location.state ilike $1 escape '\'
                             or location.postal_code ilike $1 escape '\'
                         )
                   )
                   or exists (
                       select 1
                       from customer_external_identifiers identifier
                       where identifier.company_name = customers.company_name
                         and identifier.customer_id = customers.id
                         and (
                             identifier.identifier_value ilike $1 escape '\'
                             or identifier.display_label ilike $1 escape '\'
                             or identifier.identifier_type ilike $1 escape '\'
                         )
                   ))
                  and ($2::text is null or status ilike $2 escape '\')
                  and ($3::timestamptz is null or updated_at >= $3)
                  and ($4::timestamptz is null or updated_at <= $4)
                  and ($7::text is null or company_name = $7)
                order by updated_at desc
                limit $5
                "#,
            )
            .bind(&query.pattern)
            .bind(&query.status_pattern)
            .bind(query.date_from)
            .bind(query.date_to)
            .bind(query.provider_limit())
            .bind(normalized_pattern(&query.digits_term, &query.digits_pattern))
            .bind(&query.company_name)
            .fetch_all(db)
            .instrument(database_query_span(self.name(), self.scope()))
            .await
            .map(|rows| rows.into_iter().map(customer_result).collect())
        })
    }
}

impl SearchProvider for CarrierSearchProvider {
    fn scope(&self) -> SearchScope {
        SearchScope::Carriers
    }

    fn permission(&self) -> &'static str {
        "search.network"
    }

    fn includes_scope(&self, scope: SearchScope) -> bool {
        scope.includes_carriers()
    }

    fn search<'a>(
        &'a self,
        db: &'a PgPool,
        query: &'a SearchQuerySpec,
    ) -> SearchProviderFuture<'a> {
        boxed_query!(async move {
            sqlx::query_as::<_, CarrierMatch>(
                r#"
                select id,
                       name,
                       status,
                       mc_number,
                       dot_number,
                       email,
                       phone,
                       coalesce(carrier_equipment_profile, array[]::text[]) as equipment_profile,
                       case
                           when equipment_count is not null and available_capacity is not null then equipment_count::text || ' trucks / ' || available_capacity::text || ' available'
                           when equipment_count is not null then equipment_count::text || ' trucks'
                           when available_capacity is not null then available_capacity::text || ' available'
                           else null
                       end as capacity_label,
                       preferred_regions,
                       recurring_capacity,
                       updated_at
                from carriers
                where (name ilike $1 escape '\'
                   or status ilike $1 escape '\'
                   or mc_number ilike $1 escape '\'
                   or ($6::text is not null and regexp_replace(coalesce(mc_number, ''), '[^0-9]', '', 'g') ilike $6 escape '\')
                   or dot_number ilike $1 escape '\'
                   or ($6::text is not null and regexp_replace(coalesce(dot_number, ''), '[^0-9]', '', 'g') ilike $6 escape '\')
                   or email ilike $1 escape '\'
                   or lower(trim(email)) ilike lower($1) escape '\'
                   or phone ilike $1 escape '\'
                   or array_to_string(carrier_equipment_profile, ' ') ilike $1 escape '\'
                   or recurring_capacity ilike $1 escape '\'
                   or seasonal_capacity ilike $1 escape '\'
                   or preferred_regions ilike $1 escape '\'
                   or capacity_notes ilike $1 escape '\'
                  or ($6::text is not null and regexp_replace(coalesce(phone, ''), '[^0-9]', '', 'g') ilike $6 escape '\'))
                  and ($2::text is null or status ilike $2 escape '\')
                  and ($3::timestamptz is null or updated_at >= $3)
                  and ($4::timestamptz is null or updated_at <= $4)
                  and ($7::text is null or company_name = $7)
                order by updated_at desc
                limit $5
                "#,
            )
            .bind(&query.pattern)
            .bind(&query.status_pattern)
            .bind(query.date_from)
            .bind(query.date_to)
            .bind(query.provider_limit())
            .bind(normalized_pattern(&query.digits_term, &query.digits_pattern))
            .bind(&query.company_name)
            .fetch_all(db)
            .instrument(database_query_span(self.name(), self.scope()))
            .await
            .map(|rows| rows.into_iter().map(carrier_result).collect())
        })
    }
}

impl SearchProvider for LocationSearchProvider {
    fn scope(&self) -> SearchScope {
        SearchScope::Locations
    }

    fn permission(&self) -> &'static str {
        "search.network"
    }

    fn includes_scope(&self, scope: SearchScope) -> bool {
        scope.includes_locations()
    }

    fn search<'a>(
        &'a self,
        db: &'a PgPool,
        query: &'a SearchQuerySpec,
    ) -> SearchProviderFuture<'a> {
        boxed_query!(async move {
            sqlx::query_as::<_, LocationMatch>(
                r#"
                select id, name, city, state, postal_code, country, updated_at
                from locations
                where (name ilike $1 escape '\'
                   or city ilike $1 escape '\'
                   or state ilike $1 escape '\'
                   or postal_code ilike $1 escape '\'
                   or country ilike $1 escape '\'
                   or (
                        $6::text is not null
                        and city ilike $6 escape '\'
                        and (state ilike $7 escape '\' or state ilike $8 escape '\')
                   ))
                  and ($2::text is null or country ilike $2 escape '\')
                  and ($3::timestamptz is null or updated_at >= $3)
                  and ($4::timestamptz is null or updated_at <= $4)
                  and ($9::text is null or company_name = $9)
                order by updated_at desc
                limit $5
                "#,
            )
            .bind(&query.pattern)
            .bind(&query.status_pattern)
            .bind(query.date_from)
            .bind(query.date_to)
            .bind(query.provider_limit())
            .bind(
                query
                    .city_state
                    .as_ref()
                    .map(|value| value.city_pattern.as_str()),
            )
            .bind(
                query
                    .city_state
                    .as_ref()
                    .map(|value| value.state_abbrev_pattern.as_str()),
            )
            .bind(
                query
                    .city_state
                    .as_ref()
                    .map(|value| value.state_name_pattern.as_str()),
            )
            .bind(&query.company_name)
            .fetch_all(db)
            .instrument(database_query_span(self.name(), self.scope()))
            .await
            .map(|rows| rows.into_iter().map(location_result).collect())
        })
    }
}

impl SearchProvider for ContactSearchProvider {
    fn scope(&self) -> SearchScope {
        SearchScope::Contacts
    }

    fn permission(&self) -> &'static str {
        "search.network"
    }

    fn includes_scope(&self, scope: SearchScope) -> bool {
        scope.includes_contacts()
    }

    fn search<'a>(
        &'a self,
        db: &'a PgPool,
        query: &'a SearchQuerySpec,
    ) -> SearchProviderFuture<'a> {
        boxed_query!(async move {
            sqlx::query_as::<_, ContactMatch>(
                r#"
                select id, entity_type, name, email, phone, role, updated_at
                from contacts
                where (name ilike $1 escape '\'
                   or entity_type ilike $1 escape '\'
                   or email ilike $1 escape '\'
                   or lower(trim(email)) ilike lower($1) escape '\'
                   or phone ilike $1 escape '\'
                   or ($6::text is not null and regexp_replace(coalesce(phone, ''), '[^0-9]', '', 'g') ilike $6 escape '\')
                  or role ilike $1 escape '\')
                  and ($2::text is null or role ilike $2 escape '\')
                  and ($3::timestamptz is null or updated_at >= $3)
                  and ($4::timestamptz is null or updated_at <= $4)
                  and ($7::text is null or company_name = $7)
                order by updated_at desc
                limit $5
                "#,
            )
            .bind(&query.pattern)
            .bind(&query.status_pattern)
            .bind(query.date_from)
            .bind(query.date_to)
            .bind(query.provider_limit())
            .bind(normalized_pattern(&query.digits_term, &query.digits_pattern))
            .bind(&query.company_name)
            .fetch_all(db)
            .instrument(database_query_span(self.name(), self.scope()))
            .await
            .map(|rows| rows.into_iter().map(contact_result).collect())
        })
    }
}

impl SearchProvider for DocumentSearchProvider {
    fn scope(&self) -> SearchScope {
        SearchScope::Documents
    }

    fn permission(&self) -> &'static str {
        "search.documents"
    }

    fn includes_scope(&self, scope: SearchScope) -> bool {
        matches!(scope, SearchScope::All | SearchScope::Documents)
    }

    fn search<'a>(
        &'a self,
        db: &'a PgPool,
        query: &'a SearchQuerySpec,
    ) -> SearchProviderFuture<'a> {
        boxed_query!(async move {
            sqlx::query_as::<_, DocumentMatch>(
                r#"
                select id, file_name, document_type, status, entity_type, updated_at
                from documents
                where (file_name ilike $1 escape '\'
                   or document_type ilike $1 escape '\'
                   or status ilike $1 escape '\'
                  or entity_type ilike $1 escape '\')
                  and ($2::text is null or status ilike $2 escape '\')
                  and ($3::timestamptz is null or updated_at >= $3)
                  and ($4::timestamptz is null or updated_at <= $4)
                  and ($6::text is null or company_name = $6)
                order by updated_at desc
                limit $5
                "#,
            )
            .bind(&query.pattern)
            .bind(&query.status_pattern)
            .bind(query.date_from)
            .bind(query.date_to)
            .bind(query.provider_limit())
            .bind(&query.company_name)
            .fetch_all(db)
            .instrument(database_query_span(self.name(), self.scope()))
            .await
            .map(|rows| rows.into_iter().map(document_result).collect())
        })
    }
}

impl SearchProvider for MessageSearchProvider {
    fn scope(&self) -> SearchScope {
        SearchScope::Messages
    }

    fn permission(&self) -> &'static str {
        "search.documents"
    }

    fn includes_scope(&self, scope: SearchScope) -> bool {
        matches!(scope, SearchScope::All | SearchScope::Messages)
    }

    fn search<'a>(
        &'a self,
        db: &'a PgPool,
        query: &'a SearchQuerySpec,
    ) -> SearchProviderFuture<'a> {
        boxed_query!(async move {
            sqlx::query_as::<_, MessageMatch>(
                r#"
                select id, subject, left(body, 160) as body_snippet, channel, status, entity_type, updated_at
                from messages
                where (subject ilike $1 escape '\'
                   or body ilike $1 escape '\'
                   or channel ilike $1 escape '\'
                   or status ilike $1 escape '\'
                  or entity_type ilike $1 escape '\')
                  and ($2::text is null or status ilike $2 escape '\')
                  and ($3::timestamptz is null or updated_at >= $3)
                  and ($4::timestamptz is null or updated_at <= $4)
                  and ($6::text is null or company_name = $6)
                order by updated_at desc
                limit $5
                "#,
            )
            .bind(&query.pattern)
            .bind(&query.status_pattern)
            .bind(query.date_from)
            .bind(query.date_to)
            .bind(query.provider_limit())
            .bind(&query.company_name)
            .fetch_all(db)
            .instrument(database_query_span(self.name(), self.scope()))
            .await
            .map(|rows| rows.into_iter().map(message_result).collect())
        })
    }
}

impl SearchProvider for InvoiceSearchProvider {
    fn scope(&self) -> SearchScope {
        SearchScope::Invoices
    }

    fn permission(&self) -> &'static str {
        "search.accounting"
    }

    fn includes_scope(&self, scope: SearchScope) -> bool {
        matches!(scope, SearchScope::All | SearchScope::Invoices)
    }

    fn search<'a>(
        &'a self,
        db: &'a PgPool,
        query: &'a SearchQuerySpec,
    ) -> SearchProviderFuture<'a> {
        boxed_query!(async move {
            sqlx::query_as::<_, InvoiceMatch>(
                r#"
                select id, invoice_number, status, total_amount::text as total_amount, updated_at
                from invoices
                where (invoice_number ilike $1 escape '\'
                  or status ilike $1 escape '\')
                  and ($2::text is null or status ilike $2 escape '\')
                  and ($3::timestamptz is null or updated_at >= $3)
                  and ($4::timestamptz is null or updated_at <= $4)
                  and ($6::text is null or company_name = $6)
                order by updated_at desc
                limit $5
                "#,
            )
            .bind(&query.pattern)
            .bind(&query.status_pattern)
            .bind(query.date_from)
            .bind(query.date_to)
            .bind(query.provider_limit())
            .bind(&query.company_name)
            .fetch_all(db)
            .instrument(database_query_span(self.name(), self.scope()))
            .await
            .map(|rows| rows.into_iter().map(invoice_result).collect())
        })
    }
}

impl SearchProvider for TaskSearchProvider {
    fn scope(&self) -> SearchScope {
        SearchScope::Tasks
    }

    fn permission(&self) -> &'static str {
        "search.read"
    }

    fn includes_scope(&self, scope: SearchScope) -> bool {
        matches!(scope, SearchScope::All | SearchScope::Tasks)
    }

    fn search<'a>(
        &'a self,
        db: &'a PgPool,
        query: &'a SearchQuerySpec,
    ) -> SearchProviderFuture<'a> {
        boxed_query!(async move {
            sqlx::query_as::<_, TaskMatch>(
                r#"
                select id, title, status, entity_type, due_at, updated_at
                from tasks
                where (title ilike $1 escape '\'
                   or status ilike $1 escape '\'
                  or entity_type ilike $1 escape '\')
                  and ($2::text is null or status ilike $2 escape '\')
                  and ($3::timestamptz is null or updated_at >= $3)
                  and ($4::timestamptz is null or updated_at <= $4)
                  and ($6::text is null or company_name = $6)
                order by updated_at desc
                limit $5
                "#,
            )
            .bind(&query.pattern)
            .bind(&query.status_pattern)
            .bind(query.date_from)
            .bind(query.date_to)
            .bind(query.provider_limit())
            .bind(&query.company_name)
            .fetch_all(db)
            .instrument(database_query_span(self.name(), self.scope()))
            .await
            .map(|rows| rows.into_iter().map(task_result).collect())
        })
    }
}

impl SearchProvider for LoadboardSearchProvider {
    fn scope(&self) -> SearchScope {
        SearchScope::Loadboard
    }

    fn permission(&self) -> &'static str {
        "search.loads"
    }

    fn includes_scope(&self, scope: SearchScope) -> bool {
        matches!(scope, SearchScope::All | SearchScope::Loadboard)
    }

    fn search<'a>(
        &'a self,
        db: &'a PgPool,
        query: &'a SearchQuerySpec,
    ) -> SearchProviderFuture<'a> {
        boxed_query!(async move {
            sqlx::query_as::<_, LoadMatch>(
                r#"
                select id, load_number, status, updated_at
                from loads
                where (load_number ilike $1 escape '\'
                   or ($6::text is not null and regexp_replace(load_number, '[^[:alnum:]]', '', 'g') ilike $6 escape '\')
                  or status ilike $1 escape '\')
                  and ($2::text is null or status ilike $2 escape '\')
                  and ($3::timestamptz is null or updated_at >= $3)
                  and ($4::timestamptz is null or updated_at <= $4)
                  and ($7::text is null or company_name = $7)
                order by updated_at desc
                limit $5
                "#,
            )
            .bind(&query.pattern)
            .bind(&query.status_pattern)
            .bind(query.date_from)
            .bind(query.date_to)
            .bind(query.provider_limit())
            .bind(normalized_pattern(&query.compact_term, &query.compact_pattern))
            .bind(&query.company_name)
            .fetch_all(db)
            .instrument(database_query_span(self.name(), self.scope()))
            .await
            .map(|rows| rows.into_iter().map(loadboard_result).collect())
        })
    }
}

pub(crate) fn load_result(load: LoadMatch) -> SearchResult {
    let matched_fields = fields([
        ("Load Number", Some(load.load_number.as_str())),
        ("Status", Some(load.status.as_str())),
    ]);
    let match_reason = match_reason(&matched_fields, "Load", &load.load_number);

    SearchResult {
        id: load.id.to_string(),
        title: load.load_number.clone(),
        result_type: SearchResultType::Load,
        status: load.status.clone(),
        reference: load.load_number,
        updated: load.updated_at,
        summary: "Saber load record".to_string(),
        match_reason,
        href: format!("/loads/{}", load.id),
        source: SearchResultSource::SaberTms,
        activity: activity(
            load.updated_at,
            SearchResultSource::SaberTms,
            [("matches", 2)],
        ),
        score: None,
        matched_fields,
        actions: Some(vec![
            action(
                "Open",
                format!("/loads/{}", load.id),
                "GET",
                None,
                "primary",
            ),
            action("Audit", "/audit", "GET", Some("search.admin"), "secondary"),
            action(
                "Push to STLoads",
                format!("/api/loadboard/stloads/push?load_id={}", load.id),
                "POST",
                Some("search.loads"),
                "secondary",
            ),
        ]),
    }
}

pub(crate) fn event_result(event: EventMatch) -> SearchResult {
    let event_title = event.event_type.replace('_', " ");
    let summary = format!("Load event for {}", event.load_id);
    let matched_fields = fields([
        ("Load Number", Some(event.load_number.as_str())),
        ("Event", Some(event_title.as_str())),
        ("Summary", Some(summary.as_str())),
    ]);
    let match_reason = match_reason(&matched_fields, "Event", &event.load_number);

    SearchResult {
        id: event.id.to_string(),
        title: event_title,
        result_type: SearchResultType::Event,
        status: "Audit".to_string(),
        reference: event.load_number,
        updated: event.created_at,
        summary,
        match_reason,
        href: "/audit".to_string(),
        source: SearchResultSource::SaberTms,
        activity: activity(
            event.created_at,
            SearchResultSource::SaberTms,
            [("events", 1)],
        ),
        score: None,
        matched_fields,
        actions: Some(vec![action(
            "Open",
            "/audit",
            "GET",
            Some("search.admin"),
            "primary",
        )]),
    }
}

pub(crate) fn customer_result(customer: CustomerMatch) -> SearchResult {
    let location_summary = city_state_summary(
        customer.location_city.clone(),
        customer.location_state.clone(),
    );
    let summary = customer_search_summary(
        customer.account_owner.clone(),
        customer.contact_name.clone(),
        location_summary.clone(),
        customer.email.clone(),
        customer.phone.clone(),
    );
    let matched_fields = fields([
        ("Customer", Some(customer.name.as_str())),
        ("Legal Name", customer.legal_name.as_deref()),
        ("DBA", customer.dba_name.as_deref()),
        ("Account Owner", customer.account_owner.as_deref()),
        ("Status", Some(customer.status.as_str())),
        ("External Ref", customer.external_ref.as_deref()),
        ("Primary Contact", customer.contact_name.as_deref()),
        ("City", customer.location_city.as_deref()),
        ("State", customer.location_state.as_deref()),
        ("Email", customer.email.as_deref()),
        ("Phone", customer.phone.as_deref()),
        (
            "External Identifier",
            customer.external_identifier_match.as_deref(),
        ),
        ("Summary", Some(summary.as_str())),
    ]);
    let match_reason = match_reason(&matched_fields, "Customer", &customer.name);

    SearchResult {
        id: customer.id.to_string(),
        title: customer.name.clone(),
        result_type: SearchResultType::Customer,
        status: customer.status,
        reference: customer
            .external_ref
            .unwrap_or_else(|| "Customer".to_string()),
        updated: customer.updated_at,
        summary,
        match_reason,
        href: format!("/customers/{}", customer.id),
        source: SearchResultSource::SaberTms,
        activity: activity(
            customer.updated_at,
            SearchResultSource::SaberTms,
            [
                (
                    "contacts",
                    usize::from(customer.email.is_some() || customer.phone.is_some()),
                ),
                ("matches", 1),
            ],
        ),
        score: None,
        matched_fields,
        actions: Some(vec![
            action(
                "Open",
                format!("/customers/{}", customer.id),
                "GET",
                None,
                "primary",
            ),
            action(
                "New Load",
                "/loads",
                "GET",
                Some("search.loads"),
                "secondary",
            ),
            action(
                "Contact",
                format!("/contact-log?entity=customer&id={}", customer.id),
                "GET",
                Some("search.network"),
                "secondary",
            ),
        ]),
    }
}

pub(crate) fn carrier_result(carrier: CarrierMatch) -> SearchResult {
    let reference = carrier_reference(carrier.mc_number.clone(), carrier.dot_number.clone());
    let contact = contact_summary(carrier.email.clone(), carrier.phone.clone());
    let equipment_summary = carrier_equipment_tags(&carrier.equipment_profile).join(", ");
    let summary = [
        Some(contact.as_str()),
        carrier.capacity_label.as_deref(),
        (!equipment_summary.is_empty()).then_some(equipment_summary.as_str()),
        carrier.preferred_regions.as_deref(),
    ]
    .into_iter()
    .flatten()
    .filter(|value| !value.trim().is_empty() && *value != "-")
    .collect::<Vec<_>>()
    .join(" | ");
    let matched_fields = fields([
        ("Carrier", Some(carrier.name.as_str())),
        ("Status", Some(carrier.status.as_str())),
        ("MC", carrier.mc_number.as_deref()),
        ("DOT", carrier.dot_number.as_deref()),
        ("Email", carrier.email.as_deref()),
        ("Phone", carrier.phone.as_deref()),
        (
            "Equipment",
            (!equipment_summary.is_empty()).then_some(equipment_summary.as_str()),
        ),
        ("Capacity", carrier.capacity_label.as_deref()),
        ("Preferred Regions", carrier.preferred_regions.as_deref()),
        ("Recurring Capacity", carrier.recurring_capacity.as_deref()),
        ("Summary", Some(summary.as_str())),
    ]);
    let match_reason = match_reason(&matched_fields, "Carrier", &carrier.name);

    SearchResult {
        id: carrier.id.to_string(),
        title: carrier.name.clone(),
        result_type: SearchResultType::Carrier,
        status: carrier.status,
        reference,
        updated: carrier.updated_at,
        summary,
        match_reason,
        href: format!("/carriers/{}", carrier.id),
        source: SearchResultSource::SaberTms,
        activity: activity(
            carrier.updated_at,
            SearchResultSource::SaberTms,
            [
                (
                    "identifiers",
                    usize::from(carrier.mc_number.is_some())
                        + usize::from(carrier.dot_number.is_some()),
                ),
                (
                    "contacts",
                    usize::from(carrier.email.is_some() || carrier.phone.is_some()),
                ),
                (
                    "capacity",
                    usize::from(carrier.capacity_label.is_some())
                        + usize::from(carrier.preferred_regions.is_some())
                        + usize::from(carrier.recurring_capacity.is_some()),
                ),
            ],
        ),
        score: None,
        matched_fields,
        actions: Some(vec![
            action(
                "Open",
                format!("/carriers/{}", carrier.id),
                "GET",
                None,
                "primary",
            ),
            action(
                "Assign",
                format!("/loads?carrier={}&capacity=available", carrier.id),
                "GET",
                Some("search.loads"),
                "secondary",
            ),
            action(
                "Compliance",
                "/compliance",
                "GET",
                Some("search.network"),
                "secondary",
            ),
        ]),
    }
}

fn carrier_equipment_tags(profile: &[String]) -> Vec<&'static str> {
    profile
        .iter()
        .filter_map(|code| match code.as_str() {
            "dry_van" => Some("Dry Van"),
            "reefer" => Some("Reefer"),
            "flatbed" => Some("Flatbed"),
            "step_deck" => Some("Step Deck"),
            "power_only" => Some("Power Only"),
            "box_truck" => Some("Box Truck"),
            "sprinter" => Some("Sprinter"),
            "container_chassis" => Some("Container/Chassis"),
            "hazmat_capable" => Some("Hazmat"),
            "team_capable" => Some("Team"),
            "liftgate" => Some("Liftgate"),
            "pallet_jack" => Some("Pallet Jack"),
            "temperature_controlled" => Some("Temp Controlled"),
            "high_value_capable" => Some("High Value"),
            _ => None,
        })
        .collect()
}

pub(crate) fn location_result(location: LocationMatch) -> SearchResult {
    let locality = [
        location.city.clone(),
        location.state.clone(),
        location.postal_code.clone(),
    ]
    .into_iter()
    .flatten()
    .filter(|value| !value.trim().is_empty())
    .collect::<Vec<_>>()
    .join(", ");

    let matched_fields = fields([
        ("Location", Some(location.name.as_str())),
        ("City", location.city.as_deref()),
        ("State", location.state.as_deref()),
        ("Postal Code", location.postal_code.as_deref()),
        ("Country", Some(location.country.as_str())),
        ("Summary", Some(locality.as_str())),
    ]);
    let match_reason = match_reason(&matched_fields, "Location", &location.name);

    SearchResult {
        id: location.id.to_string(),
        title: location.name.clone(),
        result_type: SearchResultType::Location,
        status: location.country,
        reference: if locality.is_empty() {
            "Location".to_string()
        } else {
            locality.clone()
        },
        updated: location.updated_at,
        summary: locality,
        match_reason,
        href: format!("/locations/{}", location.id),
        source: SearchResultSource::SaberTms,
        activity: activity(
            location.updated_at,
            SearchResultSource::SaberTms,
            [(
                "address fields",
                [
                    location.city.as_ref(),
                    location.state.as_ref(),
                    location.postal_code.as_ref(),
                ]
                .into_iter()
                .filter(|value| value.is_some())
                .count(),
            )],
        ),
        score: None,
        matched_fields,
        actions: Some(vec![
            action(
                "Open",
                format!("/locations/{}", location.id),
                "GET",
                None,
                "primary",
            ),
            action(
                "Plan Stop",
                "/loads",
                "GET",
                Some("search.loads"),
                "secondary",
            ),
        ]),
    }
}

pub(crate) fn contact_result(contact: ContactMatch) -> SearchResult {
    let summary = contact_summary(contact.email.clone(), contact.phone.clone());
    let status = contact
        .role
        .clone()
        .unwrap_or_else(|| "Contact".to_string());
    let matched_fields = fields([
        ("Contact", Some(contact.name.as_str())),
        ("Entity", Some(contact.entity_type.as_str())),
        ("Email", contact.email.as_deref()),
        ("Phone", contact.phone.as_deref()),
        ("Role", contact.role.as_deref()),
        ("Summary", Some(summary.as_str())),
    ]);
    let match_reason = match_reason(&matched_fields, "Contact", &contact.name);

    SearchResult {
        id: contact.id.to_string(),
        title: contact.name.clone(),
        result_type: SearchResultType::Contact,
        status,
        reference: contact.entity_type,
        updated: contact.updated_at,
        summary,
        match_reason,
        href: format!("/contact-log/{}", contact.id),
        source: SearchResultSource::SaberTms,
        activity: activity(
            contact.updated_at,
            SearchResultSource::SaberTms,
            [(
                "channels",
                usize::from(contact.email.is_some()) + usize::from(contact.phone.is_some()),
            )],
        ),
        score: None,
        matched_fields,
        actions: Some(vec![
            action(
                "Open",
                format!("/contact-log/{}", contact.id),
                "GET",
                None,
                "primary",
            ),
            action(
                "Log Contact",
                "/contact-log",
                "GET",
                Some("search.network"),
                "secondary",
            ),
        ]),
    }
}

pub(crate) fn document_result(document: DocumentMatch) -> SearchResult {
    let matched_fields = fields([
        ("Document", Some(document.file_name.as_str())),
        ("Document Type", Some(document.document_type.as_str())),
        ("Status", Some(document.status.as_str())),
        ("Entity", Some(document.entity_type.as_str())),
    ]);
    let match_reason = match_reason(&matched_fields, "Document", &document.file_name);

    SearchResult {
        id: document.id.to_string(),
        title: document.file_name,
        result_type: SearchResultType::Document,
        status: document.status,
        reference: document.document_type,
        updated: document.updated_at,
        summary: document.entity_type,
        match_reason,
        href: format!("/documents/{}", document.id),
        source: SearchResultSource::SaberTms,
        activity: activity(
            document.updated_at,
            SearchResultSource::SaberTms,
            [("documents", 1)],
        ),
        score: None,
        matched_fields,
        actions: Some(vec![
            action(
                "Open",
                format!("/documents/{}", document.id),
                "GET",
                None,
                "primary",
            ),
            action(
                "Download",
                format!("/documents/{}", document.id),
                "GET",
                Some("search.documents"),
                "secondary",
            ),
        ]),
    }
}

pub(crate) fn message_result(message: MessageMatch) -> SearchResult {
    let matched_fields = fields([
        ("Message", Some(message.subject.as_str())),
        ("Message Body", message.body_snippet.as_deref()),
        ("Channel", Some(message.channel.as_str())),
        ("Status", Some(message.status.as_str())),
    ]);
    let match_reason = match_reason(&matched_fields, "Message", &message.subject);

    SearchResult {
        id: message.id.to_string(),
        title: message.subject,
        result_type: SearchResultType::Message,
        status: message.status,
        reference: message.channel,
        updated: message.updated_at,
        summary: message.entity_type,
        match_reason,
        href: format!("/messages/{}", message.id),
        source: SearchResultSource::SaberTms,
        activity: activity(
            message.updated_at,
            SearchResultSource::SaberTms,
            [("messages", 1)],
        ),
        score: None,
        matched_fields,
        actions: Some(vec![action(
            "Open",
            format!("/messages/{}", message.id),
            "GET",
            None,
            "primary",
        )]),
    }
}

pub(crate) fn invoice_result(invoice: InvoiceMatch) -> SearchResult {
    let summary = format!("Total {}", invoice.total_amount);
    let matched_fields = fields([
        ("Invoice", Some(invoice.invoice_number.as_str())),
        ("Status", Some(invoice.status.as_str())),
        ("Total", Some(invoice.total_amount.as_str())),
        ("Summary", Some(summary.as_str())),
    ]);
    let match_reason = match_reason(&matched_fields, "Invoice", &invoice.invoice_number);

    SearchResult {
        id: invoice.id.to_string(),
        title: invoice.invoice_number.clone(),
        result_type: SearchResultType::Invoice,
        status: invoice.status,
        reference: invoice.invoice_number,
        updated: invoice.updated_at,
        summary,
        match_reason,
        href: format!("/accounting/invoices/{}", invoice.id),
        source: SearchResultSource::SaberTms,
        activity: activity(
            invoice.updated_at,
            SearchResultSource::SaberTms,
            [("invoices", 1)],
        ),
        score: None,
        matched_fields,
        actions: Some(vec![
            action(
                "Open",
                format!("/accounting/invoices/{}", invoice.id),
                "GET",
                None,
                "primary",
            ),
            action(
                "Mark Review",
                format!("/accounting/invoices/{}", invoice.id),
                "POST",
                Some("search.accounting"),
                "secondary",
            ),
        ]),
    }
}

pub(crate) fn task_result(task: TaskMatch) -> SearchResult {
    let summary = task
        .due_at
        .map(|due_at| format!("Due {}", due_at))
        .unwrap_or_else(|| "Task".to_string());
    let matched_fields = fields([
        ("Task", Some(task.title.as_str())),
        ("Status", Some(task.status.as_str())),
        ("Entity", Some(task.entity_type.as_str())),
        ("Summary", Some(summary.as_str())),
    ]);
    let match_reason = match_reason(&matched_fields, "Task", &task.title);

    SearchResult {
        id: task.id.to_string(),
        title: task.title,
        result_type: SearchResultType::Task,
        status: task.status,
        reference: task.entity_type,
        updated: task.updated_at,
        summary,
        match_reason,
        href: format!("/tasks/{}", task.id),
        source: SearchResultSource::SaberTms,
        activity: activity(
            task.updated_at,
            SearchResultSource::SaberTms,
            [("tasks", 1)],
        ),
        score: None,
        matched_fields,
        actions: Some(vec![action(
            "Open",
            format!("/tasks/{}", task.id),
            "GET",
            None,
            "primary",
        )]),
    }
}

pub(crate) fn loadboard_result(load: LoadMatch) -> SearchResult {
    let matched_fields = fields([
        ("Load Number", Some(load.load_number.as_str())),
        ("Status", Some(load.status.as_str())),
    ]);
    let match_reason = match_reason(&matched_fields, "Loadboard", &load.load_number);

    SearchResult {
        id: load.id.to_string(),
        title: load.load_number.clone(),
        result_type: SearchResultType::LoadboardPost,
        status: load.status,
        reference: load.load_number,
        updated: load.updated_at,
        summary: "Loadboard record".to_string(),
        match_reason,
        href: format!("/load-boards/{}", load.id),
        source: SearchResultSource::SaberTms,
        activity: activity(
            load.updated_at,
            SearchResultSource::SaberTms,
            [("loadboard", 1)],
        ),
        score: None,
        matched_fields,
        actions: Some(vec![action(
            "Open",
            format!("/load-boards/{}", load.id),
            "GET",
            None,
            "primary",
        )]),
    }
}

fn fields<'a>(
    items: impl IntoIterator<Item = (&'a str, Option<&'a str>)>,
) -> Option<Vec<MatchedField>> {
    let fields = items
        .into_iter()
        .filter_map(|(label, value)| matched_field(label, value?))
        .collect::<Vec<_>>();

    (!fields.is_empty()).then_some(fields)
}

fn matched_field(label: &str, value: &str) -> Option<MatchedField> {
    let snippet = snippet(value);
    (!snippet.is_empty()).then(|| MatchedField {
        label: label.to_string(),
        value: snippet,
    })
}

fn match_reason(
    fields: &Option<Vec<MatchedField>>,
    fallback_label: &str,
    fallback_value: &str,
) -> String {
    fields
        .as_ref()
        .and_then(|fields| fields.first())
        .map(|field| format!("Matched {}: {}", field.label, field.value))
        .unwrap_or_else(|| format!("Matched {fallback_label}: {}", snippet(fallback_value)))
}

fn snippet(value: &str) -> String {
    let trimmed = value.trim();
    const MAX_CHARS: usize = 96;
    if trimmed.chars().count() <= MAX_CHARS {
        trimmed.to_string()
    } else {
        let mut snippet = trimmed.chars().take(MAX_CHARS).collect::<String>();
        snippet.push_str("...");
        snippet
    }
}

fn carrier_reference(mc_number: Option<String>, dot_number: Option<String>) -> String {
    match (mc_number, dot_number) {
        (Some(mc), Some(dot)) => format!("MC {mc} / DOT {dot}"),
        (Some(mc), None) => format!("MC {mc}"),
        (None, Some(dot)) => format!("DOT {dot}"),
        (None, None) => "Carrier".to_string(),
    }
}

fn contact_summary(email: Option<String>, phone: Option<String>) -> String {
    [email, phone]
        .into_iter()
        .flatten()
        .filter(|value| !value.trim().is_empty())
        .collect::<Vec<_>>()
        .join(" | ")
}

fn city_state_summary(city: Option<String>, state: Option<String>) -> Option<String> {
    let city = city
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty());
    let state = state
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty());

    match (city, state) {
        (Some(city), Some(state)) => Some(format!("{city}, {state}")),
        (Some(city), None) => Some(city),
        (None, Some(state)) => Some(state),
        (None, None) => None,
    }
}

fn customer_search_summary(
    account_owner: Option<String>,
    contact_name: Option<String>,
    location: Option<String>,
    email: Option<String>,
    phone: Option<String>,
) -> String {
    let contact = contact_summary(email, phone);
    [
        account_owner
            .map(|value| format!("Owner {value}"))
            .filter(|value| value.trim() != "Owner"),
        contact_name
            .map(|value| format!("Contact {value}"))
            .filter(|value| value.trim() != "Contact"),
        location
            .map(|value| format!("Location {value}"))
            .filter(|value| value.trim() != "Location"),
        (!contact.trim().is_empty()).then_some(contact),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(" | ")
}

fn action(
    label: &str,
    href: impl Into<String>,
    method: &str,
    permission: Option<&str>,
    kind: &str,
) -> SearchAction {
    SearchAction {
        label: label.to_string(),
        href: href.into(),
        method: method.to_string(),
        permission: permission.map(str::to_string),
        kind: kind.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::search::query::SearchQueryInput;
    use chrono::TimeZone;

    fn id(value: u128) -> Uuid {
        Uuid::from_u128(value)
    }

    fn ts() -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 5, 23, 1, 0, 0).unwrap()
    }

    struct ProviderContract {
        name: &'static str,
        scope: SearchScope,
        permission: &'static str,
        included_scopes: &'static [SearchScope],
    }

    const PROVIDER_CONTRACTS: &[ProviderContract] = &[
        ProviderContract {
            name: "loads",
            scope: SearchScope::Loads,
            permission: "search.loads",
            included_scopes: &[SearchScope::All, SearchScope::Loads],
        },
        ProviderContract {
            name: "events",
            scope: SearchScope::Events,
            permission: "search.admin",
            included_scopes: &[SearchScope::All, SearchScope::Events],
        },
        ProviderContract {
            name: "customers",
            scope: SearchScope::Customers,
            permission: "search.network",
            included_scopes: &[
                SearchScope::All,
                SearchScope::Network,
                SearchScope::Customers,
            ],
        },
        ProviderContract {
            name: "carriers",
            scope: SearchScope::Carriers,
            permission: "search.network",
            included_scopes: &[
                SearchScope::All,
                SearchScope::Network,
                SearchScope::Carriers,
            ],
        },
        ProviderContract {
            name: "locations",
            scope: SearchScope::Locations,
            permission: "search.network",
            included_scopes: &[
                SearchScope::All,
                SearchScope::Network,
                SearchScope::Locations,
            ],
        },
        ProviderContract {
            name: "contacts",
            scope: SearchScope::Contacts,
            permission: "search.network",
            included_scopes: &[
                SearchScope::All,
                SearchScope::Network,
                SearchScope::Contacts,
            ],
        },
        ProviderContract {
            name: "documents",
            scope: SearchScope::Documents,
            permission: "search.documents",
            included_scopes: &[SearchScope::All, SearchScope::Documents],
        },
        ProviderContract {
            name: "messages",
            scope: SearchScope::Messages,
            permission: "search.documents",
            included_scopes: &[SearchScope::All, SearchScope::Messages],
        },
        ProviderContract {
            name: "invoices",
            scope: SearchScope::Invoices,
            permission: "search.accounting",
            included_scopes: &[SearchScope::All, SearchScope::Invoices],
        },
        ProviderContract {
            name: "tasks",
            scope: SearchScope::Tasks,
            permission: "search.read",
            included_scopes: &[SearchScope::All, SearchScope::Tasks],
        },
        ProviderContract {
            name: "loadboard",
            scope: SearchScope::Loadboard,
            permission: "search.loads",
            included_scopes: &[SearchScope::All, SearchScope::Loadboard],
        },
    ];

    const ALL_SCOPES: &[SearchScope] = &[
        SearchScope::All,
        SearchScope::Loads,
        SearchScope::Events,
        SearchScope::Customers,
        SearchScope::Carriers,
        SearchScope::Locations,
        SearchScope::Contacts,
        SearchScope::Documents,
        SearchScope::Messages,
        SearchScope::Invoices,
        SearchScope::Tasks,
        SearchScope::Loadboard,
        SearchScope::Network,
    ];

    #[test]
    fn registered_provider_contract_is_stable() {
        let providers = registered_providers();
        let scopes = providers
            .iter()
            .map(|provider| provider.scope())
            .collect::<Vec<_>>();
        let names = providers
            .iter()
            .map(|provider| provider.name())
            .collect::<Vec<_>>();
        let permissions = providers
            .iter()
            .map(|provider| provider.permission())
            .collect::<Vec<_>>();

        assert_eq!(
            scopes,
            vec![
                SearchScope::Loads,
                SearchScope::Events,
                SearchScope::Customers,
                SearchScope::Carriers,
                SearchScope::Locations,
                SearchScope::Contacts,
                SearchScope::Documents,
                SearchScope::Messages,
                SearchScope::Invoices,
                SearchScope::Tasks,
                SearchScope::Loadboard,
            ]
        );
        assert_eq!(
            names,
            vec![
                "loads",
                "events",
                "customers",
                "carriers",
                "locations",
                "contacts",
                "documents",
                "messages",
                "invoices",
                "tasks",
                "loadboard",
            ]
        );
        assert_eq!(permissions[0], "search.loads");
        assert_eq!(permissions[6], "search.documents");
        assert_eq!(permissions[8], "search.accounting");
    }

    #[test]
    fn provider_scope_filters_and_permissions_are_isolated() {
        let providers = registered_providers();

        assert_eq!(providers.len(), PROVIDER_CONTRACTS.len());
        for (provider, contract) in providers.iter().zip(PROVIDER_CONTRACTS) {
            assert_eq!(
                provider.name(),
                contract.name,
                "{} provider name changed",
                contract.name
            );
            assert_eq!(
                provider.scope(),
                contract.scope,
                "{} provider scope changed",
                contract.name
            );
            assert_eq!(
                provider.permission(),
                contract.permission,
                "{} provider permission changed",
                contract.name
            );

            for scope in ALL_SCOPES {
                assert_eq!(
                    provider.includes_scope(*scope),
                    contract.included_scopes.contains(scope),
                    "{} provider scope inclusion mismatch for {:?}",
                    contract.name,
                    scope
                );
            }
        }
    }

    #[test]
    fn provider_queries_receive_normalized_bounded_specs() {
        let query = SearchQuerySpec::from_input(SearchQueryInput {
            q: Some("  MC-123_456 reefer  "),
            limit: Some("500"),
            cursor: Some("7"),
            ..SearchQueryInput::default()
        })
        .unwrap()
        .unwrap();

        for provider in registered_providers() {
            assert_eq!(
                query.term,
                "MC-123_456 refrigerated",
                "{} provider received unnormalized term",
                provider.name()
            );
            assert_eq!(
                query.compact_term,
                "mc123456refrigerated",
                "{} provider received unnormalized compact term",
                provider.name()
            );
            assert_eq!(
                query.digits_term,
                "123456",
                "{} provider received unnormalized digit term",
                provider.name()
            );
            assert_eq!(
                query.limit,
                100,
                "{} provider received unbounded page size",
                provider.name()
            );
            assert_eq!(
                query.provider_limit(),
                108,
                "{} provider received unbounded pagination window",
                provider.name()
            );
        }
    }

    #[test]
    fn blank_queries_without_filters_are_skipped_before_provider_execution() {
        let query = SearchQuerySpec::from_input(SearchQueryInput {
            q: Some(" "),
            ..SearchQueryInput::default()
        })
        .unwrap();

        assert!(
            query.is_none(),
            "blank search should return an empty result envelope without hitting providers"
        );
        for provider in registered_providers() {
            assert!(
                provider.includes_scope(SearchScope::All),
                "{} provider should still be available when a real query is supplied",
                provider.name()
            );
        }
    }

    #[test]
    fn provider_sql_is_company_scoped_for_tenant_isolation() {
        let source = include_str!("providers.rs");

        for expected in [
            "or company_name = $7",
            "or loads.company_name = $7",
            "or company_name = $9",
            "or company_name = $6",
        ] {
            assert!(
                source.contains(expected),
                "missing provider tenant predicate containing {expected}"
            );
        }

        let predicate_count = source.matches("company_name = $").count();
        assert!(
            predicate_count >= registered_providers().len(),
            "every local provider should bind company_name"
        );
    }

    #[test]
    fn customer_global_search_provider_covers_profile_contact_location_identifier_and_owner_fields()
    {
        let source = include_str!("providers.rs");

        for required in [
            "SearchScope::Customers",
            "scope.includes_customers()",
            "\"search.network\"",
            "legal_name ilike $1",
            "dba_name ilike $1",
            "account_owner ilike $1",
            "from contacts contact",
            "contact.entity_type = 'customer'",
            "contact.name ilike $1",
            "contact.email ilike $1",
            "from locations location",
            "location.entity_type = 'customer'",
            "location.city ilike $1",
            "location.state ilike $1",
            "from customer_external_identifiers identifier",
            "identifier.identifier_value ilike $1",
            "'Matched external identifier'",
            "and ($7::text is null or company_name = $7)",
            "format!(\"/customers/{}\", customer.id)",
            "Legal Name",
            "DBA",
            "Account Owner",
            "Primary Contact",
            "City",
            "State",
            "External Identifier",
        ] {
            assert!(
                source.contains(required),
                "missing customer global search provider contract {required}"
            );
        }
    }

    #[test]
    fn load_provider_maps_result() {
        let result = load_result(LoadMatch {
            id: id(1),
            load_number: "SBR-1".to_string(),
            status: "entered".to_string(),
            updated_at: ts(),
        });

        assert_eq!(result.result_type, SearchResultType::Load);
        assert_eq!(result.href, format!("/loads/{}", id(1)));
        assert_eq!(result.reference, "SBR-1");
        assert_eq!(result.match_reason, "Matched Load Number: SBR-1");
        assert!(result
            .matched_fields
            .as_ref()
            .unwrap()
            .iter()
            .any(|field| field.label == "Load Number"));
        assert_eq!(
            result
                .actions
                .as_ref()
                .unwrap()
                .iter()
                .map(|action| action.label.as_str())
                .collect::<Vec<_>>(),
            vec!["Open", "Audit", "Push to STLoads"]
        );
        assert_eq!(
            result.actions.as_ref().unwrap()[2].href,
            format!("/api/loadboard/stloads/push?load_id={}", id(1))
        );
    }

    #[test]
    fn event_provider_maps_result() {
        let result = event_result(EventMatch {
            id: id(2),
            load_id: id(1),
            load_number: "SBR-1".to_string(),
            event_type: "status_changed".to_string(),
            created_at: ts(),
        });

        assert_eq!(result.result_type, SearchResultType::Event);
        assert_eq!(result.href, "/audit");
        assert_eq!(result.title, "status changed");
    }

    #[test]
    fn customer_provider_maps_result() {
        let result = customer_result(CustomerMatch {
            id: id(3),
            name: "Acme".to_string(),
            status: "active".to_string(),
            legal_name: Some("Acme Logistics LLC".to_string()),
            dba_name: Some("Acme Freight".to_string()),
            account_owner: Some("Dana Owner".to_string()),
            external_ref: Some("ACME".to_string()),
            email: Some("ops@acme.test".to_string()),
            phone: None,
            contact_name: Some("Jamie Dispatch".to_string()),
            location_city: Some("Dallas".to_string()),
            location_state: Some("TX".to_string()),
            external_identifier_match: Some("Matched external identifier".to_string()),
            updated_at: ts(),
        });

        assert_eq!(result.result_type, SearchResultType::Customer);
        assert_eq!(result.href, format!("/customers/{}", id(3)));
        assert_eq!(result.reference, "ACME");
        assert_eq!(result.match_reason, "Matched Customer: Acme");
        assert!(result
            .matched_fields
            .as_ref()
            .unwrap()
            .iter()
            .any(|field| field.label == "Customer"));
        assert!(result
            .matched_fields
            .as_ref()
            .unwrap()
            .iter()
            .any(|field| field.label == "Legal Name" && field.value == "Acme Logistics LLC"));
        assert!(result
            .matched_fields
            .as_ref()
            .unwrap()
            .iter()
            .any(|field| field.label == "DBA" && field.value == "Acme Freight"));
        assert!(result
            .matched_fields
            .as_ref()
            .unwrap()
            .iter()
            .any(|field| field.label == "Account Owner" && field.value == "Dana Owner"));
        assert!(result
            .matched_fields
            .as_ref()
            .unwrap()
            .iter()
            .any(|field| field.label == "Primary Contact" && field.value == "Jamie Dispatch"));
        assert!(result
            .matched_fields
            .as_ref()
            .unwrap()
            .iter()
            .any(|field| field.label == "City" && field.value == "Dallas"));
        assert!(result
            .matched_fields
            .as_ref()
            .unwrap()
            .iter()
            .any(|field| field.label == "State" && field.value == "TX"));
        assert!(result
            .matched_fields
            .as_ref()
            .unwrap()
            .iter()
            .any(|field| field.label == "External Identifier"
                && field.value == "Matched external identifier"));
        assert!(result
            .matched_fields
            .as_ref()
            .unwrap()
            .iter()
            .any(|field| field.label == "Email"));
        assert!(result.summary.contains("Owner Dana Owner"));
        assert!(result.summary.contains("Contact Jamie Dispatch"));
        assert!(result.summary.contains("Location Dallas, TX"));
        assert_eq!(result.actions.as_ref().unwrap()[1].label, "New Load");
    }

    #[test]
    fn carrier_provider_maps_result() {
        let result = carrier_result(CarrierMatch {
            id: id(4),
            name: "Carrier".to_string(),
            status: "active".to_string(),
            mc_number: Some("123".to_string()),
            dot_number: Some("456".to_string()),
            email: None,
            phone: None,
            equipment_profile: vec!["dry_van".to_string(), "hazmat_capable".to_string()],
            capacity_label: Some("12 trucks / 8 available".to_string()),
            preferred_regions: Some("Southeast".to_string()),
            recurring_capacity: Some("Weekday Atlanta outbound".to_string()),
            updated_at: ts(),
        });

        assert_eq!(result.result_type, SearchResultType::Carrier);
        assert_eq!(result.href, format!("/carriers/{}", id(4)));
        assert_eq!(result.reference, "MC 123 / DOT 456");
        assert_eq!(result.match_reason, "Matched Carrier: Carrier");
        assert!(result
            .matched_fields
            .as_ref()
            .unwrap()
            .iter()
            .any(|field| field.label == "MC"));
        assert!(result
            .matched_fields
            .as_ref()
            .unwrap()
            .iter()
            .any(|field| field.label == "Equipment" && field.value.contains("Hazmat")));
        assert!(result.summary.contains("12 trucks / 8 available"));
        assert!(result
            .matched_fields
            .as_ref()
            .unwrap()
            .iter()
            .any(|field| field.label == "Capacity"));
        assert!(result
            .matched_fields
            .as_ref()
            .unwrap()
            .iter()
            .any(|field| field.label == "Preferred Regions"));
        assert_eq!(result.actions.as_ref().unwrap()[1].label, "Assign");
        assert_eq!(
            result.actions.as_ref().unwrap()[1].href,
            format!("/loads?carrier={}&capacity=available", id(4))
        );
    }

    #[test]
    fn location_provider_maps_result() {
        let result = location_result(LocationMatch {
            id: id(5),
            name: "Dock 1".to_string(),
            city: Some("Dallas".to_string()),
            state: Some("TX".to_string()),
            postal_code: Some("75001".to_string()),
            country: "US".to_string(),
            updated_at: ts(),
        });

        assert_eq!(result.result_type, SearchResultType::Location);
        assert_eq!(result.href, format!("/locations/{}", id(5)));
        assert_eq!(result.reference, "Dallas, TX, 75001");
        assert_eq!(result.match_reason, "Matched Location: Dock 1");
        assert!(result
            .matched_fields
            .as_ref()
            .unwrap()
            .iter()
            .any(|field| field.label == "City"));
        assert_eq!(result.actions.as_ref().unwrap()[1].label, "Plan Stop");
    }

    #[test]
    fn contact_provider_maps_result() {
        let result = contact_result(ContactMatch {
            id: id(6),
            entity_type: "customer".to_string(),
            name: "Jane".to_string(),
            email: None,
            phone: Some("555".to_string()),
            role: Some("dispatch".to_string()),
            updated_at: ts(),
        });

        assert_eq!(result.result_type, SearchResultType::Contact);
        assert_eq!(result.href, format!("/contact-log/{}", id(6)));
        assert_eq!(result.status, "dispatch");
        assert_eq!(result.actions.as_ref().unwrap()[1].label, "Log Contact");
    }

    #[test]
    fn document_provider_maps_result() {
        let result = document_result(DocumentMatch {
            id: id(7),
            file_name: "bol.pdf".to_string(),
            document_type: "BOL".to_string(),
            status: "active".to_string(),
            entity_type: "load".to_string(),
            updated_at: ts(),
        });

        assert_eq!(result.result_type, SearchResultType::Document);
        assert_eq!(result.href, format!("/documents/{}", id(7)));
        assert_eq!(result.reference, "BOL");
        assert_eq!(result.match_reason, "Matched Document: bol.pdf");
        assert_eq!(result.actions.as_ref().unwrap()[1].label, "Download");
    }

    #[test]
    fn message_provider_maps_result() {
        let result = message_result(MessageMatch {
            id: id(8),
            subject: "ETA".to_string(),
            body_snippet: Some("Driver ETA is 14:00".to_string()),
            channel: "email".to_string(),
            status: "open".to_string(),
            entity_type: "load".to_string(),
            updated_at: ts(),
        });

        assert_eq!(result.result_type, SearchResultType::Message);
        assert_eq!(result.href, format!("/messages/{}", id(8)));
        assert_eq!(result.reference, "email");
        assert!(result
            .matched_fields
            .as_ref()
            .unwrap()
            .iter()
            .any(|field| field.label == "Message Body"));
    }

    #[test]
    fn invoice_provider_maps_result() {
        let result = invoice_result(InvoiceMatch {
            id: id(9),
            invoice_number: "INV-1".to_string(),
            status: "draft".to_string(),
            total_amount: "125.00".to_string(),
            updated_at: ts(),
        });

        assert_eq!(result.result_type, SearchResultType::Invoice);
        assert_eq!(result.href, format!("/accounting/invoices/{}", id(9)));
        assert_eq!(result.reference, "INV-1");
        assert_eq!(result.match_reason, "Matched Invoice: INV-1");
        assert_eq!(result.actions.as_ref().unwrap()[1].label, "Mark Review");
    }

    #[test]
    fn task_provider_maps_result() {
        let result = task_result(TaskMatch {
            id: id(10),
            title: "Call shipper".to_string(),
            status: "open".to_string(),
            entity_type: "load".to_string(),
            due_at: None,
            updated_at: ts(),
        });

        assert_eq!(result.result_type, SearchResultType::Task);
        assert_eq!(result.href, format!("/tasks/{}", id(10)));
        assert_eq!(result.reference, "load");
    }

    #[test]
    fn loadboard_provider_maps_result() {
        let result = loadboard_result(LoadMatch {
            id: id(11),
            load_number: "SBR-11".to_string(),
            status: "posted".to_string(),
            updated_at: ts(),
        });

        assert_eq!(result.result_type, SearchResultType::LoadboardPost);
        assert_eq!(result.href, format!("/load-boards/{}", id(11)));
        assert_eq!(result.summary, "Loadboard record");
    }
}
