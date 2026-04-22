use std::sync::Arc;

const OPENAI_RESPONSES_URL: &str = "https://api.openai.com/v1/responses";
const UPGRADE_SUMMARY_SYSTEM_PROMPT: &str = include_str!("../../prompts/inspect_sys_prompt.txt");

use serde::{Deserialize, Serialize};

use crate::{
    error::{AgentError, AppError, AppResult},
    state::AppState,
    vault::{OpenAiSecret, get_secret},
};

#[derive(Deserialize, Serialize)]
pub struct OpenAiResponsesRequest {
    pub model: String,
    pub input: String,
}

#[derive(Deserialize)]
pub struct OpenAiResponse {
    pub id: String,
    pub status: String,
    #[serde(rename(deserialize = "completed_at"))]
    pub timestamp: u32,
    pub model: String,
    pub output: Vec<OpenAiResponseOutput>,
}

#[derive(Deserialize)]
pub struct OpenAiResponseOutput {
    pub id: String,
    pub status: String,
    pub content: Vec<OpenAiResponseOutputContent>,
}

#[derive(Deserialize)]
pub struct OpenAiResponseOutputContent {
    #[serde(rename(deserialize = "type"))]
    pub output_type: String,
    pub text: String,
    // logprobs: []
}

pub struct AgentRequest<S> {
    state: S,
}

pub struct AgentCall {
    tool_result: String,
    app_state: Arc<AppState>,
}
impl AgentRequest<AgentCall> {
    pub fn init(tool_result: String, app_state: Arc<AppState>) -> Self {
        Self {
            state: AgentCall {
                tool_result,
                app_state,
            },
        }
    }

    // TODO: cover edge cases
    pub async fn handle_result(self) -> AppResult<AgentRequest<AgentResponse>> {
        use AgentError::*;
        use AppError::Agent;

        let api_key = get_secret::<OpenAiSecret>(&self.state.app_state).await?;
        let mut system_prompt = UPGRADE_SUMMARY_SYSTEM_PROMPT.to_string();
        system_prompt.push('\n');
        let complete_prompt = system_prompt + &self.state.tool_result;
        let payload = OpenAiResponsesRequest {
            model: "gpt-3.5-turbo".to_string(), // TODO: enum
            input: complete_prompt,
        };

        let parsed_response = ureq::post(OPENAI_RESPONSES_URL)
            .header("Authorization", &format!("Bearer {api_key}"))
            .send_json(&payload)
            .map_err(|e| Agent(FetchError(e.to_string())))?
            .body_mut()
            .read_json::<OpenAiResponse>()
            .map_err(|e| Agent(ParseError(e.to_string())))?;

        let text = &parsed_response
            .output
            .first()
            .unwrap()
            .content
            .first()
            .unwrap()
            .text;

        Ok(AgentRequest {
            state: AgentResponse(text.clone()),
        })
    }
}

pub struct AgentResponse(String);
impl AgentRequest<AgentResponse> {
    pub fn response(self) -> String {
        self.state.0
    }
}
