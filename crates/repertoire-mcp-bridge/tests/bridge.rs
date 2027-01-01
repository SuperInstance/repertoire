//! The tool surface: what it accepts, and what it refuses.

use repertoire_mcp_bridge::{
    CastResult, FakeDirector, Json, McpBridge, McpError, MomentSummary, RoleSummary, ToolRequest,
};

fn bridge() -> McpBridge<FakeDirector> {
    let mut director = FakeDirector::new();
    director.roles = vec![RoleSummary {
        name: String::from("rust-surgeon"),
        style_prompt: String::from("Emit unified diffs only."),
        verification: vec![String::from("cargo test")],
        autonomy: 2,
    }];
    director.staged = repertoire_mcp_bridge::StageOutcome {
        tape_commit: String::from("c0001abc"),
        cast: vec![CastResult {
            role: String::from("rust-surgeon"),
            text: String::from("a patch"),
            tokens: 412,
        }],
    };
    director.rewound = repertoire_mcp_bridge::RewindOutcome {
        tape_commit: String::from("c0002def"),
        rewound: String::from("c0001abc"),
    };
    director.moments = vec![MomentSummary {
        commit: String::from("c0001abc"),
        setup: String::from("port the parser"),
        cast: vec![String::from("rust-surgeon")],
        recorded_at: String::from("2027-01-01T00:00:00Z"),
    }];
    McpBridge::new(director)
}

fn stage_request(arguments: Json) -> ToolRequest {
    ToolRequest::new("stage_scene", arguments)
}

#[test]
fn the_surface_is_the_five_tools_and_their_names_are_unique() {
    let tools = repertoire_mcp_bridge::TOOLS;
    let names: Vec<&str> = tools.iter().map(|t| t.name).collect();
    assert_eq!(
        names,
        vec![
            "list_cast",
            "stage_scene",
            "rewind",
            "moments",
            "design_sheet"
        ]
    );
    let mut sorted = names.clone();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(sorted.len(), names.len());
}

#[test]
fn a_tool_that_does_not_exist_is_refused() {
    let mut bridge = bridge();
    let response = bridge.call(&ToolRequest::new("rm_rf", Json::empty_object()));
    assert!(response.is_error);
    assert!(
        response
            .content
            .get("error")
            .and_then(Json::as_str)
            .unwrap_or_default()
            .contains("rm_rf"),
        "{:?}",
        response.content
    );
}

#[test]
fn a_required_argument_that_is_missing_is_refused() {
    let mut bridge = bridge();
    let err = bridge
        .answer(&stage_request(Json::object(vec![(
            "cast",
            Json::array(vec![Json::string("rust-surgeon")]),
        )])))
        .expect_err("must refuse");
    assert!(
        matches!(err, McpError::MissingArgument { ref argument, .. } if argument == "setup"),
        "{err:?}"
    );
}

#[test]
fn an_argument_the_tool_does_not_take_is_refused_and_not_ignored() {
    // The discriminating test: a bridge that ignores unknown arguments
    // would let the director believe it asked for something it did not.
    let mut bridge = bridge();
    let err = bridge
        .answer(&stage_request(Json::object(vec![
            ("setup", Json::string("port the parser")),
            ("cast", Json::array(vec![Json::string("rust-surgeon")])),
            ("setp", Json::string("typo")),
        ])))
        .expect_err("must refuse");
    assert!(
        matches!(err, McpError::UnknownArgument { ref argument, .. } if argument == "setp"),
        "{err:?}"
    );
}

#[test]
fn an_argument_of_the_wrong_kind_is_refused() {
    let mut bridge = bridge();
    let err = bridge
        .answer(&stage_request(Json::object(vec![
            ("setup", Json::string("port the parser")),
            ("cast", Json::string("rust-surgeon")),
        ])))
        .expect_err("must refuse");
    assert!(
        matches!(err, McpError::WrongType { ref argument, .. } if argument == "cast"),
        "{err:?}"
    );
}

#[test]
fn a_deadband_outside_zero_and_one_is_refused() {
    let mut bridge = bridge();
    let err = bridge
        .answer(&stage_request(Json::object(vec![
            ("setup", Json::string("port the parser")),
            ("cast", Json::array(vec![Json::string("rust-surgeon")])),
            (
                "deadband",
                Json::object(vec![
                    ("band", Json::Float(1.5)),
                    ("yaw_ms", Json::Int(300_000)),
                ]),
            ),
        ])))
        .expect_err("must refuse");
    assert!(
        matches!(err, McpError::OutOfRange { ref argument, .. } if argument == "deadband.band"),
        "{err:?}"
    );
}

#[test]
fn the_arguments_arrive_at_the_director_intact() {
    let mut bridge = bridge();
    bridge
        .answer(&stage_request(Json::object(vec![
            ("setup", Json::string("port the parser")),
            (
                "context_refs",
                Json::array(vec![Json::string("ctx: the failing test")]),
            ),
            (
                "cast",
                Json::array(vec![
                    Json::string("rust-surgeon"),
                    Json::string("doc-writer"),
                ]),
            ),
            (
                "deadband",
                Json::object(vec![
                    ("band", Json::Float(0.05)),
                    ("yaw_ms", Json::Int(300_000)),
                ]),
            ),
        ])))
        .expect("staged");
    let seen = &bridge.director().seen_stages;
    assert_eq!(seen.len(), 1);
    assert_eq!(seen[0].setup, "port the parser");
    assert_eq!(seen[0].cast.len(), 2);
    assert_eq!(seen[0].context_refs.len(), 1);
    assert_eq!(seen[0].deadband.as_ref().map(|d| d.band), Some(0.05));
    assert_eq!(seen[0].deadband.as_ref().map(|d| d.yaw_ms), Some(300_000));
}

#[test]
fn list_cast_returns_the_company() {
    let mut bridge = bridge();
    let content = bridge
        .answer(&ToolRequest::new("list_cast", Json::empty_object()))
        .expect("listed");
    let roles = content
        .get("roles")
        .and_then(Json::as_array)
        .expect("roles");
    assert_eq!(roles.len(), 1);
    assert_eq!(
        roles[0].get("name").and_then(Json::as_str),
        Some("rust-surgeon")
    );
    assert_eq!(roles[0].get("autonomy").and_then(Json::as_i64), Some(2));
}

#[test]
fn stage_scene_returns_the_commit_the_cast_and_the_tokens() {
    let mut bridge = bridge();
    let content = bridge
        .answer(&stage_request(Json::object(vec![
            ("setup", Json::string("port the parser")),
            ("cast", Json::array(vec![Json::string("rust-surgeon")])),
        ])))
        .expect("staged");
    assert_eq!(
        content.get("tape_commit").and_then(Json::as_str),
        Some("c0001abc")
    );
    assert_eq!(
        content.get("total_tokens").and_then(Json::as_i64),
        Some(412)
    );
}

#[test]
fn the_response_is_json_that_reads_back() {
    let mut bridge = bridge();
    let response = bridge.call(&stage_request(Json::object(vec![
        ("setup", Json::string("port the parser")),
        ("cast", Json::array(vec![Json::string("rust-surgeon")])),
    ])));
    let text = response.content.to_compact_string();
    let read = repertoire_json::parse(&text).expect("the response is json");
    assert_eq!(read, response.content);
}

#[test]
fn moments_accepts_a_cursor_and_refuses_a_negative_one() {
    let mut bridge = bridge();
    let content = bridge
        .answer(&ToolRequest::new(
            "moments",
            Json::object(vec![("cursor", Json::Int(0))]),
        ))
        .expect("listed");
    let moments = content
        .get("moments")
        .and_then(Json::as_array)
        .expect("moments");
    assert_eq!(moments.len(), 1);

    let err = bridge
        .answer(&ToolRequest::new(
            "moments",
            Json::object(vec![("cursor", Json::Int(-1))]),
        ))
        .expect_err("must refuse");
    assert!(
        matches!(err, McpError::OutOfRange { ref argument, .. } if argument == "cursor"),
        "{err:?}"
    );
}

#[test]
fn the_cursor_moves_the_listing_on() {
    let mut director = FakeDirector::new();
    for i in 0..3 {
        director.moments.push(MomentSummary {
            commit: format!("c{i}"),
            setup: format!("scene {i}"),
            cast: vec![String::from("rust-surgeon")],
            recorded_at: String::from("2027-01-01T00:00:00Z"),
        });
    }
    let mut bridge = McpBridge::new(director);
    let content = bridge
        .answer(&ToolRequest::new(
            "moments",
            Json::object(vec![("cursor", Json::Int(2))]),
        ))
        .expect("listed");
    let moments = content
        .get("moments")
        .and_then(Json::as_array)
        .expect("moments");
    assert_eq!(moments.len(), 1);
    assert_eq!(moments[0].get("commit").and_then(Json::as_str), Some("c2"));
}

#[test]
fn a_tool_that_is_not_in_this_phase_answers_with_a_refusal_and_not_a_panic() {
    let mut bridge = bridge();
    let response = bridge.call(&ToolRequest::new(
        "design_sheet",
        Json::object(vec![("prompt", Json::string("grow the cast"))]),
    ));
    assert!(response.is_error);
    assert!(
        response
            .content
            .get("error")
            .and_then(Json::as_str)
            .unwrap_or_default()
            .contains("phase"),
        "{:?}",
        response.content
    );
}

#[test]
fn an_empty_setup_is_refused() {
    let mut bridge = bridge();
    let err = bridge
        .answer(&stage_request(Json::object(vec![
            ("setup", Json::string("   ")),
            ("cast", Json::array(vec![Json::string("rust-surgeon")])),
        ])))
        .expect_err("must refuse");
    assert!(
        matches!(err, McpError::EmptyArgument { ref argument, .. } if argument == "setup"),
        "{err:?}"
    );
}
