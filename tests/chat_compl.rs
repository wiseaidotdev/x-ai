// Copyright 2026 Mahmoud Harmouch.
//
// Licensed under the MIT license
// <LICENSE-MIT or http://opensource.org/licenses/MIT>, at your
// option. This file may not be copied, modified, or distributed
// except according to those terms.

use x_ai::chat_compl::ChatCompletionsRequestBuilder;
use x_ai::client::XaiClient;
use x_ai::traits::ChatCompletionsFetcher;

use std::env;
use x_ai::chat_compl::Message;
use x_ai::traits::ClientConfig;

#[tokio::test]
#[ignore = "This test requires a valid API key"]
async fn test_chat_completion() {
    let client = XaiClient::builder()
        .build()
        .expect("Failed to build XaiClient");

    client.set_api_key(
        env::var("XAI_API_KEY")
            .expect("XAI_API_KEY must be set!")
            .to_string(),
    );

    let messages = vec![
        Message::text(
            "system",
            "You are Grok, a chatbot inspired by the Hitchhikers Guide to the Galaxy.",
        ),
        Message::text("user", "What is the answer to life and universe?"),
    ];

    let request_builder =
        ChatCompletionsRequestBuilder::new(client.clone(), "grok-4".to_string(), messages)
            .temperature(0.0)
            .stream(false);

    let request = request_builder
        .clone()
        .build()
        .expect("Failed to build request");
    println!(
        "Request payload: {:?}",
        serde_json::to_string(&request).unwrap()
    );

    let response = request_builder.create_chat_completion(request).await;
    assert!(response.is_ok(), "Request failed: {:?}", response.err());

    let completion = response.unwrap();
    assert_eq!(completion.object, "chat.completion");
    assert!(!completion.choices.is_empty());
    assert_eq!(completion.choices[0].message.role, "assistant");
}
// Copyright 2026 Mahmoud Harmouch.
//
// Licensed under the MIT license
// <LICENSE-MIT or http://opensource.org/licenses/MIT>, at your
// option. This file may not be copied, modified, or distributed
// except according to those terms.
