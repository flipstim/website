// SPDX-FileCopyrightText: Copyright (C) Nicolas Lamirault <nicolas.lamirault@gmail.com>
// SPDX-License-Identifier: Apache-2.0

//! Local server of Flipstim. In production the same router runs in a Cloudflare Worker.

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    println!("Ouvrez http://127.0.0.1:3000");
    axum::serve(listener, flipstim::router()).await
}
