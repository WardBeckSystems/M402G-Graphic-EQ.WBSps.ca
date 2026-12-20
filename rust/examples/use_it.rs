// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! 1 kilohertz up 6 decibels on one channel. Run: `cargo run --example use_it`.
use serde_json::json;
use wbs_graphic_eq::M402G;

fn main() {
    let mut equaliser = M402G::new();
    equaliser.set(json!({"g18": 6.0}).as_object().unwrap()).unwrap(); // g1 … g31: 20 hertz … 20 kilohertz
    let mut audio: Vec<f32> = (0..480).map(|index| (index as f32 * 0.1309).sin() * 0.1).collect();
    equaliser.process(48000, &mut [&mut audio]);
    assert!((equaliser.response_decibels(1000.0) - 6.0).abs() < 0.5);
    assert_eq!(equaliser.settings()["g18"], 6.0);
}
