// SPDX-FileCopyrightText: Copyright (C) Nicolas Lamirault <nicolas.lamirault@gmail.com>
// SPDX-License-Identifier: Apache-2.0

//! The security headers of every answer and the Content-Security-Policy of the site.
use axum::{
    http::{HeaderName, HeaderValue, header},
    response::Response,
};

/// `Content-Security-Policy`: the site loads everything from itself, and nothing inline. The pages
/// hold no `<script>` without `src` and no `style` attribute, so `'unsafe-inline'` is never needed.
const CONTENT_SECURITY_POLICY: &str = "default-src 'self'; script-src 'self'; style-src 'self'; \
    img-src 'self'; font-src 'self'; connect-src 'self'; object-src 'none'; base-uri 'none'; \
    form-action 'self'; frame-ancestors 'none'";

/// `Strict-Transport-Security`: a browser that reached the site over HTTPS keeps to HTTPS for a
/// year. No `includeSubDomains` and no `preload`: both commit the whole domain. Browsers ignore
/// the header over plain HTTP, so the local server sends it without effect.
const STRICT_TRANSPORT_SECURITY: &str = "max-age=31536000";

/// `Referrer-Policy`: another site learns the origin of the page and never its path.
const REFERRER_POLICY: &str = "strict-origin-when-cross-origin";

/// `Permissions-Policy`: the pages use none of these features, so no script can ask for them.
const PERMISSIONS_POLICY: &str = "accelerometer=(), camera=(), geolocation=(), gyroscope=(), \
    magnetometer=(), microphone=(), payment=(), usb=()";

/// Gives the security headers to every answer of the router: pages, files and unknown addresses
/// alike. One rule for all leaves no route to forget.
pub(crate) async fn security_headers(mut response: Response) -> Response {
    let headers = response.headers_mut();
    headers.insert(
        header::CONTENT_SECURITY_POLICY,
        HeaderValue::from_static(CONTENT_SECURITY_POLICY),
    );
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    headers.insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static(REFERRER_POLICY),
    );
    headers.insert(
        header::STRICT_TRANSPORT_SECURITY,
        HeaderValue::from_static(STRICT_TRANSPORT_SECURITY),
    );
    headers.insert(
        HeaderName::from_static("permissions-policy"),
        HeaderValue::from_static(PERMISSIONS_POLICY),
    );
    headers.insert(header::X_FRAME_OPTIONS, HeaderValue::from_static("DENY"));
    response
}
