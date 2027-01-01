//! The bridge: a request in, a response out.

use repertoire_json::Json;

use crate::args;
use crate::director::Director;
use crate::error::McpError;
use crate::schema;

/// A request from the director.
#[derive(Debug, Clone, PartialEq)]
pub struct ToolRequest {
    /// The tool being called.
    pub name: String,
    /// The arguments.
    pub arguments: Json,
}

impl ToolRequest {
    /// A request.
    pub fn new(name: &str, arguments: Json) -> ToolRequest {
        ToolRequest {
            name: name.to_string(),
            arguments,
        }
    }
}

/// A response to the director.
#[derive(Debug, Clone, PartialEq)]
pub struct ToolResponse {
    /// The content of the response.
    pub content: Json,
    /// Whether the call failed.
    pub is_error: bool,
}

impl ToolResponse {
    /// A successful response.
    pub fn ok(content: Json) -> ToolResponse {
        ToolResponse {
            content,
            is_error: false,
        }
    }

    /// A failed response.
    pub fn error(message: &str) -> ToolResponse {
        ToolResponse {
            content: Json::object(vec![("error", Json::string(message))]),
            is_error: true,
        }
    }
}

/// The bridge over a director.
#[derive(Debug, Clone)]
pub struct McpBridge<D: Director> {
    director: D,
}

impl<D: Director> McpBridge<D> {
    /// A bridge over a director.
    pub fn new(director: D) -> McpBridge<D> {
        McpBridge { director }
    }

    /// The director behind the bridge.
    pub fn director(&self) -> &D {
        &self.director
    }

    /// Call a tool.
    ///
    /// A refusal is a response, not a panic: the director is a model on the
    /// other end of a socket, and the bridge must answer it in the shape it
    /// expects even when the request is wrong.
    pub fn call(&mut self, request: &ToolRequest) -> ToolResponse {
        match self.answer(request) {
            Ok(content) => ToolResponse::ok(content),
            Err(e) => ToolResponse::error(&e.to_string()),
        }
    }

    /// Call a tool and keep the refusal.
    pub fn answer(&mut self, request: &ToolRequest) -> Result<Json, McpError> {
        let tool = schema::tool(&request.name).ok_or_else(|| McpError::UnknownTool {
            name: request.name.clone(),
        })?;
        schema::validate(tool, &request.arguments)?;
        match tool.name {
            "list_cast" => {
                let roles = self.director.list_cast();
                Ok(Json::object(vec![(
                    "roles",
                    Json::array(roles.iter().map(|role| {
                        Json::object(vec![
                            ("name", Json::string(role.name.clone())),
                            ("style_prompt", Json::string(role.style_prompt.clone())),
                            (
                                "verification",
                                Json::array(
                                    role.verification.iter().map(|v| Json::string(v.clone())),
                                ),
                            ),
                            ("autonomy", Json::Int(i64::from(role.autonomy))),
                        ])
                    })),
                )]))
            }
            "stage_scene" => {
                let parsed = args::stage_scene(&request.arguments)?;
                let outcome = self.director.stage_scene(&parsed)?;
                let total: i64 = outcome.cast.iter().map(|c| i64::from(c.tokens)).sum();
                Ok(Json::object(vec![
                    ("tape_commit", Json::string(outcome.tape_commit.clone())),
                    (
                        "cast",
                        Json::array(outcome.cast.iter().map(|c| {
                            Json::object(vec![
                                ("role", Json::string(c.role.clone())),
                                ("text", Json::string(c.text.clone())),
                                ("tokens", Json::Int(i64::from(c.tokens))),
                            ])
                        })),
                    ),
                    ("total_tokens", Json::Int(total)),
                ]))
            }
            "rewind" => {
                let parsed = args::rewind(&request.arguments)?;
                let outcome = self.director.rewind(&parsed)?;
                Ok(Json::object(vec![
                    ("tape_commit", Json::string(outcome.tape_commit.clone())),
                    ("rewound", Json::string(outcome.rewound.clone())),
                ]))
            }
            "moments" => {
                let parsed = args::moments(&request.arguments)?;
                let moments = self.director.moments(&parsed);
                Ok(Json::object(vec![(
                    "moments",
                    Json::array(moments.iter().map(|m| {
                        Json::object(vec![
                            ("commit", Json::string(m.commit.clone())),
                            ("setup", Json::string(m.setup.clone())),
                            (
                                "cast",
                                Json::array(m.cast.iter().map(|c| Json::string(c.clone()))),
                            ),
                            ("recorded_at", Json::string(m.recorded_at.clone())),
                        ])
                    })),
                )]))
            }
            "design_sheet" => {
                let parsed = args::design_sheet(&request.arguments)?;
                let sheet = self.director.design_sheet(&parsed)?;
                Ok(Json::object(vec![(
                    "sheet",
                    Json::array(sheet.iter().map(|row| Json::string(row.clone()))),
                )]))
            }
            other => Err(McpError::UnknownTool {
                name: other.to_string(),
            }),
        }
    }
}
