/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/16 12:25:38.326220
+ Revised: 	2026/12/02 16:35:25.177621
*/

//! What goes over the wire: the handshake, frames, errors, and prompts.

use super::*;

#[test]
fn contract_initialize_matches_checked_in_v1_golden() {
    let mut golden: Value =
        serde_json::from_str(include_str!("../../tests/agents/golden/initialize-v1.json")).unwrap();
    // The wire contract is stable; the advertised client version follows each release.
    golden["params"]["clientInfo"]["version"] = json!(env!("CARGO_PKG_VERSION"));
    assert_eq!(protocol::initialize(), golden);
    assert_eq!(
        protocol::new_session("/project", 2)["params"],
        json!({"cwd":"/project","mcpServers":[]})
    );
}

#[test]
fn contract_load_and_resume_carry_the_id_cwd_and_no_mcp_servers() {
    let params = json!({"sessionId":"earlier","cwd":"/project","mcpServers":[]});
    let load = protocol::load_session("/project", "earlier", 3);
    assert_eq!(
        (load["method"].as_str(), load["id"].as_u64()),
        (Some("session/load"), Some(3))
    );
    assert_eq!(load["params"], params);
    let resume = protocol::resume_session("/project", "earlier", 4);
    assert_eq!(resume["method"], "session/resume");
    assert_eq!(resume["params"], params);
}

#[test]
fn regression_agent_errors_do_not_expose_payloads_or_protocol_codes() {
    // Adapter failures may contain secrets, paths, or stack traces. They used to reach the UI verbatim.
    for code in [-32603, -32602, 7] {
        let frame = json!({"error":{"code":code,"message":"PRIVATE_ADAPTER_PAYLOAD"}});
        let message = protocol::response_result(&frame).unwrap_err().to_string();
        assert!(!message.contains("PRIVATE_ADAPTER_PAYLOAD"));
        assert!(!message.contains(&code.to_string()));
        assert!(message.contains("try again"));
    }
}

#[test]
fn unit_jsonrpc_decoder_rejects_bad_versions_ids_and_response_shapes() {
    for frame in [
        json!({}),
        json!([]),
        json!({"jsonrpc":"1.0","id":1,"result":{}}),
        json!({"jsonrpc":"2.0","id":null,"result":{}}),
        json!({"jsonrpc":"2.0","id":1}),
        json!({"jsonrpc":"2.0","id":1,"result":{},"error":{}}),
    ] {
        assert!(protocol::decode(&serde_json::to_vec(&frame).unwrap()).is_err());
    }
    assert!(protocol::decode(&vec![b'x'; protocol::MAX_FRAME_BYTES + 1]).is_err());
}

#[test]
fn unit_frame_reader_requires_newline_and_handles_multiple_messages() {
    let mut reader = Cursor::new(b"{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{}}\n{\"jsonrpc\":\"2.0\",\"method\":\"notice\"}\n");
    assert_eq!(
        transport::read_frame(&mut reader).unwrap().unwrap()["id"],
        1
    );
    assert_eq!(
        transport::read_frame(&mut reader).unwrap().unwrap()["method"],
        "notice"
    );
    assert!(transport::read_frame(&mut reader).unwrap().is_none());
    assert!(
        transport::read_frame(&mut Cursor::new(
            b"{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{}}"
        ))
        .is_err()
    );
}

#[test]
fn regression_lines_printed_for_people_are_skipped() {
    // One warning on the adapter's output used to end the conversation.
    let mut reader = Cursor::new(
        b"\n\r\nnpm warn exec\n[INFO] ready\n  {\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{}}\r\nbye\n",
    );
    assert_eq!(
        transport::read_frame(&mut reader).unwrap().unwrap()["id"],
        1
    );
    assert!(transport::read_frame(&mut reader).unwrap().is_none());
}

#[test]
fn regression_output_that_cannot_be_read_is_explained_without_parser_words() {
    let too_long = vec![b'x'; protocol::MAX_FRAME_BYTES + 1];
    for (output, says) in [
        (b"{not json\n".to_vec(), "can't read"),
        (b"{\"jsonrpc\":".to_vec(), "in the middle of a message"),
        (too_long, "16 MiB"),
    ] {
        let error = transport::read_frame(&mut Cursor::new(output)).unwrap_err();
        let message = error.to_string();
        assert!(message.contains(says), "{message}");
        assert!(
            message.ends_with("start a new session.") || message.ends_with("Start a new session.")
        );
        assert!(!message.contains("line 1 column"), "{message}");
    }
}

#[test]
fn unit_prompt_with_images_sends_one_image_block_each() {
    let png = crate::ImageAttachment::new("a.png", b"\x89PNG\r\n\x1a\nA".to_vec()).unwrap();
    let gif = crate::ImageAttachment::new("b.gif", b"GIF89aB".to_vec()).unwrap();
    let message = crate::Prompt {
        images: vec![png, gif],
        ..crate::Prompt::text("look")
    };
    let frame = protocol::prompt(4, "session", &message);
    let blocks = frame["params"]["prompt"].as_array().unwrap();
    assert_eq!(blocks.len(), 3);
    assert_eq!(blocks[0], json!({"type":"text","text":"look"}));
    assert_eq!(blocks[1]["mimeType"], "image/png");
    assert_eq!(blocks[2]["mimeType"], "image/gif");
    assert_eq!(blocks[2]["data"], "R0lGODlhQg==");
}

#[test]
fn unit_prompt_without_links_is_unchanged() {
    let frame = protocol::prompt(4, "session", &crate::Prompt::text("plain"));
    assert_eq!(
        frame["params"]["prompt"],
        json!([{"type":"text","text":"plain"}])
    );
}

#[test]
fn unit_prompt_with_links_sends_one_resource_link_each() {
    let link = |name: &str| crate::ResourceLink {
        uri: format!("file:///project/{name}"),
        name: name.into(),
    };
    let message = crate::Prompt {
        links: vec![link("src/app.rs"), link("docs/")],
        ..crate::Prompt::text("see @src/app.rs and @docs/")
    };
    let frame = protocol::prompt(4, "session", &message);
    assert_eq!(
        frame["params"]["prompt"],
        json!([
            {"type":"text","text":"see @src/app.rs and @docs/"},
            {"type":"resource_link","uri":"file:///project/src/app.rs","name":"src/app.rs"},
            {"type":"resource_link","uri":"file:///project/docs/","name":"docs/"}
        ])
    );
}

#[test]
fn unit_an_embedded_selection_is_one_resource_block_with_its_text() {
    let message = crate::Prompt {
        embedded: vec![crate::EmbeddedText {
            uri: "file:///project/src/app.rs#L5-6".into(),
            text: "let a = 1;\nlet b = 2;\n".into(),
        }],
        quoted: vec!["Selected line 9 of b.rs:\n\n```\nx\n```".into()],
        ..crate::Prompt::text("why?")
    };
    let frame = protocol::prompt(4, "session", &message);
    assert_eq!(
        frame["params"]["prompt"],
        json!([
            {"type":"text","text":"why?"},
            {"type":"resource","resource":{"uri":"file:///project/src/app.rs#L5-6",
                "mimeType":"text/plain","text":"let a = 1;\nlet b = 2;\n"}},
            {"type":"text","text":"Selected line 9 of b.rs:\n\n```\nx\n```"}
        ])
    );
}

proptest! {
    #[test]
    fn property_any_line_that_is_no_object_is_skipped(line in "[^{\\r\\n\\s][^\\r\\n]{0,80}") {
        let output = format!("{line}\n{{\"jsonrpc\":\"2.0\",\"method\":\"notice\"}}\n");
        let frame = transport::read_frame(&mut Cursor::new(output.into_bytes())).unwrap().unwrap();
        prop_assert_eq!(frame["method"].as_str(), Some("notice"));
    }

    #[test]
    fn property_prompt_roundtrip_has_one_wire_line_and_preserves_text(text in ".{0,512}") {
        let frame = protocol::prompt(3, "session", &crate::Prompt::text(text.clone()));
        let encoded = serde_json::to_vec(&frame).unwrap();
        prop_assert!(!encoded.contains(&b'\n'));
        let decoded = protocol::decode(&encoded).unwrap();
        prop_assert_eq!(decoded["params"]["prompt"][0]["text"].as_str(), Some(text.as_str()));
    }

    #[test]
    fn property_permission_response_selects_only_the_offered_option(option in ".{1,64}") {
        let mut state = working();
        permissions::receive(&mut state, &json!("request-1"), &permission(&option)).unwrap();
        let response = permissions::answer(&mut state, "\"request-1\"", Some(&option)).unwrap();
        prop_assert_eq!(response["id"].as_str(), Some("request-1"));
        prop_assert_eq!(response["result"]["outcome"]["optionId"].as_str(), Some(option.as_str()));
        prop_assert!(state.pending_permissions.is_empty());
    }
}
