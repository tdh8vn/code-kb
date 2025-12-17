import { apiClient } from '@/lib/api'
import type {
  GraphData,
  GraphStats,
  NodesQuery,
  EdgesQuery,
  CallGraphQuery,
  CypherQueryRequest,
  CypherQueryResponse,
} from '@/types/graph'

export const graphApi = {
  // Get nodes from the graph
  getNodes: async (projectId: string, query?: NodesQuery): Promise<GraphData> => {
    const params = new URLSearchParams()
    if (query?.node_type) params.append('node_type', query.node_type)
    if (query?.limit) params.append('limit', query.limit.toString())
    if (query?.offset) params.append('offset', query.offset.toString())
    if (query?.search) params.append('search', query.search)

    const queryString = params.toString()
    const url = `/projects/${projectId}/graph/nodes${queryString ? `?${queryString}` : ''}`

    const response = await apiClient.get<GraphData>(url)
    return response.data
  },

  // Get a single node with its relationships
  getNode: async (projectId: string, qualifiedName: string): Promise<GraphData> => {
    const encodedQN = encodeURIComponent(qualifiedName)
    const response = await apiClient.get<GraphData>(`/projects/${projectId}/graph/node/${encodedQN}`)
    return response.data
  },

  // Get edges from the graph
  getEdges: async (projectId: string, query?: EdgesQuery): Promise<GraphData> => {
    const params = new URLSearchParams()
    if (query?.edge_type) params.append('edge_type', query.edge_type)
    if (query?.limit) params.append('limit', query.limit.toString())
    if (query?.offset) params.append('offset', query.offset.toString())

    const queryString = params.toString()
    const url = `/projects/${projectId}/graph/edges${queryString ? `?${queryString}` : ''}`

    const response = await apiClient.get<GraphData>(url)
    return response.data
  },

  // Get call graph for a specific function/method
  getCallGraph: async (
    projectId: string,
    qualifiedName: string,
    query?: CallGraphQuery
  ): Promise<GraphData> => {
    const params = new URLSearchParams()
    if (query?.depth) params.append('depth', query.depth.toString())
    if (query?.direction) params.append('direction', query.direction)

    const encodedQN = encodeURIComponent(qualifiedName)
    const queryString = params.toString()
    const url = `/projects/${projectId}/graph/call-graph/${encodedQN}${queryString ? `?${queryString}` : ''}`

    const response = await apiClient.get<GraphData>(url)
    return response.data
  },

  // Get graph statistics
  getStats: async (projectId: string): Promise<GraphStats> => {
    const response = await apiClient.get<GraphStats>(`/projects/${projectId}/graph/stats`)
    return response.data
  },

  // Get ALL nodes and edges (no pagination)
  getFullGraph: async (projectId: string): Promise<GraphData> => {
    const response = await apiClient.get<GraphData>(`/projects/${projectId}/graph/full`)
    return response.data
  },

  // Execute custom Cypher query (read-only)
  executeQuery: async (projectId: string, cypher: string): Promise<CypherQueryResponse> => {
    const request: CypherQueryRequest = { cypher }
    const response = await apiClient.post<CypherQueryResponse>(
      `/projects/${projectId}/graph/query`,
      request
    )
    return response.data
  },
}
