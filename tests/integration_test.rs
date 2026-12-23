// SPDX-FileCopyrightText: Copyright (C) Nicolas Lamirault <nicolas.lamirault@gmail.com>
// SPDX-License-Identifier: Apache-2.0

//! Integration tests for website

use std::process::Command;

#[test]
fn binary_prints_greeting() {
    let output = Command::new(env!("CARGO_BIN_EXE_website"))
        .output()
        .expect("failed to run website binary");
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).expect("stdout is not valid UTF-8");
    assert!(stdout.contains("Hello from website!"));
}
