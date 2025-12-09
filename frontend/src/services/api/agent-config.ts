// P9-013: Agent Config API service
import { apiClient } from '@/lib/api'
import type { AgentConfig, AgentConfigResponse, UpdateAgentConfigRequest } from '@/types/agent-config'

export const agentConfigApi = {
  // Get agent configuration for a project
  async get(projectId: string): Promise<AgentConfig> {
    const response = await apiClient.get<AgentConfigResponse>(
      `/projects/${projectId}/agent-config`
    )
    return response.data.config
  },

  // Update agent configuration for a project
  async update(projectId: string, data: UpdateAgentConfigRequest): Promise<AgentConfig> {
    const response = await apiClient.put<AgentConfigResponse>(
      `/projects/${projectId}/agent-config`,
      data
    )
    return response.data.config
  },

  // Update only agent.md content
  async updateAgentMd(projectId: string, content: string): Promise<AgentConfig> {
    return this.update(projectId, { agent_md_content: content })
  },

  // Update only features raw text
  async updateFeaturesRaw(projectId: string, content: string): Promise<AgentConfig> {
    return this.update(projectId, { features_raw: content })
  },
}

export default agentConfigApi
