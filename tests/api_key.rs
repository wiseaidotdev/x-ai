// Copyright 2026 Mahmoud Harmouch.
//
// Licensed under the MIT license
// <LICENSE-MIT or http://opensource.org/licenses/MIT>, at your
// option. This file may not be copied, modified, or distributed
// except according to those terms.

use std::env;
use x_ai::api_key::ApiKeyRequestBuilder;
use x_ai::client::XaiClient;
use x_ai::traits::ApiKeyFetcher;
use x_ai::traits::ClientConfig;

#[tokio::test]
#[ignore = "This test requires a valid API key"]
async fn test_fetch_api_key_info() {
    let client = XaiClient::builder()
        .build()
        .expect("Failed to build XaiClient");

    client.set_api_key(
        env::var("XAI_API_KEY")
            .expect("XAI_API_KEY must be set!")
            .to_string(),
    );

    let request_builder = ApiKeyRequestBuilder::new(client);

    let result = request_builder.fetch_api_key_info().await;

    assert!(result.is_ok());

    let api_key_info = result.unwrap();
    assert_eq!(
        api_key_info.api_key_id,
        "89a3e16b-d93e-437f-9add-ec2cbd51296f"
    );
    assert_eq!(api_key_info.name, "XAI Key");
    assert!(!api_key_info.api_key_blocked);
    assert_eq!(
        api_key_info.acls,
        vec!["api-key:endpoint:*", "api-key:model:*", ""]
    );
}
// Copyright 2026 Mahmoud Harmouch.
//
// Licensed under the MIT license
// <LICENSE-MIT or http://opensource.org/licenses/MIT>, at your
// option. This file may not be copied, modified, or distributed
// except according to those terms.
