// Graph visualization types

// Definition types for code entities (from definition_type property)
export type DefinitionType =
  // Class-like types
  | 'Class'
  | 'Interface'
  | 'Enum'
  | 'EnumConstant'
  | 'Type'
  | 'Struct'
  | 'Trait'
  | 'Impl'
  // Function-like types
  | 'Function'
  | 'Method'
  | 'AsyncFunction'
  | 'AsyncMethod'
  | 'Constructor'
  | 'Lambda'
  // Members
  | 'Field'
  | 'Property'
  | 'Const'
  | 'Static'
  | 'Annotation'
  // Container types
  | 'Module'
  | 'Package'
  | 'Namespace'
  // Special types
  | 'DynamicNode'
  | 'Unknown'

// Node types including structural nodes (backward compatible)
export type NodeType =
  | DefinitionType
  | 'Project'
  | 'DirectoryNode'
  | 'FileNode'
  | 'Folder' // Legacy alias for DirectoryNode
  | 'File' // Legacy alias for FileNode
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
  definition_type?: string // NEW: More specific type from definition_type property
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
  node_type: string // @deprecated Use definition_type
  definition_type?: string // V2: semantic type for code definitions
  count: number
}

/**
 * Get the display type from NodeStats (prefers definition_type over node_type)
 */
export function getStatsDisplayType(stats: NodeStats): string {
  return stats.definition_type ?? stats.node_type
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

/**
 * Response from GET /graph/classifications
 * Contains actual node_classifications values from the graph
 */
export interface GraphClassificationsResponse {
  /** All unique node_classifications values found in the graph */
  classifications: string[]
  /** Classifications grouped by definition_type */
  by_definition_type: Record<string, string[]>
  /** Total count of classified nodes */
  classified_count: number
  /** Total count of unclassified nodes */
  unclassified_count: number
}

/**
 * Response from GET /graph/node-types
 * Contains all node types from the graph for enrichment rule configuration
 */
export interface GraphNodeTypesResponse {
  /** All unique definition_type values from DefinitionNode */
  definition_types: string[]
  /** All unique node_classifications values (for classification-based rules) */
  node_classifications: string[]
  /** Count of nodes by definition_type */
  definition_type_counts: Record<string, number>
  /** Count of nodes by classification */
  classification_counts: Record<string, number>
}

export interface NodesQuery {
  node_type?: string // @deprecated Use definition_type
  definition_type?: string // V2: filter by semantic type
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

// Default color for unknown node types
export const DEFAULT_NODE_COLOR = '#9ca3af' // gray-400

// Color mapping for node types in visualization
export const NODE_TYPE_COLORS: Record<string, string> = {
  // Structural nodes
  Project: '#6366f1', // indigo
  DirectoryNode: '#94a3b8', // slate-400
  FileNode: '#64748b', // slate-500
  Folder: '#94a3b8', // slate-400 (legacy alias)
  File: '#64748b', // slate-500 (legacy alias)
  ExternalPackage: '#475569', // slate-600

  // Class-like definition types
  Class: '#3b82f6', // blue-500
  Interface: '#8b5cf6', // violet-500
  Enum: '#f59e0b', // amber-500
  EnumConstant: '#fbbf24', // amber-400
  Type: '#a855f7', // fuchsia-500
  Struct: '#06b6d4', // cyan-500
  Trait: '#ec4899', // pink-500
  Impl: '#d946ef', // fuchsia-500

  // Function-like definition types
  Function: '#10b981', // emerald-500
  Method: '#22c55e', // green-500
  AsyncFunction: '#059669', // emerald-600
  AsyncMethod: '#16a34a', // green-600
  Constructor: '#14b8a6', // teal-500
  Lambda: '#2dd4bf', // teal-400

  // Member types
  Field: '#f97316', // orange-500
  Property: '#fb923c', // orange-400
  Const: '#eab308', // yellow-500
  Static: '#facc15', // yellow-400
  Annotation: '#a3e635', // lime-400

  // Container types
  Module: '#6366f1', // indigo-500
  Package: '#8b5cf6', // violet-500
  Namespace: '#a78bfa', // violet-400

  // Special types
  DynamicNode: '#f472b6', // pink-400
  Unknown: DEFAULT_NODE_COLOR,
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
  definitionType?: string // NEW: More specific type from definition_type property
  color: string
  val: number // node size
  qualifiedName: string
  filePath?: string
  startLine?: number
  endLine?: number
  // AI-generated description from enrichment
  description?: string
  // Node classifications from enrichment (e.g., ["Entity"], ["Controller"])
  nodeClassifications?: string[]
  // Enrichment data JSON
  customEnrichmentData?: Record<string, unknown>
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
  const nodes: ForceGraphNode[] = data.nodes.map((node) => {
    // Use definition_type with fallback to node_type for display
    const displayType = getDisplayType(node)
    return {
      id: node.qualified_name,
      name: node.name,
      nodeType: node.node_type,
      definitionType: node.definition_type,
      color: getNodeColor(displayType),
      val: getNodeSize(displayType),
      qualifiedName: node.qualified_name,
      filePath: node.file_path,
      startLine: node.start_line,
      endLine: node.end_line,
    }
  })

  const links: ForceGraphLink[] = data.edges.map((edge) => ({
    source: edge.source,
    target: edge.target,
    edgeType: edge.edge_type,
    color: EDGE_TYPE_COLORS[edge.edge_type] || '#94a3b8',
  }))

  return { nodes, links }
}

// ============================================================================
// Node Type Utility Functions
// ============================================================================

/**
 * Get the display type for a node (uses definition_type with fallback to node_type)
 */
export function getDisplayType(node: GraphNode | ForceGraphNode): string {
  // Check for GraphNode's definition_type
  if ('definition_type' in node && typeof node.definition_type === 'string' && node.definition_type) {
    return node.definition_type
  }
  // Check for ForceGraphNode's definitionType
  if ('definitionType' in node && typeof node.definitionType === 'string' && node.definitionType) {
    return node.definitionType
  }
  // Fallback to node_type or nodeType
  if ('node_type' in node && typeof node.node_type === 'string') {
    return node.node_type
  }
  if ('nodeType' in node && typeof node.nodeType === 'string') {
    return node.nodeType
  }
  return 'Unknown'
}

/**
 * Get the display type from a ForceGraphNode (uses definitionType with fallback)
 */
export function getForceNodeDisplayType(node: ForceGraphNode): string {
  return node.definitionType ?? node.nodeType ?? 'Unknown'
}

/**
 * Get the color for a node type
 */
export function getNodeColor(nodeType: string): string {
  return NODE_TYPE_COLORS[nodeType] ?? DEFAULT_NODE_COLOR
}

/**
 * Check if a type is callable (function-like)
 */
export function isCallable(type: string): boolean {
  return [
    'Function',
    'Method',
    'AsyncFunction',
    'AsyncMethod',
    'Constructor',
    'Lambda',
  ].includes(type)
}

/**
 * Check if a type is class-like
 */
export function isClassLike(type: string): boolean {
  return ['Class', 'Interface', 'Struct', 'Trait', 'Enum', 'Type'].includes(type)
}

/**
 * Check if a type is a container type
 */
export function isContainer(type: string): boolean {
  return ['Module', 'Package', 'Namespace'].includes(type)
}

/**
 * Check if a type is a structural node (file system structure)
 */
export function isStructuralNode(type: string): boolean {
  return [
    'Project',
    'DirectoryNode',
    'FileNode',
    'Folder',
    'File',
    'ExternalPackage',
  ].includes(type)
}

/**
 * Check if a type is a member type (field, property, etc.)
 */
export function isMember(type: string): boolean {
  return ['Field', 'Property', 'Const', 'Static', 'Annotation'].includes(type)
}

// Node size mapping for visualization
const NODE_SIZE_MAP: Record<string, number> = {
  // Structural nodes (largest)
  Project: 20,
  DirectoryNode: 12,
  FileNode: 10,
  Folder: 12,
  File: 10,
  ExternalPackage: 8,

  // Container types
  Module: 10,
  Package: 15,
  Namespace: 10,

  // Class-like types
  Class: 8,
  Interface: 8,
  Struct: 8,
  Trait: 8,
  Enum: 6,
  EnumConstant: 4,
  Type: 6,
  Impl: 7,

  // Function-like types
  Function: 5,
  Method: 4,
  AsyncFunction: 5,
  AsyncMethod: 4,
  Constructor: 4,
  Lambda: 3,

  // Member types
  Field: 3,
  Property: 3,
  Const: 3,
  Static: 3,
  Annotation: 2,

  // Special types
  DynamicNode: 6,
  Unknown: 5,
}

/**
 * Get the size for a node type in visualization
 */
export function getNodeSize(nodeType: string): number {
  return NODE_SIZE_MAP[nodeType] ?? 5
}
