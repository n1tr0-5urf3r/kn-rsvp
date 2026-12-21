use axum::Router;
use utoipa::{
    Modify, OpenApi,
    openapi::security::{ApiKey, ApiKeyValue, HttpAuthScheme, HttpBuilder, SecurityScheme},
};
use utoipa_swagger_ui::SwaggerUi;

use crate::{
    AppState, auth, bookings, caldav, devices, error, management, ports, settings, tokens,
};

pub fn router() -> Router<AppState> {
    SwaggerUi::new("/swagger-ui")
        .url("/api-docs/openapi.json", ApiDoc::openapi())
        .into()
}

pub fn openapi_json() -> String {
    serde_json::to_string_pretty(&ApiDoc::openapi()).expect("openapi spec serializes")
}

#[derive(OpenApi)]
#[openapi(
    paths(
        crate::health,
        crate::public_config,
        auth::login,
        auth::callback,
        auth::dev_login,
        auth::logout,
        auth::me,
        devices::list_servers,
        devices::list_tofinos,
        devices::create_server,
        devices::update_server,
        devices::delete_server,
        devices::create_nic,
        devices::update_nic,
        devices::delete_nic,
        devices::put_nic_claim,
        devices::delete_nic_claim,
        devices::free_nic,
        devices::create_tofino,
        devices::update_tofino,
        devices::delete_tofino,
        devices::list_users,
        ports::list_ports,
        ports::create_port,
        ports::update_port,
        ports::delete_port,
        ports::import_ports,
        management::list_switches,
        management::create_switch,
        management::update_switch,
        management::delete_switch,
        management::list_vlans,
        management::create_vlan,
        management::update_vlan,
        management::delete_vlan,
        management::ports::list_ports,
        management::ports::create_port,
        management::ports::update_port,
        management::ports::import_switch,
        bookings::list_bookings,
        bookings::get_booking,
        bookings::availability,
        bookings::create_booking,
        bookings::update_booking,
        bookings::delete_booking,
        tokens::list_tokens,
        tokens::create_token,
        tokens::delete_token,
        settings::get_settings,
        settings::put_settings,
        caldav::list_calendars,
        caldav::create_calendar,
        caldav::update_calendar,
        caldav::delete_calendar,
        caldav::test_calendar,
        caldav::resync,
        caldav::caldav_status,
    ),
    components(
        schemas(
            crate::HealthResponse,
            crate::PublicConfigResponse,
            error::ErrorResponse,
            auth::CurrentUser,
            auth::MeResponse,
            devices::ServersResponse,
            devices::ServerWithNics,
            devices::NicView,
            devices::NicClaimView,
            devices::TofinosResponse,
            devices::TofinoView,
            devices::SwitchChip,
            devices::UsersResponse,
            devices::UserSummary,
            devices::CreateServerRequest,
            devices::UpdateServerRequest,
            devices::CreateNicRequest,
            devices::UpdateNicRequest,
            devices::NicClaimRequest,
            devices::NicPeerInput,
            devices::CreateTofinoRequest,
            devices::UpdateTofinoRequest,
            ports::TofinoPortView,
            ports::TofinoPortsResponse,
            ports::CreatePortRequest,
            ports::UpdatePortRequest,
            ports::PeerInput,
            ports::ImportPortsRequest,
            ports::ImportPortsResponse,
            management::ManagementSwitchView,
            management::ManagementSwitchesResponse,
            management::CreateManagementSwitchRequest,
            management::UpdateManagementSwitchRequest,
            management::VlanView,
            management::VlansResponse,
            management::CreateVlanRequest,
            management::UpdateVlanRequest,
            management::ports::ManagementPortView,
            management::ports::ManagementPortsResponse,
            management::ports::PortVlanView,
            management::ports::PortVlanInput,
            management::ports::CreatePortRequest,
            management::ports::UpdatePortRequest,
            management::ports::PeerInput,
            management::ports::ImportSwitchRequest,
            management::ports::ImportVlan,
            management::ports::ImportPort,
            management::ports::ImportSwitchResponse,
            bookings::BookingView,
            bookings::BookingsResponse,
            bookings::CreateBookingRequest,
            bookings::UpdateBookingRequest,
            bookings::AvailabilityResponse,
            bookings::ResourceAvailability,
            tokens::ApiTokenView,
            tokens::ApiTokensResponse,
            tokens::CreateApiTokenRequest,
            tokens::CreatedApiTokenResponse,
            settings::SettingsResponse,
            settings::UpdateSettingsRequest,
            caldav::CalendarView,
            caldav::CalendarsResponse,
            caldav::CreateCalendarRequest,
            caldav::UpdateCalendarRequest,
            caldav::CalendarTestResponse,
            caldav::ResyncResponse,
            caldav::QueueItemView,
            caldav::CaldavStatusResponse,
        )
    ),
    tags(
        (name = "auth", description = "Authentication"),
        (name = "devices", description = "Servers, NICs, and Tofinos"),
        (name = "bookings", description = "Tofino and reservable-server bookings and availability"),
        (name = "tokens", description = "Personal API tokens (browser session only)"),
        (name = "admin", description = "Admin management"),
        (name = "caldav", description = "CalDAV sync administration"),
        (name = "management", description = "Management switches, ports, and VLANs (admin-only)"),
        (name = "misc", description = "Miscellaneous")
    ),
    modifiers(&SecuritySchemes)
)]
struct ApiDoc;

/// Declares the two ways to authenticate: the browser session cookie and a
/// personal API token sent as `Authorization: Bearer rsvp_…`.
struct SecuritySchemes;

impl Modify for SecuritySchemes {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        let components = openapi.components.get_or_insert_with(Default::default);
        components.add_security_scheme(
            "api_token",
            SecurityScheme::Http(
                HttpBuilder::new()
                    .scheme(HttpAuthScheme::Bearer)
                    .description(Some(
                        "Personal API token created on the Account page. Acts as its owner \
                         without admin rights.",
                    ))
                    .build(),
            ),
        );
        components.add_security_scheme(
            "session_cookie",
            SecurityScheme::ApiKey(ApiKey::Cookie(ApiKeyValue::new(auth::SESSION_COOKIE))),
        );
    }
}
