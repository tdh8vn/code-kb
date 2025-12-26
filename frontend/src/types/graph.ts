// Graph visualization types

export type NodeType =
  | 'Project'
  | 'Package'
  | 'Folder'
  | 'File'
  | 'Module'
  | 'Class'
  | 'Interface'
  | 'Enum'
  | 'Type'
  | 'Function'
  | 'Method'
  | 'Constructor'
  | 'ExternalPackage'

export type EdgeType =
  | 'CALLS'
  | 'DEFINES'
  | 'DEFINES_METHOD'
  | 'INHERITS'
  | 'IMPLEMENTS'
  | 'IMPORTS'
  | 'EXPORTS'
  | 'CONTAINS_PACKAGE'
  | 'CONTAINS_FOLDER'
  | 'CONTAINS_FILE'
  | 'CONTAINS_MODULE'
  | 'DEPENDS_ON_EXTERNAL'
  | 'OVERRIDES'
  | 'USES_TYPE'
  | 'DEPENDS_ON'
  // File-to-File relationships (File Enrichment Feature)
  | 'FILE_DIRECT_MATCH'
  | 'FILE_PARTIAL_MATCH'
  | 'FILE_REFERENCES'
  | 'FILE_UTILITY'

export interface GraphNode {
  id: string
  node_type: string
  qualified_name: string
  name: string
  file_path?: string
  start_line?: number
  end_line?: number
  properties: Record<string, unknown>
}

export interface GraphEdge {
  id: string
  edge_type: string
  source: string
  target: string
  properties: Record<string, unknown>
}

export interface GraphData {
  nodes: GraphNode[]
  edges: GraphEdge[]
}

export interface NodeStats {
  node_type: string
  count: number
}

export interface EdgeStats {
  edge_type: string
  count: number
}

export interface GraphStats {
  total_nodes: number
  total_edges: number
  nodes_by_type: NodeStats[]
  edges_by_type: EdgeStats[]
}

export interface NodesQuery {
  node_type?: string
  limit?: number
  offset?: number
  search?: string
}

export interface EdgesQuery {
  edge_type?: string
  limit?: number
  offset?: number
}

export interface CallGraphQuery {
  depth?: number
  direction?: 'outgoing' | 'incoming' | 'both'
}

export interface CypherQueryRequest {
  cypher: string
}

export interface CypherQueryResponse {
  data: unknown[][]
  columns: string[]
  execution_time_ms: number
}

// Color mapping for node types in visualization
export const NODE_TYPE_COLORS: Record<string, string> = {
  Project: '#6366f1', // indigo
  Package: '#8b5cf6', // purple
  Folder: '#a855f7', // fuchsia
  File: '#d946ef', // pink
  Module: '#ec4899', // rose
  Class: '#f43f5e', // red
  Interface: '#ef4444', // red-500
  Enum: '#f97316', // orange
  Type: '#fb923c', // orange-400
  Function: '#22c55e', // green
  Method: '#10b981', // emerald
  Constructor: '#14b8a6', // teal
  ExternalPackage: '#64748b', // slate
}

// Color mapping for edge types
export const EDGE_TYPE_COLORS: Record<string, string> = {
  CALLS: '#22c55e', // green
  DEFINES: '#3b82f6', // blue
  DEFINES_METHOD: '#6366f1', // indigo
  INHERITS: '#f43f5e', // red
  IMPLEMENTS: '#ec4899', // rose
  IMPORTS: '#8b5cf6', // purple
  EXPORTS: '#a855f7', // fuchsia
  CONTAINS_PACKAGE: '#64748b', // slate
  CONTAINS_FOLDER: '#64748b', // slate
  CONTAINS_FILE: '#64748b', // slate
  CONTAINS_MODULE: '#64748b', // slate
  DEPENDS_ON_EXTERNAL: '#f97316', // orange
  OVERRIDES: '#ef4444', // red-500
  USES_TYPE: '#14b8a6', // teal
  DEPENDS_ON: '#eab308', // yellow
  // File-to-File relationships (File Enrichment Feature)
  FILE_DIRECT_MATCH: '#059669', // emerald-600 - strong match
  FILE_PARTIAL_MATCH: '#0d9488', // teal-600 - partial match
  FILE_REFERENCES: '#0284c7', // sky-600 - reference relationship
  FILE_UTILITY: '#7c3aed', // violet-600 - utility relationship
}

// For react-force-graph-2d
// Base node properties (our custom data)
export interface ForceGraphNodeData {
  id: string
  name: string
  nodeType: string
  color: string
  val: number // node size
  qualifiedName: string
  filePath?: string
  startLine?: number
  endLine?: number
}

// Extended node with d3-force simulation properties (added by react-force-graph)
export interface ForceGraphNode extends ForceGraphNodeData {
  x?: number
  y?: number
  vx?: number
  vy?: number
  fx?: number
  fy?: number
  index?: number
  [key: string]: unknown // Allow additional properties from d3-force
}

export interface ForceGraphLink {
  source: string | ForceGraphNode
  target: string | ForceGraphNode
  edgeType: string
  color: string
  index?: number
  [key: string]: unknown // Allow additional properties from d3-force
}

export interface ForceGraphData {
  nodes: ForceGraphNode[]
  links: ForceGraphLink[]
}

// Helper function to convert GraphData to ForceGraphData
export function toForceGraphData(data: GraphData): ForceGraphData {
  const nodes: ForceGraphNode[] = data.nodes.map((node) => ({
    id: node.qualified_name,
    name: node.name,
    nodeType: node.node_type,
    color: NODE_TYPE_COLORS[node.node_type] || '#64748b',
    val: getNodeSize(node.node_type),
    qualifiedName: node.qualified_name,
    filePath: node.file_path,
    startLine: node.start_line,
    endLine: node.end_line,
  }))

  const links: ForceGraphLink[] = data.edges.map((edge) => ({
    source: edge.source,
    target: edge.target,
    edgeType: edge.edge_type,
    color: EDGE_TYPE_COLORS[edge.edge_type] || '#94a3b8',
  }))

  return { nodes, links }
}

// Helper function to determine node size based on type
function getNodeSize(nodeType: string): number {
  switch (nodeType) {
    case 'Project':
      return 20
    case 'Package':
      return 15
    case 'Folder':
      return 12
    case 'File':
      return 10
    case 'Module':
      return 10
    case 'Class':
      return 8
    case 'Interface':
      return 8
    case 'Enum':
      return 6
    case 'Function':
      return 5
    case 'Method':
      return 4
    case 'Constructor':
      return 4
    default:
      return 5
  }
}
