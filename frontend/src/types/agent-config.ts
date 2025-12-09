// P9-013: Agent Config types for project agent configuration

export interface AgentConfig {
  project_id: string
  agent_md_content: string | null
  features_raw: string | null
  created_at: number
  updated_at: number
}

export interface UpdateAgentConfigRequest {
  agent_md_content?: string | null
  features_raw?: string | null
}

export interface AgentConfigResponse {
  config: AgentConfig
}
