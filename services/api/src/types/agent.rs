use crate::{error::AppResult, types::handle::HandleResult};

pub struct AgentRequest<S> {
    input: HandleResult,
    state: S,
}

pub struct AgentCall;
impl AgentRequest<AgentCall> {
    pub async fn new(self) -> AppResult<AgentRequest<AgentResponse>> {
        todo!()
    }
}

pub struct AgentResponse;
